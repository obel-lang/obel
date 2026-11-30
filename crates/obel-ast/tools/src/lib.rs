use {lexer::SpanRange, std::borrow::Cow};

pub mod cursor;

/// Errors that can occur while parsing source code.
#[derive(Debug, PartialEq, Eq)]
pub enum SyntaxError {
    MissingClosingSuggested {
        /// The span of the unclosed opening punctuation.
        unclosed_mark: SpanRange,

        /// The recommended position to insert the missing closing punctuation.
        expected_at: u32,

        /// The expected closing punctuation.
        punct: u8,
    },

    ExpectedClosing {
        span: SpanRange,
        punct: u8,
    },

    /// A custom parsing error.
    Msg {
        msg: Cow<'static, str>,
        span: SpanRange,
    },
}

/*
#[repr(transparent)]
#[derive(PartialEq, Eq)]
pub struct ReverseItems<'a, T> {
    items: Vec<'a, T>,
}

impl<'a, T> ReverseItems<'a, T> {
    #[inline(always)]
    pub const fn new(items: Vec<'a, T>) -> Self {
        Self { items }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[inline(always)]
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.items.iter().rev()
    }

    #[inline(always)]
    pub fn first(&mut self) -> Option<&T> {
        self.items.last()
    }

    #[inline(always)]
    pub fn last(&self) -> Option<&T> {
        self.items.first()
    }

    #[inline(always)]
    pub fn get(&self, index: usize) -> Option<&T> {
        self.items.get(self.len().checked_sub(index + 1)?)
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for ReverseItems<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
*/
