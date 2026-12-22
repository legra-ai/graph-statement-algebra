/// Which part of a sequence of solutions to keep.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Slice {
    offset: u64,
    limit: Option<u64>,
}

impl Slice {
    /// Skips `offset` solutions, then keeps at most `limit` of the rest, or all
    /// of them when `limit` is `None`.
    #[must_use]
    pub const fn new(offset: u64, limit: Option<u64>) -> Self {
        Self { offset, limit }
    }

    /// How many solutions are skipped.
    #[must_use]
    pub const fn offset(self) -> u64 {
        self.offset
    }

    /// How many solutions are kept at most.
    #[must_use]
    pub const fn limit(self) -> Option<u64> {
        self.limit
    }
}
