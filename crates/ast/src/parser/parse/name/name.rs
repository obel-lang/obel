use crate::{
    Span,
    lexer::{
        IdentifierResult, PredefinedKind, Token,
        TokenKind::{self, Identifier, Predefined},
    },
    tools::cursor::Cursor,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Name {
    NonSpecial {
        result: IdentifierResult,
        span: Span,
    },
    Special {
        kind: PredefinedKind,
        span: Span,
    },
    /// `_`
    Wildcard(Span),
    /// Indicates that an invalid or unexpected token was found instead of an expected identifier.
    Err(Token),
}

impl<'a> Name {
    #[inline(always)]
    pub fn parse(cursor: &mut Cursor<'a>) -> Self {
        let token = cursor.next();
        Self::from_known_token(cursor, token)
    }

    #[inline(always)]
    pub fn from_known_token(cursor: &mut Cursor<'a>, token: Token) -> Self {
        let span = token.span;
        match token.kind {
            Identifier(result) => {
                if span.is_zero_width() && token.as_bytes(cursor.lexer().source()).0[0] == b'_' {
                    Self::Wildcard(span)
                } else {
                    Self::NonSpecial { result, span }
                }
            }
            Predefined(kind) => Self::Special { kind, span },
            _ => Self::Err(token),
        }
    }

    #[inline(always)]
    pub const fn matches(kind: TokenKind) -> bool {
        matches!(kind, Identifier(_) | Predefined(_))
    }

    /*
    #[inline(always)]
    #[deprecated]
    pub fn collect_path(cursor: &mut Cursor<'a>) -> Vec<'a, Self> {
        let mut path = cursor.alloc_vec();

        loop {
            let value = Self::parse(cursor);
            path.push(value);
            let token = cursor.next();
            if token.kind.is_operator(OperatorKind::PathSep) {
                continue;
            }

            cursor.bump_to_token(token);

            break path;
        }
    }
    */

    #[inline(always)]
    pub fn err_token(&self) -> Option<Token> {
        if let Self::Err(token) = self {
            Some(*token)
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn span(&self) -> Span {
        match self {
            Self::NonSpecial { span, .. } | Self::Special { span, .. } | Self::Wildcard(span) => {
                *span
            }
            Self::Err(token) => token.span,
        }
    }
}

#[cfg(test)]
mod tests {
    use {
        super::*,
        crate::{lexer, span},
    };

    fn parse(source: &str) -> Name {
        let lexer = lexer::Lexer::new(source.as_bytes()).unwrap();
        let bumpalo = bumpalo::Bump::new();
        let mut cursor = Cursor::<false>::new(lexer, &bumpalo);

        Name::parse(&mut cursor)
    }

    /*
    fn collect<'a>(source: &'a str, bumplo: &'a bumpalo::Bump) -> Vec<'a, Name> {
        let lexer = Lexer::new(source.as_bytes()).unwrap();
        let mut cursor = Cursor::<false>::new(lexer, &bumplo);

        Name::collect_path(&mut cursor)
    }
    */

    #[test]
    fn parses_valid_non_special_names() {
        let cases = [
            ("foo", span!(0, 2)),
            ("_self", span!(0, 4)),
            ("hello", span!(0, 4)),
            ("some_name", span!(0, 8)),
            ("_private", span!(0, 7)),
        ];

        for (source, expected_span) in cases {
            assert_eq!(
                parse(source),
                Name::NonSpecial {
                    result: IdentifierResult::Valid,
                    span: expected_span,
                },
                "failed to parse `{source}`",
            );
        }
    }

    #[test]
    fn parses_special_names() {
        assert_eq!(parse("_"), Name::Wildcard(span!(0, 0)));
        assert_ne!(parse("_foo"), Name::Wildcard(span!(0, 3)));

        let cases = [
            (
                "self",
                lexer::PredefinedKind::Ident(lexer::IdentKind::SelfValue),
                span!(0, 3),
            ),
            (
                "Self",
                lexer::PredefinedKind::Ident(lexer::IdentKind::SelfType),
                span!(0, 3),
            ),
        ];

        for (source, kind, expected_span) in cases {
            assert_eq!(
                parse(source),
                Name::Special {
                    kind,
                    span: expected_span,
                },
                "failed to parse `{source}`",
            );
        }
    }

    /*
    #[test]
    fn collect_path() {
        let source = "a::b::c";
        let bumpalo = bumpalo::Bump::new();

        let value = collect(source, &bumpalo);

        let expected = [("a", span!(0, 0)), ("b", span!(3, 3)), ("c", span!(6, 6))];

        assert_eq!(
            value.len(),
            expected.len(),
            "unexpected number of path segments"
        );

        for (index, (name, expected_span)) in expected.iter().enumerate() {
            let actual = &value[index];

            match actual {
                Name::NonSpecial { result, span } => {
                    assert_eq!(
                        result,
                        &IdentifierResult::Valid,
                        "segment `{name}` has an invalid identifier"
                    );

                    assert_eq!(
                        span, expected_span,
                        "segment `{name}` has an incorrect span"
                    );

                    assert_eq!(
                        span.as_slice(source.as_bytes()),
                        ByteSlice(name.as_bytes()),
                        "segment `{name}` has an incorrect source slice"
                    );
                }

                other => panic!("expected a non-special name for segment `{name}`, got {other:?}"),
            }
        }
    }


    #[test]
    fn collect_single_preserves_next_token() {
        let source = "foo if";
        let lexer = Lexer::new(source.as_bytes()).unwrap();
        let bumpalo = bumpalo::Bump::new();
        let mut cursor = Cursor::<false>::new(lexer, &bumpalo);

        let value = Name::collect_path(&mut cursor);

        assert_eq!(value.len(), 1, "expected a single path segment");

        assert_eq!(
            value[0],
            Name::NonSpecial {
                result: IdentifierResult::Valid,
                span: span!(0, 2),
            },
            "unexpected path segment"
        );

        let token = cursor.next();

        assert_eq!(
            token.kind,
            TokenKind::Keyword(lexer::KeywordKind::If),
            "collect_path consumed or skipped the next token"
        );

        assert_eq!(
            token.span,
            span!(4, 5),
            "unexpected span for the following token"
        );

        let token = cursor.next();

        assert_eq!(
            token.kind,
            TokenKind::Eof,
            "expected end of input after collecting the path"
        );
    }
    */
}
