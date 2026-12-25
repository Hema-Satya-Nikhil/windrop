#!/usr/bin/env python3
"""Regression tests for Windrop's RTL8822CE patch.

The patcher expects a winawdl root containing:
  upstream/devourer/
  radio/CMakeLists.txt

These tests use isolated temporary copies and fail (rather than silently skip)
when the pinned dependency checkout is missing.
"""

from __future__ import annotations

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

SCRIPT_DIR = pathlib.Path(__file__).resolve().parent
REPO_DIR = SCRIPT_DIR.parent
PATCH_SCRIPT = REPO_DIR / "scripts" / "patch-radio-c822.py"
SOURCE_DIR = REPO_DIR / "third_party" / "winawdl" / "upstream" / "devourer"
RADIO_CMAKE = REPO_DIR / "third_party" / "winawdl" / "radio" / "CMakeLists.txt"


def make_fixture(source_dir: pathlib.Path, line_ending: str | None = None) -> pathlib.Path:
    """Create a disposable winawdl tree at the exact paths used by the patcher."""
    if not source_dir.is_dir():
        raise FileNotFoundError(f"Pinned Devourer source is missing: {source_dir}")
    if not RADIO_CMAKE.is_file():
        raise FileNotFoundError(f"winawdl radio CMakeLists.txt is missing: {RADIO_CMAKE}")
    temp_root = pathlib.Path(tempfile.mkdtemp(prefix="windrop_rtl8822ce_"))
    winawdl = temp_root / "winawdl"
    devourer = winawdl / "upstream" / "devourer"
    devourer.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(source_dir, devourer, ignore=shutil.ignore_patterns(".git"))
    (winawdl / "radio").mkdir(parents=True)
    shutil.copy2(RADIO_CMAKE, winawdl / "radio" / "CMakeLists.txt")

    if line_ending is not None:
        transport = devourer / "src" / "PcieTransportWin.cpp"
        raw = transport.read_bytes()
        normalized = raw.replace(b"\r\n", b"\n").replace(b"\r", b"\n")
        transport.write_bytes(normalized.replace(b"\n", line_ending.encode("ascii")))
    return winawdl


def run_patch(winawdl: pathlib.Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(PATCH_SCRIPT), str(winawdl)],
        cwd=REPO_DIR,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )


def test_patch_applies_cleanly() -> None:
    winawdl = make_fixture(SOURCE_DIR)
    try:
        result = run_patch(winawdl)
        assert result.returncode == 0, result.stdout + "\n" + result.stderr
        transport = (winawdl / "upstream/devourer/src/PcieTransportWin.cpp").read_text(encoding="utf-8")
        assert "info.version != REGPROXY_VERSION && info.version != 4u" in transport
        assert "REGPROXY_PCI_CMD pci_cmd{}" in transport
        assert "const bool single_run = _os->head.empty()" in transport
        cmake = (winawdl / "radio/CMakeLists.txt").read_text(encoding="utf-8")
        assert 'set(DEVOURER_JAGUAR3_8822C ON CACHE BOOL "" FORCE)' in cmake
    finally:
        shutil.rmtree(winawdl.parent, ignore_errors=True)


def test_patch_is_idempotent() -> None:
    winawdl = make_fixture(SOURCE_DIR)
    try:
        first = run_patch(winawdl)
        assert first.returncode == 0, first.stdout + "\n" + first.stderr
        second = run_patch(winawdl)
        assert second.returncode == 0, second.stdout + "\n" + second.stderr
        assert "already applied" in second.stdout.lower()
    finally:
        shutil.rmtree(winawdl.parent, ignore_errors=True)


def test_patch_supports_lf_and_crlf() -> None:
    for eol in ("\n", "\r\n"):
        winawdl = make_fixture(SOURCE_DIR, eol)
        try:
            result = run_patch(winawdl)
            assert result.returncode == 0, (
                f"line ending {eol!r}:\n{result.stdout}\n{result.stderr}"
            )
        finally:
            shutil.rmtree(winawdl.parent, ignore_errors=True)


def test_incompatible_source_fails_without_partial_success() -> None:
    winawdl = make_fixture(SOURCE_DIR)
    try:
        target = winawdl / "upstream/devourer/src/PcieTransportWin.cpp"
        target.write_text("// deliberately incompatible source\n", encoding="utf-8")
        result = run_patch(winawdl)
        assert result.returncode != 0, "patch unexpectedly accepted incompatible source"
        assert "no longer matches" in (result.stdout + result.stderr).lower()
    finally:
        shutil.rmtree(winawdl.parent, ignore_errors=True)


def main() -> int:
    tests = [
        test_patch_applies_cleanly,
        test_patch_is_idempotent,
        test_patch_supports_lf_and_crlf,
        test_incompatible_source_fails_without_partial_success,
    ]
    failed = 0
    for test in tests:
        try:
            test()
            print(f"PASS: {test.__name__}")
        except Exception as exc:  # emit a useful CI failure and continue other cases
            failed += 1
            print(f"FAIL: {test.__name__}: {exc}", file=sys.stderr)
    print(f"\nResult: {len(tests) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
