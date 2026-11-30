use {
    bumpalo::collections::Vec,
    lexer::{Punct, SpanRange, Token, TokenKind, span},
    tools::{SyntaxError, cursor::Cursor},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ExprLiteral<'a> {
    Boolean {
        value: bool,
        span: SpanRange,
    },
    Integer {
        underscores: bool,
        span: SpanRange,
    },
    Float {
        integer_underscores: bool,
        integer_span: SpanRange,

        fraction_underscores: bool,
        fraction_span: SpanRange,
    },
    Str {
        value: StrValue<'a>,
        span: SpanRange,
    },
}

#[derive(PartialEq, Eq, Clone, Copy)]
#[repr(transparent)]
pub struct StrValue<'a>(&'a [u8]);

impl<'a> std::fmt::Debug for StrValue<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = std::str::from_utf8(&self.0);
        match s {
            Ok(val) => write!(f, "{val:?}"),
            Err(_) => write!(f, "{:?}", self.0),
        }
    }
}

impl<'a> ExprLiteral<'a> {
    #[inline(always)]
    pub fn parse(cursor: &mut Cursor<'a>) -> Option<Self> {
        let token = cursor.next();

        let value = match token.kind {
            TokenKind::Boolean(value) => Self::Boolean {
                value,
                span: token.span,
            },
            TokenKind::Number(underscores) => Self::number_value(cursor, token, underscores),
            TokenKind::Punctuation(Punct(b'"')) => Self::str_value(cursor, token.span.start()),
            _ => {
                cursor.bump_to_token(token);
                return None;
            }
        };

        Some(value)
    }

    #[inline(always)]
    fn number_value(
        cursor: &mut Cursor<'a>,
        integer_token: Token,
        integer_underscores: bool,
    ) -> Self {
        let integer_span = integer_token.span;

        let has_dot = cursor.lexer().peek_byte(0) == Some(&b'.')
            && matches!(cursor.lexer().peek_byte(1), Some(b'0'..=b'9'));

        if !has_dot {
            return Self::Integer {
                underscores: integer_underscores,
                span: integer_span,
            };
        }

        cursor.bump(1);

        let next_token = cursor.next();

        let (fraction_underscores, fraction_span) =
            if let TokenKind::Number(fraction_underscores) = next_token.kind {
                let fraction_span = next_token.span;

                (fraction_underscores, fraction_span)
            } else {
                cursor.bump_to_token(next_token);
                (false, span!(integer_span.end() + 1, integer_span.end() + 1))
            };

        Self::Float {
            integer_underscores,
            integer_span,
            fraction_underscores,
            fraction_span,
        }
    }

    #[inline(always)]
    fn str_value(cursor: &mut Cursor<'a>, start: u32) -> Self {
        let mut output = cursor.alloc_vec();
        let index_size = cursor.lexer().last_offset();
        let source = cursor.lexer().source();

        loop {
            let index = cursor.lexer().current_offset();
            if index > index_size {
                let span = span!(start, index - 1);
                let error = SyntaxError::ExpectedClosing { span, punct: b'"' };
                cursor.error(error);
                break;
            }

            let value = source[index as usize];
            match value {
                b'"' => {
                    cursor.bump(1);
                    break;
                }
                b'\\' => {
                    cursor.bump(1);
                    Self::str_back_slash(cursor, index_size, source, &mut output);
                    continue;
                }
                _ => {
                    output.push(value);
                    cursor.bump(1);
                }
            }
        }

        let end = cursor.lexer().current_offset() - 1;

        Self::Str {
            value: StrValue(cursor.alloc(output)),
            span: span!(start, end),
        }
    }

    #[inline(always)]
    fn str_back_slash(
        cursor: &mut Cursor<'a>,
        index_size: u32,
        source: &[u8],
        output: &mut Vec<u8>,
    ) {
        let index = cursor.lexer().current_offset();
        if index > index_size {
            return;
        }

        let value = match source[index as usize] {
            b'\"' => b'"',
            b'\\' => b'\\',
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'0' => b'\0',
            b'u' => {
                cursor.bump(1);
                Self::parse_unicode(cursor, index_size, source, output);
                return;
            }
            _ => {
                let error = SyntaxError::Msg {
                    msg: "unknown character escape".into(),
                    span: span!(index, index),
                };
                cursor.error(error);
                return;
            }
        };
        cursor.bump(1);
        output.push(value);
    }

