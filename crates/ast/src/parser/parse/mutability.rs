use crate::{
    Span,
    lexer::{KeywordKind, Token, TokenKind::Keyword},
    tools::cursor::Cursor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mutability {
    Mutable(Span),
    Immutable(Span),
    Unspecified,
}

impl<'a> Mutability {
    #[inline(always)]
    pub fn from_known_token(cursor: &mut Cursor<'a>, token: Token) -> (Self, Token) {
        match token.kind {
            Keyword(KeywordKind::Mut) => (Self::Mutable(token.span), cursor.next()),
            Keyword(KeywordKind::Unmut) => (Self::Immutable(token.span), cursor.next()),
            _ => (Self::Unspecified, token),
        }
    }
}
