#!/usr/bin/env python3
"""Tests for scripts/os/run_qemu.py."""

import unittest
from unittest.mock import patch
from pathlib import Path
import sys

SCRIPTS_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS_DIR / "os"))

import run_qemu


class TestRunQemu(unittest.TestCase):
    @patch("run_qemu.check_qemu", return_value=None)
    def test_main_when_qemu_missing(self, mock_check):
        # Should gracefully display help message and return 0
        with patch("sys.argv", ["run_qemu.py"]):
            ret = run_qemu.main()
            self.assertEqual(ret, 0)


if __name__ == "__main__":
    unittest.main()
