use crate::{
    ByteSlice, KeywordKind, PredefinedKind, Punct, ReservedKind, SpanRange, tokens::OperatorKind,
};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub span: SpanRange,
}

impl Token {
    #[inline(always)]
    pub fn as_bytes<'a>(&self, source: &'a [u8]) -> ByteSlice<'a> {
        let start = self.span.start() as usize;
        let end = self.span.end() as usize;
        ByteSlice(&source[start..=end])
    }
}

impl Token {
    #[inline(always)]
    pub const fn new(kind: TokenKind, span: SpanRange) -> Self {
        Self { kind, span }
    }
}

pub trait LexerController {
    fn if_peek_bump<const N: usize>(&mut self, continuation_bytes: &[u8; N]) -> bool;
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum TokenKind {
    Eof,
    NewLine,

    LineComment,
    DocComment,
    /// if block comments are closed, the value is `true`.
    BlockComment(bool),

    /// All punctuation marks are preserved by default.
    /// note: does not contain underscores
    Punctuation(Punct),
    /// whether underscores are present.
    Number(bool),

    Boolean(bool),
    Identifier(IdentifierResult),
    Operator(OperatorKind),
    Keyword(KeywordKind),
    Reserved(ReservedKind),
    Predefined(PredefinedKind),
}

impl TokenKind {
    #[inline(always)]
    pub fn from_punct(value: u8) -> Self {
        Self::Punctuation(Punct(value))
    }

    #[inline(always)]
    pub fn from_operator(value: OperatorKind) -> Self {
        Self::Operator(value)
    }

    #[inline(always)]
    pub fn is_eof(&self) -> bool {
        matches!(self, TokenKind::Eof)
    }

    #[inline(always)]
    pub fn is_newline(&self) -> bool {
        matches!(self, TokenKind::NewLine)
    }

    #[inline(always)]
    pub fn is_doc(&self) -> bool {
        matches!(self, TokenKind::DocComment)
    }

    #[inline(always)]
    pub fn is_operator(&self, operator: OperatorKind) -> bool {
        self == &Self::Operator(operator)
    }

    #[inline(always)]
    pub fn is_keyword(&self, kind: KeywordKind) -> bool {
        self == &TokenKind::Keyword(kind)
    }

    #[inline(always)]
    pub fn is_punct_char(&self, char: u8) -> bool {
        self == &TokenKind::Punctuation(Punct(char))
    }

    #[inline(always)]
    pub fn is_any_punct_char(&self) -> bool {
        if let &TokenKind::Punctuation(_) = self {
            true
        } else {
            false
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum IdentifierResult {
    /// Contains only Unicode uppercase, lowercase, titlecase, or other letters.
    /// And contains underscores.
    Valid,
    /// Contains invalid bytes, emojis, or unsupported UTF-8 punctuation marks, etc.
    Invalid,
}
