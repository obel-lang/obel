use {
    crate::{
        Punct,
        lexer::{
            KeywordKind, LexerController, OperatorKind, PredefinedKind, ReservedKind, Token,
            TokenKind,
        },
        span,
    },
    std::fmt::Debug,
    unicode_general_category::{GeneralCategory, get_general_category},
};

/// Note: Lexer source positions and token spans use **inclusive end offsets**.
/// This means a token spanning bytes 0 to 3 includes the byte at index 3.
/// When slicing the source bytes, remember to use `start..=end` (or `start..(end + 1)`)
#[derive(Debug)]
pub struct Lexer<'a> {
    pub(crate) source: &'a [u8],
    pub(crate) current_offset: u32,
    pub(crate) last_offset: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SourceError {
    Empty,
    TooLong,
}

impl<'a> Lexer<'a> {
    #[inline(always)]
    pub const fn new(source: &'a [u8]) -> Result<Self, SourceError> {
        let size = source.len();
        if size > (u32::MAX as usize) {
            Err(SourceError::TooLong)
        } else if size == 0 {
            Err(SourceError::Empty)
        } else {
            Ok(Self {
                source,
                current_offset: 0,
                last_offset: (size - 1) as u32,
            })
        }
    }

    #[inline(always)]
    pub const fn source(&self) -> &'a [u8] {
        self.source
    }

    #[inline(always)]
    pub const fn bump(&mut self, size: u32) {
        self.current_offset += size
    }

    #[inline(always)]
    pub const fn bump_to(&mut self, offset: u32) {
        self.current_offset = offset
    }

    #[inline(always)]
    pub const fn bump_back(&mut self, size: u32) {
        self.current_offset -= size
    }

    #[inline(always)]
    pub const fn current_offset(&self) -> u32 {
        self.current_offset
    }

    #[inline(always)]
    pub const fn is_next_eof(&self) -> bool {
        self.current_offset > self.last_offset
    }

    #[inline(always)]
    pub const fn last_offset(&self) -> u32 {
        self.last_offset
    }

    #[inline(always)]
    pub fn peek_byte(&self, lookahead: u32) -> Option<&u8> {
        self.source.get((self.current_offset + lookahead) as usize)
    }

    #[inline(always)]
    pub(in crate::lexer) fn consume_while(
        &mut self,
        matches: impl Fn(u8) -> bool,
    ) -> Option<(u8, u32)> {
        if self.current_offset > self.last_offset {
            return None;
        }

        let value = loop {
            let Some(byte) = self.source.get(self.current_offset as usize) else {
                break (self.source[self.last_offset as usize], self.last_offset);
            };

            if !matches(*byte) {
                let result = (*byte, self.current_offset.saturating_sub(1));
                break result;
            }

            self.bump(1);
        };

        Some(value)
    }

    #[inline(always)]
    pub fn next(&mut self) -> Token {
        loop {
            let Some(byte) = self.peek_byte(0) else {
                let kind = TokenKind::Eof;
                let span = span!(self.last_offset, self.last_offset);
                break Token::new(kind, span);
            };

            if byte.is_ascii_whitespace() {
                if byte == &b'\n' {
                    let kind = TokenKind::NewLine;
                    let span = span!(self.current_offset, self.current_offset);
                    self.bump(1);
                    return Token::new(kind, span);
                }
                self.bump(1);

                continue;
            }

            if byte.is_ascii_punctuation() {
                break if byte == &b'/' {
                    self.handle_slash()
                } else if byte == &b'_' {
                    self.handle_ident()
                } else {
                    self.handle_punctuation(*byte)
                };
            }

            break if byte.is_ascii_digit() {
                self.handle_digit()
            } else {
                self.handle_ident()
            };
        }
    }

    #[inline(always)]
    fn handle_slash(&mut self) -> Token {
        if let Some(next) = self.peek_byte(1) {
            if next == &b'/' {
                let start = self.current_offset;

                self.bump(2);
                let is_doc = self.peek_byte(0) == Some(&b'/');

                let rest = &self.source[self.current_offset as usize..];

                let end = if let Some(offset) = memchr::memchr(b'\n', rest) {
                    let offset = offset as u32 + 1;
                    self.bump(offset);
                    start + offset
                } else {
                    self.bump_to(self.last_offset + 1);
                    self.last_offset
                };

                let kind = if is_doc {
                    TokenKind::DocComment
                } else {
                    TokenKind::LineComment
                };

                let span = span!(start, end);

                return Token::new(kind, span);
            }
            if next == &b'*' {
                let start = self.current_offset;
                self.bump(2);
                let rest = &self.source[self.current_offset as usize..];
                let (end, is_closed) = if let Some(offset) = memchr::memmem::find(rest, b"*/") {
                    self.bump(offset as u32 + 2);
                    (offset as u32 + 3, true)
                } else {
                    (self.current_offset - 1, false)
                };

                let kind = TokenKind::BlockComment(is_closed);
                let span = span!(start, end);

                return Token::new(kind, span);
            }
        }

        self.handle_punctuation(b'/')
    }

    #[inline(always)]
    fn handle_digit(&mut self) -> Token {
        let mut has_underscores = false;

        let start = self.current_offset;
        let end = loop {
            let Some((found, end)) = self.consume_while(|byte| byte.is_ascii_digit()) else {
                break self.last_offset;
            };

            if found == b'_' {
                has_underscores = true;
                self.bump(1);

                continue;
            }

            break end;
        };

        let kind = TokenKind::Number(has_underscores);
        let span = span!(start, end);

        Token::new(kind, span)
    }

    #[inline(always)]
    fn handle_punctuation(&mut self, current_byte: u8) -> Token {
        let start = self.current_offset;

        let next_byte = self.peek_byte(1);
        if let Some(next_byte) = next_byte
            && !next_byte.is_ascii_whitespace()
        {
            let next_byte = *next_byte;
            self.bump(1);
            if let Some(op) = OperatorKind::tokenize(&[current_byte, next_byte], self) {
                let kind = TokenKind::Operator(op);
                let end = self.current_offset;

                let span = span!(start, end);

                self.bump(1);
                return Token::new(kind, span);
            }
            self.bump_back(1);
        }

        let kind = TokenKind::Punctuation(Punct(current_byte));
        let end = self.current_offset;
        let span = span!(start, end);

        self.bump(1);

        Token::new(kind, span)
    }

    #[inline(always)]
    fn handle_ident(&mut self) -> Token {
        let start = self.current_offset;

        let mut has_valid = true;
        loop {
            let byte = unsafe { self.source().get_unchecked(self.current_offset as usize) };

            let is_valid = byte.is_ascii_uppercase()
                || byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || byte == &b'_';

            if !is_valid && has_valid {
                has_valid = self.validate_utf8(*byte);
            }

            let Some(next) = self.peek_byte(1) else {
                break;
            };

            if next != &b'_' && (next.is_ascii_punctuation() || next.is_ascii_whitespace()) {
                break;
            }

            self.bump(1);
        }

        let end = self.current_offset;
        if !has_valid {
            let span = span!(start, end);
            self.bump(1);
            let kind = TokenKind::Identifier(super::IdentifierResult::Invalid);
            return Token::new(kind, span);
        }

        let ident = &self.source[start as usize..=end as usize];
        let kind = if matches!(ident, b"true" | b"false") {
            TokenKind::Boolean(ident == b"true")
        } else if let Some(keyword) = KeywordKind::tokenize(ident) {
            TokenKind::Keyword(keyword)
        } else if let Some(predefined) = PredefinedKind::tokenize(ident) {
            TokenKind::Predefined(predefined)
        } else if let Some(reserved) = ReservedKind::tokenize(ident) {
            TokenKind::Reserved(reserved)
        } else {
            TokenKind::Identifier(super::IdentifierResult::Valid)
        };

        let end = self.current_offset;
        let span = span!(start, end);
        self.bump(1);

        Token::new(kind, span)
    }

    #[inline(always)]
    fn validate_utf8(&mut self, byte: u8) -> bool {
        let size = match byte {
            0x00..=0x7F => 0,
            0xC2..=0xDF => 1,
            0xE0..=0xEF => 2,
            0xF0..=0xF4 => 3,
            _ => 0,
        };

        let offset = size + self.current_offset as u32;
        if offset > self.last_offset {
            self.bump_to(self.last_offset);
            return false;
        }
        let bytes = &self.source[self.current_offset as usize..=offset as usize];
        self.bump_to(offset);
        self.has_valid_ident_bytes(bytes)
    }

    #[inline(always)]
    fn has_valid_ident_bytes(&mut self, bytes: &[u8]) -> bool {
        let Ok(result) = std::str::from_utf8(bytes) else {
            return false;
        };

        let Some(char) = result.chars().next() else {
            return false;
        };

        matches!(
            get_general_category(char),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::OtherLetter
        )
    }
}

impl<'a> LexerController for Lexer<'a> {
    #[inline(always)]
    fn if_peek_bump<const N: usize>(&mut self, continuation_bytes: &[u8; N]) -> bool {
        let mut lookahead = 1;
        for byte in continuation_bytes {
            if self.peek_byte(lookahead) == Some(byte) {
                lookahead += 1;
                continue;
            }

            return false;
        }

        self.bump(continuation_bytes.len() as u32);

        true
    }
}
