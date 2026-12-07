use {
    crate::{
        Span, SyntaxError,
        lexer::{Lexer, Token, TokenKind},
        span,
    },
    bumpalo::{Bump, collections::Vec},
};

#[derive(Debug)]
pub struct Cursor<'a, const HANDLE_DOCS: bool = false> {
    pub lexer: Lexer<'a>,
    pub bumpalo: &'a Bump,
    bumping_token: Option<Token>,

    /// Stores the end offset of the last meaningful token, ignoring EOF,
    /// comments, and whitespace.
    ///
    /// This helps preserve the correct end position of a syntax construct.
    /// For example, in `fn // Some comment`, the comment shouldn't extend
    /// the range of the `fn` token.
    last_token_end: u32,
    pub syntax_errors: Vec<'a, SyntaxError>,

    docs: Vec<'a, Doc<'a>>,
}

#[derive(Debug)]
pub struct Doc<'a> {
    /// The associated documentation stack for the relevant token
    pub docs: Vec<'a, Span>,
    /// Byte offset in the source buffer
    pub source_offset: u32,
}

impl<'a> Doc<'a> {
    #[inline(always)]
    pub const fn new(docs: Vec<'a, Span>, source_offset: u32) -> Self {
        Self {
            docs,
            source_offset,
        }
    }
}

impl<'a, const HANDLE_DOCS: bool> Cursor<'a, HANDLE_DOCS> {
    #[inline(always)]
    pub fn new(lexer: Lexer<'a>, bump: &'a Bump) -> Cursor<'a, false> {
        Cursor {
            lexer,
            bumpalo: bump,
            bumping_token: None,
            last_token_end: 0,
            syntax_errors: Vec::new_in(bump),
            docs: Vec::new_in(bump),
        }
    }

    #[inline(always)]
    pub fn with_docs(self) -> Cursor<'a, true> {
        Cursor {
            lexer: self.lexer,
            bumpalo: self.bumpalo,
            bumping_token: self.bumping_token,
            last_token_end: self.last_token_end,
            syntax_errors: self.syntax_errors,
            docs: self.docs,
        }
    }

    #[inline(always)]
    pub fn alloc<T>(&self, value: T) -> &'a T {
        self.bumpalo.alloc(value)
    }

    #[inline(always)]
    pub fn alloc_vec<T>(&self) -> Vec<'a, T> {
        Vec::new_in(self.bumpalo)
    }

    #[inline]
    pub fn next(&mut self) -> Token {
        if let Some(token) = self.bumping_token.take() {
            self.lexer.bump_to(token.span.end() + 1);
            return token;
        }

        let mut docs = if HANDLE_DOCS {
            Some(self.alloc_vec())
        } else {
            None
        };

        let token = loop {
            let token = self.lexer.next();

            match token.kind {
                TokenKind::NewLine | TokenKind::BlockComment(true) => continue,
                TokenKind::BlockComment(false) => {
                    self.err_unclosed_block_comment(token.span);
                    continue;
                }
                TokenKind::DocComment => {
                    if HANDLE_DOCS {
                        unsafe { docs.as_mut().unwrap_unchecked() }.push(token.span);
                    }
                    continue;
                }
                TokenKind::Eof => break token,
                _ => {
                    self.last_token_end = token.span.end();
                    break token;
                }
            }
        };

        if HANDLE_DOCS {
            let source_offset = token.span.start();
            self.docs
                .push(Doc::new(unsafe { docs.unwrap_unchecked() }, source_offset));
        }

        token
    }

    #[inline(always)]
    pub fn bump_to_token(&mut self, token: Token) {
        self.lexer.bump_to(if token.kind.is_eof() {
            self.lexer.last_offset() + 1
        } else {
            token.span.start()
        });

        self.bumping_token = Some(token);
    }

    #[inline(always)]
    pub fn bump(&mut self, size: u32) {
        self.lexer.bump(size);
    }

    #[inline(always)]
    pub fn bump_to(&mut self, offset: u32) {
        self.lexer.bump_to(offset);
    }

    #[inline(always)]
    pub fn error(&mut self, error: SyntaxError) {
        self.syntax_errors.push(error);
    }

    #[inline(always)]
    pub fn lexer(&self) -> &Lexer<'a> {
        &self.lexer
    }

    #[inline(always)]
    pub fn last_token_end(&self) -> Span {
        span!(self.last_token_end, self.last_token_end)
    }

    #[cold]
    #[inline(never)]
    fn err_unclosed_block_comment(&mut self, span: Span) {
        let value = SyntaxError::Msg {
            msg: "this block comment is never closed".into(),
            span,
        };
        self.syntax_errors.push(value);
    }
}
