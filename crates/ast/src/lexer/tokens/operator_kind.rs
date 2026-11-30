use crate::{define_keywords, lexer};

define_keywords! {
    OperatorKind {
        Add                 => "+=",
        Minus               => "-=",
        Power               => "*=",
        Mod                 => "%=",
        Div                 => "/=",
        BitwiseOr           => "|=",
        BitwiseAnd          => "&=",
        BitwiseXor          => "^=",
        Equal               => "==",
        NotEqual            => "!=",
        LessThanOrEqual     => "<=",
        GreaterThanOrEqual  => ">=",
        // LogicalAnd          => "&&",
        // LogicalOr           => "||",
        RefMut              => "&mut",
        RefCopy             => "&copy",
        ValueRange          => "..",
        PathSep             => "::",
        Arrow               => "->",
        FatArrow            => "=>",
    }
}

impl OperatorKind {
    #[inline(always)]
    pub(crate) fn tokenize(
        found: &[u8; 2],
        controller: &mut impl lexer::LexerController,
    ) -> Option<Self> {
        let last_byte = &found[1];

        if last_byte == &b'=' {
            let value = match &found[0] {
                b'+' => Self::Add,
                b'-' => Self::Minus,
                b'*' => Self::Power,
                b'%' => Self::Mod,
                b'/' => Self::Div,
                b'|' => Self::BitwiseOr,
                b'&' => Self::BitwiseAnd,
                b'^' => Self::BitwiseXor,
                b'=' => Self::Equal,
                b'!' => Self::NotEqual,
                b'<' => Self::LessThanOrEqual,
                b'>' => Self::GreaterThanOrEqual,
                _ => return None,
            };
            return Some(value);
        }

        if matches!(last_byte, b'm' | b'c') {
            let value = match last_byte {
                b'm' => {
                    if !controller.if_peek_bump(b"ut") {
                        return None;
                    }
                    Self::RefMut
                }
                b'c' => {
                    if !controller.if_peek_bump(b"opy") {
                        return None;
                    }
                    Self::RefCopy
                }
                _ => return None,
            };
            return Some(value);
        }

        let value = match found {
            //  b"&&" => Self::LogicalAnd,
            // b"||" => Self::LogicalOr,
            b".." => Self::ValueRange,
            b"::" => Self::PathSep,
            b"->" => Self::Arrow,
            b"=>" => Self::FatArrow,
            _ => return None,
        };
        Some(value)
    }
}
