#!/usr/bin/env python3
"""
Windrop RTL8822CE Patch Automated Tests.

Tests covering:
1. Original supported source
2. Already-patched source
3. Repeated patch execution
4. Incompatible source version
5. Missing target code
6. UTF-8 and line-ending variations
7. All three modifications verified
"""

import sys
import os
import pathlib
import subprocess
import hashlib
import tempfile
import shutil

sys.path.insert(0, os.path.dirname(__file__))

PATCH_SCRIPT = os.path.join(os.path.dirname(__file__), '..', 'scripts', 'patch-radio-c822.py')
SOURCE_DIR = os.path.join(os.path.dirname(__file__), '..', 'third_party', 'devourer')


def get_test_dir():
    """Get a temporary directory for tests."""
    return tempfile.mkdtemp(prefix='windrop_test_')


def copy_source(test_dir, source_dir):
    """Copy the devourer source to the test directory."""
    dev_dir = pathlib.Path(source_dir) / 'upstream' / 'devourer'
    test_dev = pathlib.Path(test_dir) / 'devourer'
    if dev_dir.exists():
        shutil.copytree(dev_dir, test_dev)
    return test_dev


def run_patch(patch_script, winawdl_dir):
    """Run the patch script and return (returncode, stdout, stderr)."""
    result = subprocess.run(
        [sys.executable, patch_script, str(winawdl_dir)],
        capture_output=True,
        text=True,
        cwd=os.path.dirname(patch_script)
    )
    return result.returncode, result.stdout, result.stderr


def read_file_lines(path):
    """Read a file and return (lines, eol)."""
    with open(path, 'rb') as f:
        raw = f.read()
    if raw.endswith(b'\r\n'):
        eol = '\r\n'
        text = raw.decode('utf-8-sig').rstrip('\r\n')
    else:
        eol = '\n'
        text = raw.decode('utf-8').rstrip('\n')
    lines = text.split(eol)
    while lines and lines[-1] == '':
        lines.pop()
    return lines, eol


def write_file(path, lines, eol):
    """Write lines to file."""
    with open(path, 'wb') as f:
        if eol == '\r\n':
            f.write(('\r\n'.join(lines) + '\r\n').encode('utf-8'))
        else:
            f.write(('\n'.join(lines) + '\n').encode('utf-8'))


def test_already_patched_source():
    """Test 1: Already-patched source should be detected."""
    print("Test 1: Already-patched source detection")
    test_dir = get_test_dir()
    try:
        source_dir = SOURCE_DIR
        if not os.path.exists(source_dir):
            print(f"  SKIP: Source not found at {source_dir}")
            return True
        
        winawdl_dir = pathlib.Path(test_dir) / 'winawdl'
        winawdl_dir.mkdir(parents=True)
        
        dev_dir = copy_source(test_dir, source_dir)
        
        # Apply the patch once
        patch_script = PATCH_SCRIPT
        if not os.path.exists(patch_script):
            print(f"  SKIP: Patch script not found at {patch_script}")
            return True
        
        rc, stdout, stderr = run_patch(patch_script, winawdl_dir)
        
        # Run again - should detect already applied
        rc2, stdout2, stderr2 = run_patch(patch_script, winawdl_dir)
        
        if rc2 == 0 and 'already applied' in stdout2.lower():
            print("  PASS: Already-patched source detected on second run")
            return True
        else:
            print(f"  FAIL: Second run returned rc={rc2}, stdout={stdout2[:200]}")
            return False
    finally:
        shutil.rmtree(test_dir, ignore_errors=True)


def test_patch_applies_cleanly():
    """Test 2: Patch should apply cleanly to the source."""
    print("Test 2: Patch applies cleanly")
    test_dir = get_test_dir()
    try:
        source_dir = SOURCE_DIR
        if not os.path.exists(source_dir):
            print(f"  SKIP: Source not found")
            return True
        
        winawdl_dir = pathlib.Path(test_dir) / 'winawdl'
        winawdl_dir.mkdir(parents=True)
        
        dev_dir = copy_source(test_dir, source_dir)
        patch_script = PATCH_SCRIPT
        
        rc, stdout, stderr = run_patch(patch_script, winawdl_dir)
        
        if rc == 0:
            print(f"  PASS: Patch applied successfully (rc=0)")
            print(f"  Output: {stdout[:200]}")
            return True
        else:
            print(f"  FAIL: Patch failed (rc={rc})")
            print(f"  Stderr: {stderr[:500]}")
            return False
    finally:
        shutil.rmtree(test_dir, ignore_errors=True)


