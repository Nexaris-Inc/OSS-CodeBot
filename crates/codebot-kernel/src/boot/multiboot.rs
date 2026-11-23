//! Multiboot2 Specification Header definitions.

pub const MULTIBOOT2_MAGIC: u32 = 0xe85250d6;
pub const MULTIBOOT2_ARCH_I386: u32 = 0; // standard architecture code for x86/x86_64 boot
pub const MULTIBOOT2_HEADER_TAG_END: u16 = 0;

#[repr(C, align(8))]
pub struct MultibootHeader {
    pub magic: u32,
    pub architecture: u32,
    pub header_length: u32,
    pub checksum: u32,
    // End tag
    pub end_type: u16,
    pub end_flags: u16,
    pub end_size: u32,
}

impl MultibootHeader {
    pub const fn new() -> Self {
        let magic = MULTIBOOT2_MAGIC;
        let arch = MULTIBOOT2_ARCH_I386;
        let length = core::mem::size_of::<Self>() as u32;
        // Checksum formula: -(magic + arch + length)
        let checksum = (0x100000000u64.wrapping_sub((magic as u64) + (arch as u64) + (length as u64))) as u32;

        Self {
            magic,
            architecture: arch,
            header_length: length,
            checksum,
            end_type: MULTIBOOT2_HEADER_TAG_END,
            end_flags: 0,
            end_size: 8,
        }
    }
}

/// Placed in the `.multiboot_header` ELF section.
#[no_mangle]
#[link_section = ".multiboot_header"]
pub static MULTIBOOT_HEADER: MultibootHeader = MultibootHeader::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiboot_checksum() {
        let header = MultibootHeader::new();
        let sum = header.magic.wrapping_add(header.architecture).wrapping_add(header.header_length).wrapping_add(header.checksum);
        assert_eq!(sum, 0);
    }
}
