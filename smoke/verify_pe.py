#!/usr/bin/env python3
"""Read-only verifier of the final Windows x64 executable's embedded resources.

Usage: python3 smoke/verify_pe.py path/to/MG-Whiteboard.exe [--ico assets/app.ico]
Uses only the Python standard library; does not execute or modify the PE.
"""
from __future__ import annotations

import argparse
from collections import Counter
from pathlib import Path
import struct
import xml.etree.ElementTree as ET


def checked(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def unpack(fmt: str, data: bytes, offset: int = 0) -> tuple:
    return struct.unpack_from("<" + fmt, data, offset)


def u16(data: bytes, offset: int = 0) -> int:
    return unpack("H", data, offset)[0]


def u32(data: bytes, offset: int = 0) -> int:
    return unpack("I", data, offset)[0]


class PE:
    def __init__(self, data: bytes):
        self.data = data
        checked(data[:2] == b"MZ", "Missing DOS header")
        pe = u32(data, 0x3C)
        checked(data[pe:pe + 4] == b"PE\0\0", "Missing PE signature")
        machine, count = unpack("HH", data, pe + 4)
        checked(machine == 0x8664, f"Expected x86-64 machine; found {machine:#x}")
        opt_size = u16(data, pe + 20)
        opt = pe + 24
        checked(u16(data, opt) == 0x20B, "Expected PE32+")
        checked(u32(data, opt + 108) >= 5, "Missing PE directories")
        self.resource_rva, resource_size = unpack("II", data, opt + 112 + 2 * 8)
        certificate_offset, certificate_size = unpack("II", data, opt + 112 + 4 * 8)
        checked(certificate_offset == 0 and certificate_size == 0,
                "Unexpected certificate table in unsigned release")
        checked(resource_size > 0, "Executable has no resource directory")
        self.sections = []
        for index in range(count):
            at = opt + opt_size + index * 40
            virtual_size, address, raw_size, raw_offset = unpack("IIII", data, at + 8)
            self.sections.append((address, max(virtual_size, raw_size), raw_size, raw_offset))
        self.resource_base = self.rva_offset(self.resource_rva, resource_size)

    def rva_offset(self, rva: int, size: int = 1) -> int:
        for base, span, raw_size, offset in self.sections:
            if base <= rva and rva + size <= base + span:
                delta = rva - base
                checked(delta + size <= raw_size, f"RVA {rva:#x} points outside on-disk data")
                checked(offset + delta + size <= len(self.data), "Truncated PE section")
                return offset + delta
        raise ValueError(f"RVA {rva:#x} not mapped")

    def entries(self, relative: int):
        start = self.resource_base + relative
        named, numeric = unpack("HH", self.data, start + 12)
        for i in range(named + numeric):
            name, target = unpack("II", self.data, start + 16 + i * 8)
            if name & 0x80000000:
                continue
            yield name, target

    def subtree(self, directory: int, resource_id: int) -> int:
        for name, target in self.entries(directory):
            if name == resource_id:
                checked(bool(target & 0x80000000), "Unexpected PE resource leaf")
                return target & 0x7FFFFFFF
        raise ValueError(f"PE resource ID {resource_id} missing")

    def resource(self, kind: int, resource_id: int, lang: int = 0x0409) -> bytes:
        typ = self.subtree(0, kind)
        subtype = self.subtree(typ, resource_id)
        for name, target in self.entries(subtype):
            if name != lang:
                continue
            checked(not (target & 0x80000000), "Expected PE resource data entry")
            rva, size = unpack("II", self.data, self.resource_base + target)
            offset = self.rva_offset(rva, size)
            return self.data[offset:offset + size]
        raise ValueError(f"PE resource {kind}/{resource_id} language {lang:#x} missing")


def align4(offset: int) -> int:
    return (offset + 3) & ~3


def version_block(data: bytes, start: int = 0):
    """Read nested MS VS_VERSION_INFO blocks, including UTF-16 values."""
    length, value_length, typ = unpack("HHH", data, start)
    checked(length >= 6 and start + length <= len(data), "Malformed VERSIONINFO block")
    end = start + length
    cur = start + 6
    while cur + 2 <= end and data[cur:cur + 2] != b"\x00\x00":
        cur += 2
    checked(cur + 2 <= end, "Missing VERSIONINFO key terminator")
    key = data[start + 6:cur].decode("utf-16le")
    val_start = align4(cur + 2)
    val_size = value_length * 2 if typ == 1 else value_length
    checked(val_start + val_size <= end, f"Truncated VERSIONINFO value: {key}")
    value = data[val_start:val_start + val_size]
    child_start = align4(val_start + val_size)
    children = {}
    while child_start + 6 <= end:
        child_length = u16(data, child_start)
        if child_length == 0:
            break
        checked(child_start + child_length <= end, f"Malformed VERSIONINFO child: {key}")
        child_key, child_value, descendants = version_block(data, child_start)
        checked(child_key not in children, f"Duplicate VERSIONINFO key: {child_key}")
        children[child_key] = (child_value, descendants)
        child_start = align4(child_start + child_length)
    return key, value, children


def verify_version(raw: bytes, expected: tuple[int, int, int, int]) -> None:
    name, fixed, children = version_block(raw)
    checked(name == "VS_VERSION_INFO", f"Unexpected version key {name}")
    checked(len(fixed) == 52, "Incorrect VS_FIXEDFILEINFO size")
    values = unpack("13I", fixed)
    checked(values[0] == 0xFEEF04BD, "Invalid VS_FIXEDFILEINFO signature")
    maj, minor, patch, build = expected
    pair = ((maj << 16) | minor, (patch << 16) | build)
    checked(values[2:4] == pair, "Numeric FileVersion mismatch")
    checked(values[4:6] == pair, "Numeric ProductVersion mismatch")
    checked(values[7] == 0, "Unexpected executable version flags")
    checked(values[8:10] == (0x40004, 1), "Expected Windows NT application")
    strings = children["StringFileInfo"][1]["040904B0"][1]
    text_version = ".".join(map(str, expected))
    expected_strings = dict(CompanyName="MARK GENERATOR", ProductName="MG Whiteboard",
                            FileDescription="MG Whiteboard", FileVersion=text_version,
                            ProductVersion=text_version)
    for key, value in expected_strings.items():
        actual = strings[key][0].decode("utf-16le").rstrip("\0")
        checked(actual == value, f"{key}: {actual!r}, expected {value!r}")
        print(f"{key}: {actual}")
    translation = children["VarFileInfo"][1]["Translation"][0]
    checked(unpack("HH", translation) == (0x0409, 1200), "Version translation mismatch")
    print("VERSIONINFO: numeric version and UTF-16 strings verified")


def verify_manifest(raw: bytes, expected: tuple[int, int, int, int]) -> None:
    root = ET.fromstring(raw.rstrip(b"\0"))
    ns = {
        "v1": "urn:schemas-microsoft-com:asm.v1",
        "v3": "urn:schemas-microsoft-com:asm.v3",
        "compat": "urn:schemas-microsoft-com:compatibility.v1",
        "dpi": "http://schemas.microsoft.com/SMI/2016/WindowsSettings",
        "dpi5": "http://schemas.microsoft.com/SMI/2005/WindowsSettings",
    }
    ident = root.find("v1:assemblyIdentity", ns)
    checked(ident is not None and ident.get("version") == ".".join(map(str, expected)),
            "Manifest assembly version mismatch")
    level = root.find(".//v3:requestedExecutionLevel", ns)
    checked(level is not None and level.get("level") == "asInvoker"
            and level.get("uiAccess") == "false", "Incorrect execution privilege manifest")
    dpi = root.find(".//dpi:dpiAwareness", ns)
    checked(dpi is not None and dpi.text and dpi.text.strip() ==
            "PerMonitorV2,PerMonitor", "Manifest lacks per-monitor-v2 DPI awareness")
    fallback = root.find(".//dpi5:dpiAware", ns)
    checked(fallback is not None and fallback.text and fallback.text.strip() == "true/pm",
            "Manifest lacks the per-monitor DPI fallback")
    windows_ids = {node.get("Id", "").lower() for node in root.findall(".//compat:supportedOS", ns)}
    checked("{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" in windows_ids,
            "Windows 10/11 compatibility identifier missing")
    print("Manifest: asInvoker, uiAccess=false, PerMonitorV2 and Windows 10/11 verified")


def verify_icon(pe: PE, ico: bytes) -> None:
    reserved, kind, count = unpack("HHH", ico)
    checked((reserved, kind) == (0, 1) and count >= 1, "Invalid source ICO")
    source_images = []
    for i in range(count):
        length, start = unpack("II", ico, 6 + i * 16 + 8)
        checked(start + length <= len(ico), "Malformed source ICO image")
        source_images.append(ico[start:start + length])
    group = pe.resource(14, 1)
    reserved, kind, embedded_count = unpack("HHH", group)
    checked((reserved, kind, embedded_count) == (0, 1, count), "RT_GROUP_ICON count mismatch")
    images = []
    for i in range(embedded_count):
        length, resource_id = unpack("IH", group, 6 + i * 14 + 8)
        image = pe.resource(3, resource_id)
        checked(len(image) == length, f"Embedded icon {resource_id} size mismatch")
        images.append(image)
    checked(Counter(images) == Counter(source_images), "Embedded icon images differ from app.ico")
    print(f"Icon: all {count} source image payloads embedded unchanged")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--ico", type=Path,
                        default=Path(__file__).resolve().parent.parent / "assets" / "app.ico")
    parser.add_argument("--version", default="2.1.27.21")
    args = parser.parse_args()
    version = tuple(map(int, args.version.split(".")))
    checked(len(version) == 4 and all(0 <= v <= 65535 for v in version), "Invalid version argument")
    pe = PE(args.executable.read_bytes())
    verify_version(pe.resource(16, 1), version)
    verify_manifest(pe.resource(24, 1), version)
    verify_icon(pe, args.ico.read_bytes())
    print("PASS: unsigned Windows x64 PE resources verified")


if __name__ == "__main__":
    main()
