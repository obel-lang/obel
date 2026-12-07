use crate::{
    Span,
    parser::parse::{
        DestructuredField, DestructuredVariable, VariableName, variable::parser::Frame,
    },
    tools::cursor::Cursor,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Variable<'a> {
    Named(VariableName<'a>),
    Destructured(DestructuredVariable<'a>),
}

impl<'a> Variable<'a> {
    #[inline(always)]
    pub fn parse(cursor: &mut Cursor<'a>) -> Self {
        let token = cursor.next();

        if token.kind.is_punct_char(b'(') {
            Frame::from_tuple(cursor, token.span.start()).parse()
        } else {
            let (name, token) = VariableName::from_known_token(cursor, token);
            if token.kind.is_punct_char(b'(') {
                Frame::from_enum(cursor, name, token.span.start()).parse()
            } else if token.kind.is_punct_char(b'{') {
                Frame::from_struct(cursor, name, token.span.start()).parse()
            } else {
                cursor.bump_to_token(token);
                Self::Named(name)
            }
        }
    }

    #[inline(always)]
    pub(in crate::parser::parse::variable) fn into_destructured_field(
        self,
    ) -> DestructuredField<'a> {
        DestructuredField::Value(self)
    }

    #[inline(always)]
    pub const fn span(&self) -> Span {
        match self {
            Self::Named(v) => v.span(),
            Self::Destructured(v) => v.span(),
        }
    }
}
