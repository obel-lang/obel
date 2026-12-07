use crate::ByteSlice;

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
#[repr(transparent)]
pub struct Span(u64);

impl Span {
    #[inline(always)]
    pub const fn new(start: u32, end: u32) -> Self {
        let value = ((start as u64) << 32) | end as u64;
        Self(value)
    }

    #[inline(always)]
    pub const fn start(self) -> u32 {
        (self.0 >> 32) as u32
    }

    #[inline(always)]
    pub const fn end(self) -> u32 {
        self.0 as u32
    }

    #[inline(always)]
    pub fn as_slice<'a>(&self, source: &'a [u8]) -> ByteSlice<'a> {
        ByteSlice(&source[self.start() as usize..=self.end() as usize])
    }

    #[inline(always)]
    pub const fn set_start(&mut self, start: u32) {
        self.0 = ((start as u64) << 32) | (self.0 & 0xFFFF_FFFF);
    }

    #[inline(always)]
    pub const fn set_end(&mut self, end: u32) {
        self.0 = (self.0 & 0xFFFF_FFFF_0000_0000) | end as u64;
    }

    #[inline(always)]
    pub const fn is_zero_width(&self) -> bool {
        self.start() == self.end()
    }
}

impl std::fmt::Debug for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..={}", self.start(), self.end())
    }
}

#[macro_export]
macro_rules! span {
    ($start:expr, $end:expr) => {
        $crate::Span::new($start, $end)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_and_getters() {
        let span = Span::new(10, 20);
        assert_eq!(span.start(), 10);
        assert_eq!(span.end(), 20);
    }

    #[test]
    fn test_const_evaluation() {
        const SPAN: Span = Span::new(100, 200);
        assert_eq!(SPAN.start(), 100);
        assert_eq!(SPAN.end(), 200);
    }

    #[test]
    fn test_macro() {
        let span = span!(5, 15);
        assert_eq!(span.start(), 5);
        assert_eq!(span.end(), 15);
    }

    #[test]
    fn test_debug_format() {
        let span = Span::new(42, 108);
        assert_eq!(format!("{:?}", span), "42..=108");
    }

    #[test]
    fn test_edge_cases() {
        let span_zero = Span::new(0, 0);
        assert_eq!(span_zero.start(), 0);
        assert_eq!(span_zero.end(), 0);

        let span_max = Span::new(u32::MAX, u32::MAX);
        assert_eq!(span_max.start(), u32::MAX);
        assert_eq!(span_max.end(), u32::MAX);
    }

    #[test]
    fn test_traits() {
        let s1 = Span::new(1, 2);
        let s2 = Span::new(1, 2);
        let s3 = Span::new(3, 4);

        // PartialEq, Eq
        assert_eq!(s1, s2);
        assert_ne!(s1, s3);

        // Clone, Copy
        let s4 = s1;
        assert_eq!(s1, s4);

        // Hash
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(s1);
        assert!(set.contains(&s2));
        assert!(!set.contains(&s3));
    }
}
