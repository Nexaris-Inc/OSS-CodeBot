#!/usr/bin/env python3
"""Run CodeBot OS in QEMU emulator.

Usage:
    python scripts/os/run_qemu.py [--build] [--serial-only] [--curses]

This script builds the CodeBot OS microkernel and launches QEMU x86_64 emulator.
"""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent.parent


def check_qemu() -> str | None:
    """Find qemu-system-x86_64 binary if available."""
    qemu_cmd = shutil.which("qemu-system-x86_64")
    if not qemu_cmd and sys.platform == "win32":
        candidate = Path("C:/Program Files/qemu/qemu-system-x86_64.exe")
        if candidate.exists():
            return str(candidate)
    return qemu_cmd


def build_kernel(release: bool = False) -> Path:
    """Build the kernel ELF binary."""
    print("Building codebot-kernel...")
    cargo = shutil.which("cargo")
    if not cargo:
        raise RuntimeError("cargo executable not found in PATH")

    cmd = [
        cargo,
        "build",
        "-p",
        "codebot-kernel",
        "--target",
        "x86_64-unknown-none",
    ]
    if release:
        cmd.append("--release")

    subprocess.run(cmd, cwd=REPO_ROOT, check=True)
    mode = "release" if release else "debug"
    kernel_path = REPO_ROOT / "target" / "x86_64-unknown-none" / mode / "codebot-kernel"
    return kernel_path


def main() -> int:
    parser = argparse.ArgumentParser(description="Build and run CodeBot OS in QEMU")
    parser.add_argument("--build", action="store_true", help="Compile kernel binary before running")
    parser.add_argument("--release", action="store_true", help="Build with release optimizations")
    parser.add_argument("--serial-only", action="store_true", help="Run in nographic mode redirecting COM1 to stdio")
    parser.add_argument("--curses", action="store_true", help="Use curses display for text console")
    args = parser.parse_args()

    qemu = check_qemu()
    if not qemu:
        print("[WARNING] 'qemu-system-x86_64' was not detected in PATH.")
        print("To run CodeBot OS, please install QEMU:")
        print("  - Windows: winget install SoftwareFreedomConservancy.QEMU")
        print("  - macOS:   brew install qemu")
        print("  - Linux:   sudo apt install qemu-system-x86")
        print("\nQEMU command line would be:")
        print("  qemu-system-x86_64 -kernel <target/x86_64-unknown-none/debug/codebot-kernel> -serial stdio")
        return 0

    mode = "release" if args.release else "debug"
    kernel_path = REPO_ROOT / "target" / "x86_64-unknown-none" / mode / "codebot-kernel"

    if args.build or not kernel_path.exists():
        try:
            kernel_path = build_kernel(args.release)
        except Exception as e:
            print(f"[ERROR] Kernel build failed: {e}")
            return 1

    cmd = [
        qemu,
        "-kernel",
        str(kernel_path),
        "-serial",
        "stdio",
    ]

    if args.serial_only:
        cmd.append("-nographic")
    elif args.curses:
        cmd.extend(["-display", "curses"])

    print(f"Launching QEMU: {' '.join(cmd)}")
    try:
        return subprocess.run(cmd).returncode
    except KeyboardInterrupt:
        print("\nQEMU stopped by user.")
        return 0


if __name__ == "__main__":
    sys.exit(main())