    #[inline(always)]
    fn parse_unicode(
        cursor: &mut Cursor<'a>,
        index_size: u32,
        source: &[u8],
        output: &mut Vec<u8>,
    ) {
        let index = cursor.lexer().current_offset();
        if index > index_size {
            return;
        }

        if source[index as usize] != b'{' {
            let error = SyntaxError::Msg {
                msg: "expected '{' here".into(),
                span: span!(index, index),
            };
            cursor.error(error);
            return;
        }

        cursor.bump(1);
        let start = cursor.lexer().current_offset();

        let mut i = 0;
        let mut is_valid = true;
        let mut value: u32 = 0;

        let end = loop {
            let index = cursor.lexer().current_offset();
            if index > index_size {
                break index - 1;
            }

            if i == 6 {
                if source[index as usize] != b'}' {
                    let error = SyntaxError::Msg {
                        msg: "expected '}' here".into(),
                        span: span!(index, index),
                    };
                    cursor.error(error);
                    break index;
                }
                break index - 1;
            }

            if source[index as usize] == b'}' {
                cursor.bump(1);
                break index - 1;
            }

            cursor.bump(1);

            if !source[index as usize].is_ascii_hexdigit() {
                is_valid = false;
                break index;
            }

            let Some(digit) = (source[index as usize] as char).to_digit(16) else {
                is_valid = false;
                continue;
            };
            value = value * 16 + digit;

            i += 1;
        };

        if is_valid {
            if let Some(ch) = char::from_u32(value) {
                let mut buf = [0u8; 4];

                output.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes())
            } else {
                is_valid = false;
            }
        }

