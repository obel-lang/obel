use {
    crate::parse::{ExprLiteral, Name, expr::parser},
    lexer::{
        KeywordKind, OperatorKind, Punct, SpanRange, Token,
        TokenKind::{self, Keyword},
    },
    tools::cursor::Cursor,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Expr<'a> {
    Named {
        value: Name,
        /* Todo
         * initialize: Option<Body>
         * generics: GenericBody<'a>
         */
    },
    Unary {
        op: UnaryOp,
        span: SpanRange,
        expr: &'a Self,
    },
    Binary {
        left: &'a Self,
        right: &'a Self,
        op: BinaryOp,
        span: SpanRange,
    },
    FieldAccess {
        span: SpanRange,       // '.' or '::'
        base: &'a Self,        // Noktanın solundaki ifade (örn: a veya a.b)
        member: &'a Self,      // Noktanın sağındaki alan adı (örn: c)
        is_compile_time: bool, // when '::'
    },
    EarlyReturn {
        span: SpanRange,
        base: &'a Self,
        target_variant: Option<&'a Self>,
    },
    IndexAccess {
        span: SpanRange,
        target: Option<&'a Self>,
        index: Option<&'a Self>,
    },
    Tuple {
        items: &'a [Self],
        span: SpanRange,
    },
    Group {
        item: &'a Self,
        span: SpanRange,
    },
    Call {
        callee: &'a Self,
        args: &'a [Self],
        span: SpanRange,
    },
    Closure {
        span: SpanRange,
        /* Todo
         * args: ArgsBody<'a>,
         * block: StmtBody<'a>
         */
    },
    Literal(ExprLiteral<'a>),
    Err(Token),
}

impl<'a> Expr<'a> {
    #[inline(always)]
    pub fn parse(cursor: &mut Cursor<'a>) -> Self {
        parser::Frame::new(cursor).parse()
    }

    #[inline(always)]
    pub fn span(&self) -> SpanRange {
        match self {
            Self::Named { value, .. } => value.span(),
            Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::FieldAccess { span, .. }
            | Self::IndexAccess { span, .. }
            | Self::Tuple { span, .. }
            | Self::Group { span, .. }
            | Self::EarlyReturn { span, .. }
            | Self::Closure { span, .. }
            | Self::Call { span, .. } => *span,
            Self::Literal(value) => value.span(),
            Self::Err(value) => value.span,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum UnaryOp {
    /// '&'
    Ref,
    /// '&mut'
    RefMut,
    /// '&copy'
    RefCopy,
    /// `*x`
    Deref,
    /// `!x`
    Not,
    /// `-x`
    Neg,
}

impl UnaryOp {
    #[inline(always)]
    pub const fn matches(kind: TokenKind) -> Option<Self> {
        let value = match kind {
            TokenKind::Punctuation(Punct(b'&')) => Self::Ref,
            TokenKind::Punctuation(Punct(b'*')) => Self::Deref,
            TokenKind::Punctuation(Punct(b'!')) => Self::Not,
            TokenKind::Punctuation(Punct(b'-')) => Self::Neg,
            TokenKind::Operator(OperatorKind::RefMut) => Self::RefMut,
            TokenKind::Operator(OperatorKind::RefCopy) => Self::RefCopy,
            _ => return None,
        };

        Some(value)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BinaryOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `<`
    Lt,
    /// `>`
    Gt,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,

    /// `&&`
    And,
    /// `||`
    Or,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `==`
    Eq,
    /// `<=`
    Le,
    /// `!=`
    Ne,
    /// `>=`
    Ge,

    /// `as`
    Cast,
    // `..`
    Range,
}

impl BinaryOp {
    #[inline(always)]
    pub const fn precedences(&self) -> (u8, u8) {
        // Higher number = higher precedence.
        // Left-associative within each level.
        match self {
            Self::Or => (1, 2),
            Self::And => (3, 4),

            Self::BitOr => (5, 6),
            Self::BitXor => (7, 8),
            Self::BitAnd => (9, 10),

            Self::Eq | Self::Ne => (11, 12),
            Self::Lt | Self::Gt | Self::Le | Self::Ge | Self::Range => (13, 14),

            Self::Shl | Self::Shr => (15, 16),

            Self::Add | Self::Sub => (17, 18),

            // Cast has higher precedence than Add/Sub, but lower than Mul/Div
            Self::Cast => (19, 20),

            Self::Mul | Self::Div | Self::Rem => (21, 22),
        }
    }

    #[inline(always)]
    pub fn matches<'a>(cursor: &mut Cursor<'a>, kind: TokenKind) -> Option<Self> {
        use {
            lexer::OperatorKind::*,
            lexer::{
                Punct,
                TokenKind::{Operator, Punctuation},
            },
        };

        let value = match kind {
            Punctuation(Punct(b'+')) => Self::Add,
            Punctuation(Punct(b'-')) => Self::Sub,
            Punctuation(Punct(b'*')) => Self::Mul,
            Punctuation(Punct(b'/')) => Self::Div,
            Punctuation(Punct(b'%')) => Self::Rem,
            Punctuation(Punct(b'<')) => {
                if cursor.lexer().peek_byte(0) == Some(&b'<') {
                    cursor.bump(1);
                    Self::Shl
                } else {
                    Self::Lt
                }
            }
            Punctuation(Punct(b'>')) => {
                if cursor.lexer().peek_byte(0) == Some(&b'>') {
                    cursor.bump(1);
                    Self::Shr
                } else {
                    Self::Gt
                }
            }
            Punctuation(Punct(b'&')) => {
                if cursor.lexer().peek_byte(0) == Some(&b'&') {
                    cursor.bump(1);
                    Self::And
                } else {
                    Self::BitAnd
                }
            }
            Punctuation(Punct(b'|')) => {
                if cursor.lexer().peek_byte(0) == Some(&b'|') {
                    cursor.bump(1);
                    Self::Or
                } else {
                    Self::BitOr
                }
            }
            Punctuation(Punct(b'^')) => Self::BitXor,

            Operator(Equal) => Self::Eq,
            Operator(NotEqual) => Self::Ne,
            Operator(LessThanOrEqual) => Self::Le,
            Operator(GreaterThanOrEqual) => Self::Ge,
            Operator(ValueRange) => Self::Range,

            Keyword(KeywordKind::As) => Self::Cast,
            _ => return None,
        };

        Some(value)
    }
}
