use crate::{
    Span,
    parser::parse::{Variable, VariableName},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum DestructuredVariable<'a> {
    Tuple {
        items: &'a [DestructuredField<'a>],
        span: Span,
    },
    Enum {
        target: VariableName<'a>,
        fields: &'a [DestructuredField<'a>],
        span: Span,
    },
    Struct {
        target: VariableName<'a>,
        fields: &'a [DestructuredField<'a>],
        span: Span,
    },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum DestructuredField<'a> {
    /// `foo`
    Value(Variable<'a>),

    /// `foo: bar`
    Renamed {
        key: VariableName<'a>,
        value: Variable<'a>,
    },
}

impl<'a> DestructuredVariable<'a> {
    #[inline(always)]
    pub const fn span(&self) -> Span {
        match self {
            Self::Tuple { span, .. } | Self::Enum { span, .. } | Self::Struct { span, .. } => *span,
        }
    }
}