        if !is_valid {
            let error = SyntaxError::Msg {
                msg: "invalid unicode value".into(),
                span: span!(start, end),
            };

            cursor.error(error);
        }
    }

    #[inline(always)]
    pub const fn span(&self) -> SpanRange {
        match self {
            Self::Boolean { span, .. } | Self::Integer { span, .. } | Self::Str { span, .. } => {
                *span
            }
            Self::Float {
                integer_span,
                fraction_span,
                ..
            } => {
                let mut span = *fraction_span;
                span.set_start(integer_span.start());
                span
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use {super::*, bumpalo::Bump, lexer::Lexer, tools::cursor::Cursor};

    fn parse<'a>(source: &'a str, bumpalo: &'a Bump) -> Option<ExprLiteral<'a>> {
        let lexer = Lexer::new(source.as_bytes()).unwrap();
        let mut cursor = Cursor::<false>::new(lexer, bumpalo);
        ExprLiteral::parse(&mut cursor)
    }

    fn assert_integer(source: &str, underscores: bool, expected_span: SpanRange) {
        let bumpalo = Bump::new();

        assert_eq!(
            parse(source, &bumpalo).expect("expected an integer literal"),
            ExprLiteral::Integer {
                underscores,
                span: expected_span,
            },
            "input: {source}"
        );
    }

    fn assert_float(
        source: &str,
        integer_underscores: bool,
        fraction_underscores: bool,
        integer_span: SpanRange,
        fraction_span: SpanRange,
    ) {
        let bumpalo = Bump::new();

        assert_eq!(
            parse(source, &bumpalo).expect("expected a float literal"),
            ExprLiteral::Float {
                integer_underscores,
                integer_span,
                fraction_underscores,
                fraction_span,
            },
            "input: {source}"
        );
    }

    fn assert_string(source: &str, expected: &str) {
        let bumpalo = Bump::new();

        let Some(ExprLiteral::Str { value, span }) = parse(source, &bumpalo) else {
            panic!("expected a string literal: {source}");
        };

        assert_eq!(
            value.0,
            expected.as_bytes(),
            "string value mismatch: {source}"
        );

        assert_eq!(
            span,
            span!(0, source.len() as u32 - 1),
            "string span mismatch: {source}"
        );
    }

    // Boolean literals

    #[test]
    fn boolean_literals() {
        let bumpalo = Bump::new();

        assert_eq!(
            parse("true", &bumpalo),
            Some(ExprLiteral::Boolean {
                value: true,
                span: span!(0, 3),
            })
        );

        assert_eq!(
            parse("false", &bumpalo),
            Some(ExprLiteral::Boolean {
                value: false,
                span: span!(0, 4),
            })
        );
    }

    // Integer literals

    #[test]
    fn integer_literals() {
        assert_integer("0", false, span!(0, 0));
        assert_integer("1", false, span!(0, 0));
        assert_integer("10", false, span!(0, 1));
        assert_integer("123456789", false, span!(0, 8));
        assert_integer("1_0", true, span!(0, 2));
        assert_integer("1_000", true, span!(0, 4));
        assert_integer("123_456_789", true, span!(0, 10));
        assert_integer("1_2_3_4_5", true, span!(0, 8));
    }

    // Float literals

    #[test]
    fn float_literals() {
        assert_float("0.0", false, false, span!(0, 0), span!(2, 2));
        assert_float("1.0", false, false, span!(0, 0), span!(2, 2));
        assert_float("10.25", false, false, span!(0, 1), span!(3, 4));
        assert_float("123456.789012", false, false, span!(0, 5), span!(7, 12));
    }

    #[test]
    fn float_literals_with_underscores() {
        assert_float("1_000.0", true, false, span!(0, 4), span!(6, 6));
        assert_float("1.2_5", false, true, span!(0, 0), span!(2, 4));
        assert_float("123_456.789_012", true, true, span!(0, 6), span!(8, 14));
        assert_float("1_2_3.4_5_6", true, true, span!(0, 4), span!(6, 10));
    }

    #[test]
    fn float_without_fraction_digits() {
        assert_integer("1.", false, span!(0, 0));
        assert_integer("100.", false, span!(0, 2));
    }

    #[test]
    fn integer_followed_by_whitespace_and_dot() {
        assert_integer("10 .", false, span!(0, 1));
        assert_integer("123 .", false, span!(0, 2));
    }

    // String literals

    #[test]
    fn string_literals() {
        assert_string(r#""hello""#, "hello");
        assert_string(r#""""#, "");
        assert_string(r#""hello world""#, "hello world");
        assert_string(r#""1234567890""#, "1234567890");
    }

    #[test]
    fn string_literals_with_utf8() {
        assert_string(r#""Türkçe karakterler""#, "Türkçe karakterler");
        assert_string(r#""こんにちは""#, "こんにちは");
        assert_string(r#""你好""#, "你好");
        assert_string(r#""안녕하세요""#, "안녕하세요");
        assert_string(r#""😀""#, "😀");
        assert_string(r#""Hello 🌍 世界""#, "Hello 🌍 世界");
    }

    #[test]
    fn string_escape_characters() {
        assert_string(r#""\"""#, "\"");
        assert_string(r#""\\""#, "\\");
        assert_string(r#""\n""#, "\n");
        assert_string(r#""\r""#, "\r");
        assert_string(r#""\t""#, "\t");
        assert_string(r#""\0""#, "\0");
    }

    #[test]
    fn string_multiple_escape_characters() {
        assert_string(r#""Hello\nWorld\t!""#, "Hello\nWorld\t!");
        assert_string(r#""Quote: \"Hello\"""#, "Quote: \"Hello\"");
        assert_string(r#""Path: C:\\Users\\Test""#, "Path: C:\\Users\\Test");
        assert_string(r#""A\nB\rC\tD\0E""#, "A\nB\rC\tD\0E");
    }

    // Unicode escape sequences

    #[test]
    fn string_unicode_escapes() {
        assert_string(r#""\u{41}""#, "A");
        assert_string(r#""\u{61}""#, "a");
        assert_string(r#""\u{30}""#, "0");
        assert_string(r#""\u{1F600}""#, "😀");
        assert_string(r#""\u{1F680}""#, "🚀");
        assert_string(r#""\u{1F30D}""#, "🌍");
        assert_string(r#""\u{1F4BB}""#, "💻");
    }

    #[test]
    fn string_multiple_unicode_escapes() {
        assert_string(r#""\u{48}\u{65}\u{6C}\u{6C}\u{6F}""#, "Hello");
        assert_string(r#""Hello \u{1F600} \u{1F680}""#, "Hello 😀 🚀");
        assert_string(r#""\u{1F30D}\n\u{1F680}""#, "🌍\n🚀");
    }

    #[test]
    fn string_mixed_utf8_and_escapes() {
        assert_string(r#""Merhaba \u{1F44B}, Dünya!""#, "Merhaba 👋, Dünya!");
        assert_string(r#""Türkçe\nこんにちは\t😀""#, "Türkçe\nこんにちは\t😀");
    }
}
