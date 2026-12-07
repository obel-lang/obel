use crate::{
    Span,
    lexer::{OperatorKind, Token},
    parser::parse::Name,
    span,
    tools::cursor::Cursor,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum VariableName<'a> {
    Single(Name),
    Path(&'a [Name]),
}

impl<'a> VariableName<'a> {
    #[inline(always)]
    pub(in crate::parser::parse::variable) fn from_known_token(
        cursor: &mut Cursor<'a>,
        token: Token,
    ) -> (Self, Token) {
        let get_token = |cursor: &mut Cursor<'a>, name: &Name| -> Option<Token> {
            if let Name::Err(err_token) = &name {
                if err_token.kind.is_punct_char(b'(')
                    || err_token.kind.is_punct_char(b')')
                    || err_token.kind.is_punct_char(b',')
                    || err_token.kind.is_punct_char(b':')
                    || err_token.kind.is_punct_char(b'{')
                    || err_token.kind.is_punct_char(b'}')
                {
                    cursor.bump_to_token(*err_token);
                    return None;
                }
                if err_token.kind.is_operator(OperatorKind::PathSep) {
                    return Some(*err_token);
                }
            }
            Some(cursor.next())
        };

        let name = Name::from_known_token(cursor, token);
        let Some(token) = get_token(cursor, &name) else {
            return (Self::Single(name), cursor.next());
        };

        if !token.kind.is_operator(OperatorKind::PathSep) {
            return (Self::Single(name), token);
        }

        let mut items = cursor.alloc_vec();
        items.push(name);

        let token = loop {
            let name = Name::parse(cursor);
            items.push(name);

            let Some(token) = get_token(cursor, &name) else {
                break cursor.next();
            };

            if token.kind.is_operator(OperatorKind::PathSep) {
                continue;
            }

            break token;
        };

        (Self::Path(cursor.alloc(items)), token)
    }

    #[inline(always)]
    pub const fn span(&self) -> Span {
        match self {
            Self::Single(value) => value.span(),
            Self::Path(name) => {
                // SAFETY:
                // The normal parsing flow guarantees that a path contains at least
                // one name. This guarantee only applies to parser-produced values
                // and does not cover manually constructed instances.
                let start = unsafe { name.first().unwrap_unchecked() }.span().start();
                let end = unsafe { name.last().unwrap_unchecked() }.span().end();
                span!(start, end)
            }
        }
    }
}
