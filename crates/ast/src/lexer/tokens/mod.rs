mod keyword_kind;
mod operator_kind;
mod predefined_kind;
mod reserved_kind;

pub use keyword_kind::*;
pub use operator_kind::*;
pub use predefined_kind::*;
pub use reserved_kind::*;

#[macro_export]
macro_rules! define_keywords {
    ($name:ident { $($variant:ident => $keyword:literal),* $(,)? }) => {
        #[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            #[inline(always)]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $keyword),*
                }
            }

            #[inline(always)]
            pub const fn as_list() -> &'static [&'static str] {
                &[$($keyword),*]
            }
        }
    };
}
