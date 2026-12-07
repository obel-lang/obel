use {
    crate::{
        Span, SyntaxError,
        parser::parse::{DestructuredField, DestructuredVariable, Variable, VariableName},
        span,
        tools::cursor::Cursor,
    },
    bumpalo::collections::Vec,
    std::hint::unreachable_unchecked,
};

#[derive(Debug)]
pub struct Frame<'temp, 'a> {
    stacks: Vec<'temp, FrameKind<'a>>,
    cursor: &'temp mut Cursor<'a>,
    tuple_depth: u32,
    enum_depth: u32,
    struct_depth: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum FrameKind<'a> {
    TupleParen(u32),
    EnumParen { open: u32, target: VariableName<'a> },
    Struct { open: u32, target: VariableName<'a> },
    Value(DestructuredField<'a>),
    Renamed(VariableName<'a>),
}

impl<'temp, 'a> Frame<'temp, 'a> {
    #[inline(always)]
    fn new(cursor: &'temp mut Cursor<'a>) -> Self {
        let stacks = cursor.alloc_vec();
        Self {
            stacks,
            cursor,
            tuple_depth: 0,
            enum_depth: 0,
            struct_depth: 0,
        }
    }

    #[inline(always)]
    pub fn from_tuple(cursor: &'temp mut Cursor<'a>, opening: u32) -> Self {
        let mut frame = Self::new(cursor);
        frame.push_tuple_paren(opening);
        frame
    }

    #[inline(always)]
    pub fn from_struct(
        cursor: &'temp mut Cursor<'a>,
        target: VariableName<'a>,
        opening: u32,
    ) -> Self {
        let mut frame = Self::new(cursor);
        frame.push_struct(opening, target);
        frame
    }

    #[inline(always)]
    pub fn from_enum(
        cursor: &'temp mut Cursor<'a>,
        target: VariableName<'a>,
        opening: u32,
    ) -> Self {
        let mut frame = Self::new(cursor);
        frame.push_enum_paren(opening, target);
        frame
    }

    #[inline(always)]
    pub fn parse(mut self) -> Variable<'a> {
        let mut value = loop {
            let token = self.cursor.next();
            if token.kind.is_punct_char(b'(') {
                self.push_tuple_paren(token.span.start());
                continue;
            }

            let (value, token) = if token.kind.is_punct_char(b')') && self.any_paren_exists() {
                (
                    self.reduce_paren(token.span.end(), |_, _, _| { /* No callback */ }),
                    self.cursor.next(),
                )
            } else if token.kind.is_punct_char(b'}') && self.struct_depth != 0 {
                (
                    self.reduce_curly(token.span.end(), |_, _| { /* No callback */ }),
                    self.cursor.next(),
                )
            } else {
                let (name, token) = VariableName::from_known_token(self.cursor, token);
                if token.kind.is_punct_char(b'{') {
                    self.push_struct(token.span.start(), name);
                    continue;
                }

                if token.kind.is_punct_char(b'(') {
                    self.push_enum_paren(token.span.start(), name);
                    continue;
                }

                if token.kind.is_punct_char(b':') && self.any_depth_exists() {
                    self.stacks.push(FrameKind::Renamed(name));
                    continue;
                }

                let value = Variable::Named(name);
                (value, token)
            };

            if token.kind.is_punct_char(b',') && self.any_depth_exists() {
                self.push_value(value);
                continue;
            }

            if (token.kind.is_punct_char(b')') && self.any_paren_exists())
                || (token.kind.is_punct_char(b'}') && self.struct_depth != 0)
            {
                self.push_value(value);
                self.cursor.bump_to_token(token);
                continue;
            }

            self.cursor.bump_to_token(token);
            break value;
        };

        let value = if self.any_depth_exists() {
            self.push_value(value);
            loop {
                let closing = value.span().end();

                value = if self.any_paren_exists() {
                    self.reduce_paren(closing, |open, is_enum, cursor| {
                        err_incomplete_paren(cursor, span!(open, closing), is_enum)
                    })
                } else if self.struct_depth != 0 {
                    self.reduce_curly(closing, |open, cursor| {
                        err_incomplete_curly(cursor, span!(open, closing));
                    })
                } else {
                    value
                };

                if self.any_depth_exists() {
                    self.push_value(value);
                    continue;
                }

                break value;
            }
        } else {
            value
        };

        value
    }

    #[inline(always)]
    fn reduce_paren(
        &mut self,
        closing: u32,
        callback: impl Fn(u32, bool, &mut Cursor<'a>),
    ) -> Variable<'a> {
        let end = self.stacks.len() - 1;
        let mut start = end;

        while !matches!(
            self.stacks[start],
            FrameKind::EnumParen { .. } | FrameKind::TupleParen(_)
        ) {
            start -= 1;
        }

        let mut items = self.cursor.alloc_vec();
        for i in start + 1..=end {
            match self.stacks[i] {
                FrameKind::Struct { open, .. } => {
                    err_incomplete_curly(self.cursor, span!(open, closing))
                }
                FrameKind::Renamed(name) => err_incomplete_rename(self.cursor, name.span()),
                FrameKind::Value(value) => {
                    items.push(value);
                    continue;
                }
                _ => unsafe { unreachable_unchecked() },
            }
        }

        let (value, open, is_enum) = match self.stacks[start] {
            FrameKind::EnumParen { open, target } => {
                self.enum_depth -= 1;
                (
                    DestructuredVariable::Enum {
                        target,
                        fields: self.cursor.alloc(items),
                        span: span!(open, closing),
                    },
                    open,
                    true,
                )
            }
            FrameKind::TupleParen(open) => {
                self.tuple_depth -= 1;
                (
                    DestructuredVariable::Tuple {
                        items: self.cursor.alloc(items),
                        span: span!(open, closing),
                    },
                    open,
                    false,
                )
            }
            _ => unsafe { unreachable_unchecked() },
        };

        callback(open, is_enum, self.cursor);
        self.stacks.truncate(start);

        Variable::Destructured(value)
    }

    #[inline(always)]
    fn reduce_curly(
        &mut self,
        closing: u32,
        callback: impl Fn(u32, &mut Cursor<'a>),
    ) -> Variable<'a> {
        self.struct_depth -= 1;

        let end = self.stacks.len() - 1;
        let mut start = end;

        while !matches!(self.stacks[start], FrameKind::Struct { .. }) {
            start -= 1;
        }

        let mut items = self.cursor.alloc_vec();
        for i in start + 1..=end {
            match self.stacks[i] {
                FrameKind::EnumParen { open, .. } => {
                    err_incomplete_paren(self.cursor, span!(open, closing), true)
                }
                FrameKind::TupleParen(open) => {
                    err_incomplete_paren(self.cursor, span!(open, closing), false)
                }
                FrameKind::Renamed(name) => err_incomplete_rename(self.cursor, name.span()),
                FrameKind::Value(value) => {
                    items.push(value);
                    continue;
                }
                FrameKind::Struct { .. } => unsafe { unreachable_unchecked() },
            }
        }

        let value = match self.stacks[start] {
            FrameKind::Struct { open, target } => {
                callback(open, self.cursor);
                DestructuredVariable::Struct {
                    target,
                    fields: self.cursor.alloc(items),
                    span: span!(open, closing),
                }
            }
            _ => unsafe { unreachable_unchecked() },
        };

        self.stacks.truncate(start);

        Variable::Destructured(value)
    }

    #[inline(always)]
    fn any_depth_exists(&self) -> bool {
        self.enum_depth != 0 || self.tuple_depth != 0 || self.struct_depth != 0
    }

    #[inline(always)]
    fn any_paren_exists(&self) -> bool {
        self.enum_depth != 0 || self.tuple_depth != 0
    }

    #[inline(always)]
    fn push_value(&mut self, value: Variable<'a>) {
        let value = if self
            .stacks
            .last()
            .is_some_and(|v| matches!(v, FrameKind::Renamed(_)))
        {
            let FrameKind::Renamed(key) = (unsafe { self.stacks.pop().unwrap_unchecked() }) else {
                unsafe { unreachable_unchecked() }
            };
            DestructuredField::Renamed { key, value }
        } else {
            value.into_destructured_field()
        };

        self.stacks.push(FrameKind::Value(value));
    }

    #[inline(always)]
    fn push_tuple_paren(&mut self, open: u32) {
        self.tuple_depth += 1;
        self.stacks.push(FrameKind::TupleParen(open));
    }

    #[inline(always)]
    fn push_enum_paren(&mut self, open: u32, target: VariableName<'a>) {
        self.enum_depth += 1;
        self.stacks.push(FrameKind::EnumParen { open, target });
    }

    #[inline(always)]
    fn push_struct(&mut self, open: u32, target: VariableName<'a>) {
        self.struct_depth += 1;
        self.stacks.push(FrameKind::Struct { open, target });
    }
}

#[cold]
fn err_incomplete_paren(cursor: &mut Cursor<'_>, span: Span, is_enum: bool) {
    let msg = if is_enum {
        "unclosed enum parentheses"
    } else {
        "unclosed tuple parentheses"
    }
    .into();
    let error = SyntaxError::Msg { msg, span };
    cursor.error(error);
}

#[cold]
fn err_incomplete_curly(cursor: &mut Cursor<'_>, span: Span) {
    let error = SyntaxError::Msg {
        msg: "unclosed struct braces".into(),
        span,
    };
    cursor.error(error);
}

#[cold]
fn err_incomplete_rename(cursor: &mut Cursor<'_>, span: Span) {
    let error = SyntaxError::Msg {
        msg: "expected identifier after `:`".into(),
        span,
    };
    cursor.error(error);
}
