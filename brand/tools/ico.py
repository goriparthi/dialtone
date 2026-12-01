#!/usr/bin/env python3
"""Packs PNG-in-ICO for Windows: ico.py <out.ico> <rasterize binary> <icon.svg>. Standard library only."""
import os, struct, subprocess, sys, tempfile

out, raster, src = sys.argv[1:4]
sizes = [16, 20, 24, 32, 40, 48, 64, 256]
blobs = []
with tempfile.TemporaryDirectory() as tmp:
    for px in sizes:
        png = os.path.join(tmp, f"{px}.png")
        subprocess.run([raster, src, png, str(px)], check=True)
        blobs.append(open(png, "rb").read())
offset = 6 + 16 * len(sizes)
header = struct.pack("<HHH", 0, 1, len(sizes))
entries = b""
for px, blob in zip(sizes, blobs):
    dim = 0 if px >= 256 else px
    entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(blob), offset)
    offset += len(blob)
with open(out, "wb") as f:
    f.write(header + entries + b"".join(blobs))
