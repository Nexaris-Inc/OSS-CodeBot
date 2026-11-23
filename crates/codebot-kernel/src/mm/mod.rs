//! Memory management foundations for CodeBot OS.

pub const PAGE_SIZE: usize = 4096;

/// Represents a region of physical memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRegion {
    pub start_addr: usize,
    pub length: usize,
    pub is_usable: bool,
}

impl MemoryRegion {
    pub const fn new(start_addr: usize, length: usize, is_usable: bool) -> Self {
        Self {
            start_addr,
            length,
            is_usable,
        }
    }
}

pub fn init() {
    // Memory initialization placeholder for OS Phase 2
}
