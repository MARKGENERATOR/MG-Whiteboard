"""Offline tests; use temporary synthetic files, never publish a manifest."""
import tempfile
import unittest
from pathlib import Path
import zipfile

from generate_update_manifest import create_manifest, tag_and_version, valid_entry


class ManifestGeneratorTests(unittest.TestCase):
    def test_canonical_tag(self):
        self.assertEqual(tag_and_version("MG-Whiteboard-v2.01.27-r19-win-x64.zip"),
                         ("v2.01.27-r19", (2, 1, 27, 19)))
        for name in ("MG-Whiteboard-v2.1.27-r19-win-x64.zip",
                     "MG-Whiteboard-v2.01.27-r019-win-x64.zip",
                     "MG-Whiteboard-v2.00.27-r19-win-x64.zip",
                     "MG-Whiteboard-v2.01.27-r65536-win-x64.zip",
                     "MG-Whiteboard-v2.01.27-r19-win-arm64.zip"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                tag_and_version(name)

    def test_path(self):
        for name in ("../evil", "C:/evil", "/evil", "foo/../bar", "foo\\bar", "foo."):
            with self.subTest(name=name):
                self.assertFalse(valid_entry(name))
        self.assertTrue(valid_entry("THIRD-PARTY/LICENSE.txt"))

    def test_reject_unsafe_archive(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "MG-Whiteboard-v2.01.27-r19-win-x64.zip"
            for extra in ("../evil", "foo/other.exe", "mg-whiteboard.EXE"):
                with zipfile.ZipFile(path, "w") as archive:
                    archive.writestr("MG-Whiteboard.exe", b"fake")
                    archive.writestr(extra, b"fake")
                with self.subTest(extra=extra), self.assertRaises(ValueError):
                    create_manifest(path)

    def test_reject_missing_exe(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "MG-Whiteboard-v2.01.27-r19-win-x64.zip"
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr("README.txt", "fixture")
            with self.assertRaisesRegex(ValueError, "Missing"):
                create_manifest(path)


if __name__ == "__main__":
    unittest.main()
