use crate::define_keywords;

define_keywords! {
    KeywordKind {
        Fn => "fn",
        As => "as",
        In => "in",
        If => "if",
        Mod => "mod",
        Use => "use",
        Pub => "pub",
        For => "for",
        Let => "let",
        Mut => "mut",
        Mem => "mem",
        Return => "return",
        Enum => "enum",
        Type => "type",
        Node => "node",
        Else => "else",
        Loop => "loop",
        Trait => "trait",
        Const => "const",
        Unmut => "unmut",
        Match => "match",
        Break => "break",
        Async => "async",
        Struct => "struct",
        Window => "window",
        Default => "default",
        Continue => "continue",
        Native => "native",
        Detach => "detach"
    }
}

impl KeywordKind {
    #[inline(always)]
    pub(crate) fn tokenize(ident: &[u8]) -> Option<Self> {
        let value = match ident {
            b"fn" => Self::Fn,

            b"as" => Self::As,
            b"if" => Self::If,
            b"in" => Self::In,

            b"mem" => Self::Mem,
            b"let" => Self::Let,
            b"mut" => Self::Mut,
            b"mod" => Self::Mod,
            b"use" => Self::Use,
            b"pub" => Self::Pub,
            b"for" => Self::For,
            b"return" => Self::Return,

            b"enum" => Self::Enum,
            b"type" => Self::Type,
            b"node" => Self::Node,
            b"else" => Self::Else,
            b"loop" => Self::Loop,

            b"trait" => Self::Trait,
            b"const" => Self::Const,
            b"unmut" => Self::Unmut,
            b"match" => Self::Match,
            b"break" => Self::Break,
            b"async" => Self::Async,

            b"struct" => Self::Struct,
            b"window" => Self::Window,
            b"detach" => Self::Detach,

            b"default" => Self::Default,
            b"native" => Self::Native,
            b"continue" => Self::Continue,
            _ => return None,
        };

        Some(value)
    }
}
