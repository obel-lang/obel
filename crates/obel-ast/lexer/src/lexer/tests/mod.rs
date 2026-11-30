#[cfg(test)]
mod number_ident;

#[cfg(test)]
use crate::{
    BuiltinTypeKind, IdentKind, KeywordKind, Lexer, OperatorKind,
    PredefinedKind::{self},
    PrimitiveTypeKind, ReservedKind, SourceError, TokenKind,
};

#[test]
fn whitespace_and_empty_inputs() {
    // Empty source
    assert!(Lexer::new(b"").is_err_and(|err| err == SourceError::Empty));

    let test_cases = [
        // Spaces only
        ("   ", vec![]),
        ("\t\t\t", vec![]),
        ("\r\r\r", vec![]),
        // Single newline
        ("\n", vec![TokenKind::NewLine]),
        ("\r\n", vec![TokenKind::NewLine]),
        ("\n\n", vec![TokenKind::NewLine, TokenKind::NewLine]),
        ("\r\n\r\n", vec![TokenKind::NewLine, TokenKind::NewLine]),
        // Mixed whitespace
        ("  \n  ", vec![TokenKind::NewLine]),
        ("\t\n\t", vec![TokenKind::NewLine]),
        (" \t\r\n\t ", vec![TokenKind::NewLine]),
        ("\n \t\n", vec![TokenKind::NewLine, TokenKind::NewLine]),
        // Multiple consecutive newlines
        (
            "\n\n\n",
            vec![TokenKind::NewLine, TokenKind::NewLine, TokenKind::NewLine],
        ),
        (
            "\r\n\r\n\r\n",
            vec![TokenKind::NewLine, TokenKind::NewLine, TokenKind::NewLine],
        ),
    ];

    for (source, expected_tokens) in test_cases {
        let mut lexer = Lexer::new(source.as_bytes()).unwrap();

        for expected_token in expected_tokens {
            let actual_token = lexer.next();

            assert_eq!(
                actual_token.kind, expected_token,
                "Unexpected token in source: {source:?}"
            );
        }

        assert!(
            lexer.next().kind.is_eof(),
            "Expected EOF after whitespace in source: {source:?}"
        );
    }
}

#[cfg(test)]
fn assert_tokenization(source_list: &[&str], mut assert_kind: impl FnMut(TokenKind, &str)) {
    let source = source_list.join(" ");
    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    for &expected in source_list {
        let token = lexer.next();

        assert_eq!(
            token.as_bytes(source.as_bytes()).0,
            expected.as_bytes(),
            "Unexpected token bytes for `{expected}`"
        );

        assert_kind(token.kind, expected);
    }
}

#[test]
fn operator_tokenization() {
    assert_tokenization(OperatorKind::as_list(), |kind, expected| match kind {
        TokenKind::Operator(op) => {
            assert_eq!(op.as_str(), expected);
        }
        other => panic!("Expected operator for `{expected}`, got {other:?}"),
    });
}

#[test]
fn keyword_tokenization() {
    assert_tokenization(KeywordKind::as_list(), |kind, expected| match kind {
        TokenKind::Keyword(key) => {
            assert_eq!(key.as_str(), expected);
        }
        other => panic!("Expected keyword for `{expected}`, got {other:?}"),
    });
}

#[test]
fn reserved_tokenization() {
    assert_tokenization(ReservedKind::as_list(), |kind, expected| match kind {
        TokenKind::Reserved(key) => {
            assert_eq!(key.as_str(), expected);
        }
        other => panic!("Expected keyword for `{expected}`, got {other:?}"),
    });
}

#[test]
fn predefined_tokenization() {
    let source_vec = [
        (PrimitiveTypeKind::as_list(), 0),
        (BuiltinTypeKind::as_list(), 1),
        (IdentKind::as_list(), 2),
    ];

    for (source_list, kind) in source_vec {
        for &source in source_list {
            let mut lexer = Lexer::new(source.as_bytes()).unwrap();
            let token = lexer.next();

            assert_eq!(token.as_bytes(source.as_bytes()).0, source.as_bytes());

            match (kind, token.kind) {
                (0, TokenKind::Predefined(PredefinedKind::PrimitiveType(_)))
                | (1, TokenKind::Predefined(PredefinedKind::BuiltinType(_)))
                | (2, TokenKind::Predefined(PredefinedKind::Ident(_))) => {}

                _ => panic!("Unexpected token kind for `{source}`: {:?}", token.kind),
            }
        }
    }
}

