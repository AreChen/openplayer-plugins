"""Render only the official repository's own templates on Linux release runners."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

src, dest = map(Path, sys.argv[1:])
previews = {}
for file in sorted(src.glob("*.svg")):
    png = subprocess.check_output(["rsvg-convert", "--width=800", "--height=400", str(file)])
    if not png.startswith(b"\x89PNG") or len(png) > 512 * 1024:
        raise ValueError(file.name)
    digest = hashlib.sha256(png).hexdigest()
    (dest / digest).write_bytes(png)
    previews[file.stem] = [digest]
if len(previews) != 17:
    raise ValueError("Expected all official previews")
(dest / "previews.json").write_text(json.dumps(previews, sort_keys=True), encoding="utf8")
