mod span;
mod wrappers;

pub use {span::*, wrappers::*};

use std::borrow::Cow;

/// Errors that can occur while parsing source code.
#[derive(Debug, PartialEq, Eq)]
pub enum SyntaxError {
    MissingClosingSuggested {
        /// The span of the unclosed opening punctuation.
        unclosed_mark: Span,

        /// The recommended position to insert the missing closing punctuation.
        expected_at: u32,

        /// The expected closing punctuation.
        punct: u8,
    },

    ExpectedClosing {
        span: Span,
        punct: u8,
    },

    /// A custom parsing error.
    Msg {
        msg: Cow<'static, str>,
        span: Span,
    },
}