#[test]
fn compound_expressions() {
    let test_cases = vec![
        ("true", vec![TokenKind::Boolean(true)]),
        ("false", vec![TokenKind::Boolean(false)]),
        (
            "foo+bar",
            vec![
                TokenKind::Identifier(crate::IdentifierResult::Valid),
                TokenKind::Punctuation(crate::Punct(b'+')),
                TokenKind::Identifier(crate::IdentifierResult::Valid),
            ],
        ),
        (
            "foo.bazz",
            vec![
                TokenKind::Identifier(crate::IdentifierResult::Valid),
                TokenKind::Punctuation(crate::Punct(b'.')),
                TokenKind::Identifier(crate::IdentifierResult::Valid),
            ],
        ),
        (
            "123foo",
            vec![
                TokenKind::Number(false),
                TokenKind::Identifier(crate::IdentifierResult::Valid),
            ],
        ),
        (
            "123==foo",
            vec![
                TokenKind::Number(false),
                TokenKind::Operator(OperatorKind::Equal),
                TokenKind::Identifier(crate::IdentifierResult::Valid),
            ],
        ),
        (
            "123..foo",
            vec![
                TokenKind::Number(false),
                TokenKind::Operator(OperatorKind::ValueRange),
                TokenKind::Identifier(crate::IdentifierResult::Valid),
            ],
        ),
    ];

    for (source, expected_tokens) in test_cases {
        let mut lexer = Lexer::new(source.as_bytes()).unwrap();

        for expected_token in expected_tokens {
            let actual_token = lexer.next();

            assert_eq!(
                actual_token.kind, expected_token,
                "Unexpected token kind in source: `{source}`"
            );
        }
    }
}

#[test]
fn comments_handling() {
    // A comment-only source should produce a comment followed by EOF.
    let source = "// This is a single comment";
    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    let token = lexer.next();
    assert_eq!(token.kind, TokenKind::LineComment);
    assert_eq!(token.as_bytes(source.as_bytes()).0, source.as_bytes());

    assert!(lexer.next().kind.is_eof());

    // Comments should not affect the tokenization of surrounding code.
    let source = "foo + bar // added values is\n123";
    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    let expected_tokens = [
        (
            TokenKind::Identifier(crate::IdentifierResult::Valid),
            b"foo".as_slice(),
        ),
        (TokenKind::Punctuation(crate::Punct(b'+')), b"+"),
        (
            TokenKind::Identifier(crate::IdentifierResult::Valid),
            b"bar",
        ),
        (TokenKind::LineComment, b"// added values is"),
        (TokenKind::Number(false), b"123"),
    ];

    for (expected_kind, expected_bytes) in expected_tokens {
        let token = lexer.next();

        assert_eq!(token.kind, expected_kind);
        assert_eq!(token.as_bytes(source.as_bytes()).0, expected_bytes);
    }
}

#[test]
fn all_ascii_punctuation() {
    let expected_punctuations: Vec<u8> = (0..=u8::MAX)
        .filter(u8::is_ascii_punctuation)
        .flat_map(|b| vec![b, b' ']) // Her karakterin ardından bir boşluk ekler
        .collect();

    let source = String::from_utf8(expected_punctuations.clone()).unwrap();
    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    for expected_punctuation in expected_punctuations {
        if expected_punctuation == b' ' {
            continue;
        }

        let actual_token = lexer.next();
        let kind = if expected_punctuation == b'_' {
            TokenKind::Identifier(crate::IdentifierResult::Valid)
        } else {
            TokenKind::Punctuation(crate::Punct(expected_punctuation))
        };

        assert_eq!(
            actual_token.kind, kind,
            "Unexpected token for `{}` (0x{:02X})",
            expected_punctuation as char, expected_punctuation
        );

        assert_eq!(
            actual_token.as_bytes(source.as_bytes()).0,
            &[expected_punctuation]
        );
    }

    assert!(lexer.next().kind.is_eof());
}

#[test]
fn consume_while() {
    // No matching bytes
    {
        let source = b"abc";
        let mut lexer = Lexer::new(source).unwrap();

        assert_eq!(
            lexer.consume_while(|byte| byte.is_ascii_digit()),
            Some((b'a', 0))
        );
    }

    // Single matching byte
    {
        let source = b"1abc";
        let mut lexer = Lexer::new(source).unwrap();

        assert_eq!(
            lexer.consume_while(|byte| byte.is_ascii_digit()),
            Some((b'a', 0))
        );
    }

    // Multiple matching bytes
    {
        let source = b"123abc";
        let mut lexer = Lexer::new(source).unwrap();

        assert_eq!(
            lexer.consume_while(|byte| byte.is_ascii_digit()),
            Some((b'a', 2))
        );
    }

    // Entire source matches
    {
        let source = b"12345";
        let mut lexer = Lexer::new(source).unwrap();

        assert_eq!(
            lexer.consume_while(|byte| byte.is_ascii_digit()),
            Some((b'5', 4))
        );
    }

    // Cursor starts at the end of source
    {
        let source = b"123";
        let mut lexer = Lexer::new(source).unwrap();

        lexer.bump(2);

        assert_eq!(
            lexer.consume_while(|byte| byte.is_ascii_digit()),
            Some((b'3', 2))
        );
    }

    // Cursor is beyond the last valid offset
    {
        let source = b"123";
        let mut lexer = Lexer::new(source).unwrap();

        lexer.bump(3);

        assert_eq!(lexer.consume_while(|byte| byte.is_ascii_digit()), None);
    }
}
