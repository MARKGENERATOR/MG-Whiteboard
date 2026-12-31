#!/usr/bin/env python3
"""Deterministic Windows icon and source PNGs from the two vector masters.

Requires Inkscape and Pillow for maintainers only; no runtime dependency.
Every icon is independently rasterized from the SVG (no resize chain), with
4x oversampling and premultiplied area filtering. Very large source PNGs
use a 2x bound so the maintainer doesn't need a huge temporary bitmap.
"""
from pathlib import Path
from io import BytesIO
import struct
import sys
import subprocess
import tempfile
from PIL import Image

ROOT = Path(__file__).resolve().parent
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
LEGACY_SIZES = (126, 128, 150, 158, 189, 221, 252, 256, 315, 378, 441, 504)


def png_from_svg(vector: Path, size: int, temp: Path) -> bytes:
    factor = 4 if size <= 1024 else 2
    high = size * factor
    scratch = temp / "oversample.png"
    subprocess.run([
        "inkscape", str(vector), "--export-area-page",
        f"--export-width={high}", f"--export-height={high}",
        f"--export-filename={scratch}",
    ], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    with Image.open(scratch) as im:
        assert im.size == (high, high)
        # Area-average RGBA after premultiplication; avoid colored transparent
        # fringes from filtering straight RGB independently of coverage.
        low = im.convert("RGBA").convert("RGBa").resize(
            (size, size), Image.Resampling.BOX
        ).convert("RGBA")
        out = BytesIO()
        low.save(out, "PNG", optimize=True, compress_level=9)
        return out.getvalue()


def write_ico(images: dict[int, bytes]) -> bytes:
    # All resource payloads are exact independent PNG renders, not Pillow's
    # internal scaling of the biggest image. Zero dimension encodes 256 px.
    entries = []
    image_data = []
    offset = 6 + 16 * len(ICO_SIZES)
    for size in ICO_SIZES:
        blob = images[size]
        dim = size if size < 256 else 0
        entries.append(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(blob), offset))
        image_data.append(blob)
        offset += len(blob)
    return struct.pack("<HHH", 0, 1, len(entries)) + b"".join(entries + image_data)


def verify():
    ico = (ROOT / "app.ico").read_bytes()
    assert struct.unpack_from("<HHH", ico) == (0, 1, len(ICO_SIZES))
    offset = 6 + 16 * len(ICO_SIZES)
    for i, size in enumerate(ICO_SIZES):
        w, h, colors, reserved, planes, bpp, length, start = struct.unpack_from("<BBBBHHII", ico, 6 + 16 * i)
        assert (w or 256, h or 256) == (size, size)
        assert (colors, reserved, planes, bpp) == (0, 0, 1, 32)
        assert start == offset and start + length <= len(ico)
        data = ico[start:start + length]
        offset += length
        with Image.open(BytesIO(data)) as image:
            assert image.mode == "RGBA" and image.size == (size, size)
            image.load()
            assert image.getpixel((0, 0))[3] == 0
            alpha = image.getchannel("A")
            assert alpha.getextrema() == (0, 255)
            assert any(alpha.histogram()[1:255]), "transparent edge coverage"
            assert any(a == 255 and b-r > 80 for r,g,b,a in (image.get_flattened_data() if hasattr(image, "get_flattened_data") else image.getdata())), "recognizable blue bolt"
        if size == 256:
            assert data == (ROOT / "app-256.png").read_bytes(), "runtime/ICO mismatch"
    assert offset == len(ico)
    for theme in ["app", "app-dark"]:
        checks = [(f"{theme}.png", 1024), (f"{theme}-hd.png", 3150)]
        checks += [(f"{theme}-{n}.png", n) for n in LEGACY_SIZES if theme == "app" or n != 256]
        for name, n in checks:
            with Image.open(ROOT / name) as image:
                assert image.size == (n, n) and image.mode == "RGBA"
                assert image.getpixel((0, 0))[3] == 0
    print(f"ICO: {len(ICO_SIZES)} exact independent RGBA sizes; runtime 256 identical; PNG assets verified ({len(ico)} bytes)")


def main():
    with tempfile.TemporaryDirectory(prefix="icon-build-") as t:
        temp = Path(t)
        light = {n: png_from_svg(ROOT / "app.svg", n, temp) for n in sorted(set(ICO_SIZES + LEGACY_SIZES))}
        (ROOT / "app.ico").write_bytes(write_ico(light))
        for size in LEGACY_SIZES:
            (ROOT / f"app-{size}.png").write_bytes(light[size])
        for size in LEGACY_SIZES:
            # Dark 256 is not required by Windows; keep no unused new PNG.
            if size != 256:
                (ROOT / f"app-dark-{size}.png").write_bytes(png_from_svg(ROOT / "app-dark.svg", size, temp))
        for suffix, size in [("", 1024), ("-hd", 3150)]:
            for theme in ["app", "app-dark"]:
                (ROOT / f"{theme}{suffix}.png").write_bytes(png_from_svg(ROOT / f"{theme}.svg", size, temp))


if __name__ == "__main__":
    if "--verify-only" not in sys.argv:
        main()
    verify()
