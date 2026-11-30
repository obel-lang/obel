use {
    lexer::{KeywordKind, SpanRange, TokenKind::Keyword},
    tools::cursor::Cursor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mutability {
    Mutable(SpanRange),
    Immutable(SpanRange),
    Unspecified,
}

impl<'a> Mutability {
    #[inline(always)]
    pub fn parse(cursor: &mut Cursor<'a>) -> Self {
        let token = cursor.next();
        match token.kind {
            Keyword(KeywordKind::Mut) => Self::Mutable(token.span),
            Keyword(KeywordKind::Unmut) => Self::Immutable(token.span),
            _ => {
                cursor.bump_to_token(token);
                Self::Unspecified
            }
        }
    }
}
