//! Version and banner constants for CodeBot OS.

pub const OS_NAME: &str = "CodeBot OS";
pub const OS_VERSION: &str = "0.1.0-alpha";
pub const OS_ARCH: &str = "x86_64";
pub const OS_BUILD_DATE: &str = "2026-11-23";

/// Return formatted OS startup banner.
pub fn os_banner() -> &'static str {
    "=====================================================\n\
     *  CodeBot OS (Nexaris-Inc) - Version 0.1.0-alpha   *\n\
     *  Architecture: x86_64 Bare-Metal Microkernel      *\n\
     *  Drivers: 16550 UART (COM1) + VGA Text Buffer     *\n\
     =====================================================\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_banner() {
        let banner = os_banner();
        assert!(banner.contains("CodeBot OS"));
        assert!(banner.contains("x86_64"));
    }
}