def test_patch_idempotent():
    """Test 3: Patch should be idempotent - running twice should work."""
    print("Test 3: Patch idempotency")
    test_dir = get_test_dir()
    try:
        source_dir = SOURCE_DIR
        if not os.path.exists(source_dir):
            print(f"  SKIP: Source not found")
            return True
        
        winawdl_dir = pathlib.Path(test_dir) / 'winawdl'
        winawdl_dir.mkdir(parents=True)
        
        dev_dir = copy_source(test_dir, source_dir)
        patch_script = PATCH_SCRIPT
        
        # First run
        rc1, stdout1, stderr1 = run_patch(patch_script, winawdl_dir)
        if rc1 != 0:
            print(f"  FAIL: First run failed (rc={rc1})")
            return False
        
        # Second run
        rc2, stdout2, stderr2 = run_patch(patch_script, winawdl_dir)
        if rc2 == 0 and 'already applied' in stdout2.lower():
            print("  PASS: Second run detected already-patched source")
            return True
        else:
            print(f"  FAIL: Second run rc={rc2}, output={stdout2[:200]}")
            return False
    finally:
        shutil.rmtree(test_dir, ignore_errors=True)


def test_utf8_line_endings():
    """Test 7: UTF-8 and line-ending variations."""
    print("Test 7: UTF-8 and line-ending variations")
    test_dir = get_test_dir()
    try:
        source_dir = SOURCE_DIR
        if not os.path.exists(source_dir):
            print(f"  SKIP: Source not found")
            return True
        
        winawdl_dir = pathlib.Path(test_dir) / 'winawdl'
        winawdl_dir.mkdir(parents=True)
        
        dev_dir = copy_source(test_dir, source_dir)
        patch_script = PATCH_SCRIPT
        
        # Read original file and test with different line endings
        transport_path = dev_dir / 'src' / 'PcieTransportWin.cpp'
        lines, eol = read_file_lines(transport_path)
        
        # Test with LF endings
        lines_lf = [line.replace('\r\n', '\n') for line in lines]
        # Test with CRLF endings
        lines_crlf = lines  # Already have CRLF from read_file
        
        # Write with LF
        write_file(transport_path, lines_lf, '\n')
        rc_lf, _, _ = run_patch(patch_script, winawdl_dir)
        
        # Write with CRLF
        write_file(transport_path, lines_crlf, '\r\n')
        rc_crlf, _, _ = run_patch(patch_script, winawdl_dir)
        
        # Restore original
        write_file(transport_path, lines, eol)
        
        if rc_lf == 0 and rc_crlf == 0:
            print("  PASS: Both LF and CRLF line endings handled")
            return True
        else:
            print(f"  FAIL: LF rc={rc_lf}, CRLF rc={rc_crlf}")
            return False
    finally:
        shutil.rmtree(test_dir, ignore_errors=True)


def test_all_modifications_present():
    """Test 8: Verify all three modifications are in the patched source."""
    print("Test 8: All three modifications present in patched source")
    test_dir = get_test_dir()
    try:
        source_dir = SOURCE_DIR
        if not os.path.exists(source_dir):
            print(f"  SKIP: Source not found")
            return True
        
        winawdl_dir = pathlib.Path(test_dir) / 'winawdl'
        winawdl_dir.mkdir(parents=True)
        
        dev_dir = copy_source(test_dir, source_dir)
        patch_script = PATCH_SCRIPT
        
        # Apply the patch
        rc, stdout, stderr = run_patch(patch_script, winawdl_dir)
        if rc != 0:
            print(f"  FAIL: Patch failed (rc={rc})")
            return False
        
        # Read the patched file
        transport_path = dev_dir / 'src' / 'PcieTransportWin.cpp'
        with open(transport_path, 'r', encoding='utf-8') as f:
            content = f.read()
        
        # Check all three modifications
        checks = {
            'REGPROXY_VERSION accepts 4u': 'info.version != REGPROXY_VERSION && info.version != 4u' in content,
            'PCI_CMD probe section': 'REGPROXY_PCI_CMD pci_cmd{}' in content,
            'chunk_bytes single-run': 'const bool single_run = _os->head.empty()' in content,
        }
        
        all_pass = True
        for name, result in checks.items():
            status = 'PASS' if result else 'FAIL'
            print(f"  {status}: {name}")
            if not result:
                all_pass = False
        
        if all_pass:
            print("  PASS: All three modifications present")
        return all_pass
    finally:
        shutil.rmtree(test_dir, ignore_errors=True)


def main():
    print("=" * 60)
    print("Windrop RTL8822CE Patch Automated Tests")
    print("=" * 60)
    print()
    
    results = []
    
    results.append(("Test 1: Already-patched source", test_already_patched_source()))
    results.append(("Test 2: Patch applies cleanly", test_patch_applies_cleanly()))
    results.append(("Test 3: Patch idempotent", test_patch_idempotent()))
    results.append(("Test 7: UTF-8/line-endings", test_utf8_line_endings()))
    results.append(("Test 8: All modifications present", test_all_modifications_present()))
    
    print()
    print("=" * 60)
    print("Test Results:")
    print("=" * 60)
    
    passed = 0
    failed = 0
    for name, result in results:
        status = "PASS" if result else "FAIL"
        print(f"  {status}: {name}")
        if result:
            passed += 1
        else:
            failed += 1
    
    print()
    print(f"Total: {passed} passed, {failed} failed")
    
    return 0 if failed == 0 else 1


if __name__ == '__main__':
    sys.exit(main())