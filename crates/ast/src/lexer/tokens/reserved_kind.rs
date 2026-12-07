use crate::define_keywords;

define_keywords! {
    ReservedKind {
        Do => "do",
        Try => "try",
        Own => "own",
        Move => "move",
        Skip => "skip",
        Jump => "jump",
        Test => "test",
        Defer => "defer",
        Extern => "extern",
        Static => "static",
        Isolate => "isolate",
        Required => "required",
        Union => "union",
        Drop => "drop"
    }
}

impl ReservedKind {
    #[inline(always)]
    pub(crate) fn tokenize(ident: &[u8]) -> Option<Self> {
        let value = match ident {
            b"do" => Self::Do,
            b"try" => Self::Try,
            b"own" => Self::Own,

            b"move" => Self::Move,
            b"jump" => Self::Jump,
            b"skip" => Self::Skip,
            b"test" => Self::Test,
            b"drop" => Self::Drop,

            b"defer" => Self::Defer,

            b"extern" => Self::Extern,
            b"static" => Self::Static,
            b"isolate" => Self::Isolate,

            b"required" => Self::Required,

            b"union" => Self::Union,

            _ => return None,
        };

        Some(value)
    }
}
