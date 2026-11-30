use crate::lexer::{IdentifierResult, Lexer, TokenKind};

#[test]
fn number_tokenization() {
    let expected_numbers = [
        // Basic numbers
        "0",
        "1",
        "2",
        "3",
        "4",
        "5",
        "6",
        "7",
        "8",
        "9",
        "10",
        "42",
        "100",
        "123456789",
        // Single separator
        "1_0",
        "10_0",
        "1_00",
        "12_34",
        "123_456",
        "1234_5678",
        // Multiple separators
        "1_2_3",
        "12_34_56",
        "123_456_789",
        "1_234_567_890",
        "12_345_678_901_234",
        // Leading and trailing separators
        "1_",
        "10_",
        "123_",
        // Consecutive separators
        "1__0",
        "1___0",
        "10__20",
        "123__456",
        "1___2___3",
        "12____34",
        // Mixed separator patterns
        "1_2_",
        "123__",
        "1__2_3",
        // Long numbers
        "12345678901234567890",
        "1_234_567_890_123_456_789",
        "1234567890_1234567890",
        "1__234__567___890",
    ];

    let source = expected_numbers.join(" ");
    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    for expected_number in expected_numbers {
        let actual_token = lexer.next();

        assert_eq!(
            actual_token.kind,
            TokenKind::Number(expected_number.contains('_')),
            "Unexpected number token for `{expected_number}`"
        );

        assert_eq!(
            actual_token.as_bytes(source.as_bytes()).0,
            expected_number.as_bytes(),
            "Unexpected token bytes for `{expected_number}`"
        );
    }

    assert!(lexer.next().kind.is_eof());
}

#[test]
fn valid_ident_tokenization() {
    let source_vec = vec![
        // Single-character
        "b",
        "z",
        "A",
        "Z",
        "_",
        "é",
        "ü",
        "ç",
        "ş",
        "ı",
        "İ",
        // Number combinationss
        "a0",
        "a9",
        "a00",
        "a123",
        "a123456789",
        "abc123",
        "foo42",
        "x1y2z3",
        "_123",
        "__123__",
        "a_1",
        "a1_",
        "a_1_",
        // Underscore combinations
        "_a",
        "__a",
        "___a",
        "a_",
        "a__",
        "a___",
        "a_b",
        "a__b",
        "a___b",
        "_a_b_",
        "__foo__",
        "foo__bar",
        "foo_bar_baz",
        // Uppercase/lowercase
        "Foo",
        "FOO",
        "fooBar",
        "FooBar",
        "FOO_BAR",
        "fooBAR",
        "fOo",
        "aBcDeFg",
        "HTTPServer",
        "XMLParser",
        // Turkish characters
        "ğ",
        "Ğ",
        "ü",
        "Ü",
        "ş",
        "Ş",
        "ö",
        "Ö",
        "ç",
        "Ç",
        "ı",
        "İ",
        "ĞÜŞÖÇ",
        "ğüşöç",
        "Türkçe",
        "türkçe",
        "İstanbul",
        "istanbul",
        "çağrı",
        "öğrenci",
        "değişken",
        "sayı_1",
        "_değişken",
        "değişken_",
        // Unicode character combinations
        "café",
        "naïve",
        "résumé",
        "über",
        "Ångström",
        "日本語",
        "变量",
        "имя",
        "Ελληνικά",
        "αβγ",
        "שלום",
        // Long identifiers
        "very_long_identifier_name",
        "thisIsAVeryLongIdentifier",
        "_very_long_identifier_123",
        "identifier1234567890",
        "a_very_very_long_name_123",
        // Mixed combinations
        "_foo123",
        "foo123_",
        "_foo_123_",
        "a1_b2_c3",
        "Foo_123_Bar",
        "ğüş_123",
        "_Türkçe_123",
        "İsim_42",
        "foo_ğüş",
        "ğüş_foo",
        "ağ_123",
        "é_ü_ç",
        "_é_ü_ç_",
        // keyword starts
        "fn_",
        "_fn",
        "fn1",
        "fnfn",
        "fn_fn",
        "_fnfn",
        "_fn_fn",
        "_fn_fn_",
    ];

    let source = source_vec.join(" ");

    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    for expected_identifier in source_vec {
        let actual_token = lexer.next();

        assert_eq!(
            actual_token.kind,
            TokenKind::Identifier(IdentifierResult::Valid),
            "Expected a valid identifier for `{expected_identifier}`"
        );

        assert_eq!(
            actual_token.as_bytes(source.as_bytes()).0,
            expected_identifier.as_bytes(),
            "Unexpected identifier bytes"
        );
    }
}

#[test]
fn invalid_ident() {
    let invalid_source_vec = vec![
        "😀",
        "🚀",
        "🔥",
        "💀",
        "👨‍💻",
        "foo😀",
        "😀foo",
        "foo🚀bar",
        "🔥_foo",
        "foo_💀",
        "©",
        "®",
        "™",
        "€",
        "£",
        "¥",
        "§",
        "¶",
        "∞",
        "√",
        "∑",
        "∆",
        "→",
        "←",
        "★",
        "♠",
        "♥",
        "✓",
        "foo©",
        "foo→bar",
        "\u{0301}foo",
        "\u{0308}foo",
        "\u{20DD}foo",
        "\u{FE0F}foo",
        "\0",
        "\u{0001}",
        "\u{0007}",
        "\u{0008}",
        "\u{000B}",
        "\u{001B}",
        "\u{007F}",
        "foo\0bar",
        "foo\u{001B}bar",
        "\u{200B}foo",
        "foo\u{200B}bar",
        "\u{200C}foo",
        "\u{200D}foo",
        "\u{FEFF}foo",
        "foo\u{FEFF}bar",
        "\u{00A0}foo",
        "foo\u{00A0}bar",
        "foo😀123",
        "foo💻_bar",
        "fn😀",
        "😀fn",
        "😀_",
        "_😀",
        "_😀_",
    ];

    let source = invalid_source_vec.join(" ");

    let mut lexer = Lexer::new(source.as_bytes()).unwrap();

    for expected_identifier in invalid_source_vec {
        let actual_token = lexer.next();

        assert_eq!(
            actual_token.kind,
            TokenKind::Identifier(IdentifierResult::Invalid),
            "Expected a invalid identifier for `{expected_identifier}`"
        );

        assert_eq!(
            actual_token.as_bytes(source.as_bytes()).0,
            expected_identifier.as_bytes(),
            "Unexpected identifier bytes"
        );
    }
}
