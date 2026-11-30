use crate::define_keywords;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum PredefinedKind {
    PrimitiveType(PrimitiveTypeKind),
    BuiltinType(BuiltinTypeKind),
    Ident(IdentKind),
}

impl PredefinedKind {
    #[inline(always)]
    pub(crate) fn tokenize(found: &[u8]) -> Option<Self> {
        let kind = if let Some(primitive_type) = PrimitiveTypeKind::matches(found) {
            Self::PrimitiveType(primitive_type)
        } else if let Some(builtin_type) = BuiltinTypeKind::matches(found) {
            Self::BuiltinType(builtin_type)
        } else if let Some(ident_kind) = IdentKind::matches(found) {
            Self::Ident(ident_kind)
        } else {
            return None;
        };

        Some(kind)
    }
}

define_keywords! {
    PrimitiveTypeKind {
        Int      => "int",
        Int8     => "i8",
        Int16    => "i16",
        Int32    => "i32",
        Int64    => "i64",
        Uint     => "uint",
        Uint8    => "u8",
        Uint16   => "u16",
        Uint32   => "u32",
        Uint64   => "u64",
        Float32  => "f32",
        Float64  => "f64",
        Bool     => "bool",
        Str      => "str",
        Never    => "never",
    }
}

impl PrimitiveTypeKind {
    #[inline(always)]
    pub(crate) fn matches(ident: &[u8]) -> Option<Self> {
        use PrimitiveTypeKind::*;

        if matches!(ident[0], b'i' | b'u') {
            let value = match ident {
                b"int" => Int,
                b"i8" => Int8,
                b"i16" => Int16,
                b"i32" => Int32,
                b"i64" => Int64,

                b"uint" => Uint,
                b"u8" => Uint8,
                b"u16" => Uint16,
                b"u32" => Uint32,
                b"u64" => Uint64,
                _ => return None,
            };

            return Some(value);
        }

        let value = match ident {
            b"f32" => Float32,
            b"f64" => Float64,
            b"bool" => Bool,
            b"str" => Str,
            b"never" => Never,
            _ => return None,
        };

        Some(value)
    }
}

define_keywords! {
    BuiltinTypeKind {
        Vector => "vec",
        Map => "map"
    }
}

impl BuiltinTypeKind {
    #[inline(always)]
    pub(crate) fn matches(ident: &[u8]) -> Option<Self> {
        use BuiltinTypeKind::*;
        let value = match ident {
            b"vec" => Vector,
            b"map" => Map,
            _ => return None,
        };

        Some(value)
    }
}

define_keywords! {
    IdentKind {
        SelfType => "Self",
        SelfValue => "self",
        Canvas => "canvas",
    }
}

impl IdentKind {
    #[inline(always)]
    pub(crate) fn matches(ident: &[u8]) -> Option<Self> {
        use IdentKind::*;

        let value = match ident {
            b"Self" => SelfType,
            b"self" => SelfValue,
            b"canvas" => Self::Canvas,
            _ => return None,
        };

        Some(value)
    }
}

/*
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum BuiltinMethod {
    Render,
    Unrender,
    Open,
    Close,
}

impl BuiltinMethod {
    #[inline(always)]
    fn matches(ident: &[u8]) -> Option<Self> {
        use BuiltinMethod::*;

        let value = match ident {
            b"Self" => Render,
            b"self" => Unrender,
            b"open" => Open,
            b"close" => Close,
            _ => return None,
        };

        Some(value)
    }
}
*/
