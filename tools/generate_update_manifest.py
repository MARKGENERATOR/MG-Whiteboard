#!/usr/bin/env python3
"""Generate local update.json from an exact, verified Windows ZIP.

This tool does not contact GitHub or publish anything. Use the output only
after the matching release asset has independently been uploaded and verified.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import sys
import zipfile

MAX_ZIP = 128 * 1024 * 1024
MAX_EXE = 128 * 1024 * 1024
MAX_UNCOMPRESSED = 256 * 1024 * 1024
RELEASE = "https://github.com/MARKGENERATOR/MG-Whiteboard/releases/download/"
EXE = "MG-Whiteboard.exe"
TAG_PATTERN = re.compile(r"v([1-9][0-9]*)\.([0-9]{2})\.([0-9]{2})-r([1-9][0-9]*)", re.ASCII)
ZIP_PATTERN = re.compile(r"MG-Whiteboard-(v[0-9]+\.[0-9]{2}\.[0-9]{2}-r[0-9]+)-win-x64\.zip", re.ASCII)

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "smoke"))
from verify_pe import PE, verify_version, verify_manifest, verify_icon  # noqa: E402


def tag_and_version(name: str) -> tuple[str, tuple[int, int, int, int]]:
    match = ZIP_PATTERN.fullmatch(name)
    if not match:
        raise ValueError("Expected MG-Whiteboard-vM.MM.YY-rN-win-x64.zip")
    tag = match.group(1)
    parsed = TAG_PATTERN.fullmatch(tag)
    if not parsed:
        raise ValueError("Noncanonical version tag")
    values = tuple(map(int, parsed.groups()))
    if any(value > 65535 for value in values) or not 1 <= values[1] <= 12:
        raise ValueError("Version components out of range")
    return tag, values


def valid_entry(name: str) -> bool:
    if not name or len(name.encode("utf-8")) > 512 or name.startswith("/") or any(c in name for c in "\\:\0"):
        return False
    return all(part and part not in (".", "..") and not part.endswith((".", " ")) and not any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in part)
               for part in name.rstrip("/").split("/"))


def create_manifest(path: Path) -> dict:
    tag, version = tag_and_version(path.name)
    # Use one bounded immutable buffer for both digest and PE/ZIP checks;
    # the file cannot change between those checks.
    with path.open("rb") as source:
        raw = source.read(MAX_ZIP + 1)
    if not 0 < len(raw) <= MAX_ZIP:
        raise ValueError("Invalid ZIP size")
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        entries = archive.infolist()
        if not 0 < len(entries) <= 4096:
            raise ValueError("Invalid ZIP entry count")
        seen = set()
        total = 0
        exe_info = None
        for entry in entries:
            if not valid_entry(entry.filename) or entry.filename.rstrip("/").casefold() in seen:
                raise ValueError("Invalid or duplicate ZIP path")
            seen.add(entry.filename.rstrip("/").casefold())
            mode = (entry.external_attr >> 16) & 0o170000
            if mode not in (0, 0o100000, 0o040000):
                raise ValueError("Nonregular ZIP entry")
            total += entry.file_size
            if total > MAX_UNCOMPRESSED:
                raise ValueError("Uncompressed ZIP exceeds limit")
            if entry.flag_bits & 1:
                raise ValueError("Encrypted ZIP entry")
            if entry.filename == EXE:
                if entry.is_dir():
                    raise ValueError("Executable is a directory")
                exe_info = entry
            elif entry.filename.casefold().endswith(".exe"):
                raise ValueError("Unexpected additional EXE")
        if exe_info is None or not 0 < exe_info.file_size <= MAX_EXE:
            raise ValueError("Missing or invalid root executable")
        if archive.testzip() is not None:
            raise ValueError("ZIP checksum failure")
        with archive.open(exe_info) as source:
            exe = source.read(MAX_EXE + 1)
        if len(exe) != exe_info.file_size:
            raise ValueError("Invalid EXE length")
    pe = PE(exe)
    verify_version(pe.resource(16, 1), version)
    verify_manifest(pe.resource(24, 1), version)
    verify_icon(pe, (Path(__file__).resolve().parents[1] / "assets" / "app.ico").read_bytes())
    return {"schema": 1, "tag": tag, "size": len(raw),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "url": f"{RELEASE}{tag}/{path.name}"}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--output", type=Path, required=True,
                        help="New local JSON path (existing files are never overwritten)")
    args = parser.parse_args()
    manifest = create_manifest(args.archive)
    with args.output.open("x", encoding="utf-8", newline="\n") as output:
        json.dump(manifest, output, indent=2, ensure_ascii=False)
        output.write("\n")
    print(f"Saved LOCAL manifest: {args.output}. Nothing was published.")


if __name__ == "__main__":
    main()
