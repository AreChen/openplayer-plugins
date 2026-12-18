"""Stage SDK 3 packages independently from the SDK 2 compatibility build."""
import argparse
import hashlib
from io import BytesIO
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

CATALOG = Path(__file__).resolve().parent
NATIVE = CATALOG.parent
VERSION = "3.0.0"
BASE = {
    "iptv": NATIVE / "iptv/manifest.json",
    "segment-export": NATIVE / "segment-export/manifest.json",
    "multi-stream-wall": NATIVE / "views/multi-stream-wall/manifest.json",
    "ai-subtitles": NATIVE / "ai-subtitles/manifest.json",
    **{name: CATALOG / f"src/{name}.opplugin.json" for name in (
        "capture-tools", "network-stream", "subtitle-typography", "dlssnr", "xefg"
    )},
}
EXTENSIONS = {"native": "dll", "wasm": "wasm", "service": "exe"}


def local_module(name, runtime):
    if runtime == "native":
        return NATIVE / f"gpu/target/release/openplayer_{name}.dll"
    if runtime == "service":
        return NATIVE / f"{name}/target/release/{name}.exe"
    base = NATIVE / {"multi-stream-wall": "views", "media-library": "media-library"}.get(name, "")
    return base / f"target/wasm32-unknown-unknown/release/{name.replace('-', '_')}.wasm"


def package(name, modules=None):
    filename = f"{name}.opplugin.json"
    skill = f"skills/{name}/SKILL.md"
    if name == "media-library":
        root = NATIVE / name
        manifest = json.loads((root / "manifest.json").read_bytes())
        guide_path = root / skill
        if (manifest["apiVersion"] != 3 or manifest["repository"]["manifest"] != filename
                or manifest["ai"]["skill"] != skill or manifest["runtime"] != "wasm"):
            raise ValueError("Invalid media library package")
    else:
        base = json.loads(BASE[name].read_bytes())
        if base["apiVersion"] != 2 or base["repository"]["manifest"] != filename:
            raise ValueError(f"Unexpected compatibility package for {name}")
        source = CATALOG / "v3" / name
        extension = json.loads((source / "tools.json").read_bytes())
        guide_path = source / "SKILL.md"
        manifest = dict(base, apiVersion=3, version=VERSION, minimumHostVersion="3.0.0",
                        ai={"supported": True, "skill": skill},
                        tools=extension["tools"], provides=extension["provides"])
        if name == "ai-subtitles":
            manifest["version"] = "3.1.1"
        if name == "subtitle-typography":
            # The 3.0 host applies only explicitly edited ASS attributes.
            manifest["settings"] = [s for s in base["settings"] if s["id"] != "assOverride"]
    guide = guide_path.read_text(encoding="utf-8").encode()
    data = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
    if not guide.strip() or max(len(guide), len(data)) > 65536:
        raise ValueError(f"Invalid package document size for {name}")
    # The local loader resolves ai.skill relative to the manifest. GitHub release
    # assets are flat, so the remote catalog references the same bytes by stem.
    files = {filename: data, skill: guide, f"{name}.SKILL.md": guide}
    contents = {"plugin.opplugin.json": data, skill: guide}
    if runtime := manifest.get("runtime"):
        asset = f"{name}.{EXTENSIONS[runtime]}"
        path = modules / asset if modules else local_module(name, runtime)
        code = path.read_bytes()
        magic = b"\0asm\x01\0\0\0" if runtime == "wasm" else b"MZ"
        if not code.startswith(magic):
            raise ValueError(f"Invalid module format for {asset}")
        files[asset] = code
        contents[f"plugin.{EXTENSIONS[runtime]}"] = code
    archive = BytesIO()
    with ZipFile(archive, "w") as package_file:
        for member, value in contents.items():
            package_file.writestr(ZipInfo(member), value, compress_type=ZIP_DEFLATED)
    files[f"{name}.opplugin"] = archive.getvalue()
    return files


def stage(output, modules=None, media_library=False):
    files = {}
    for name in BASE:
        files.update(package(name, modules))
    if media_library:
        files.update(package("media-library", modules))
    if output.exists() and any(output.iterdir()):
        raise ValueError(f"Use a fresh SDK 3 destination: {output}")
    for filename, data in files.items():
        path = output / filename
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    sums = "".join(f"{hashlib.sha256(files[f]).hexdigest()}  {f}\n" for f in sorted(files))
    (output / "SHA256SUMS").write_text(sums, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--modules", type=Path, help="directory of same-stem API 2 release modules")
    parser.add_argument("--media-library", action="store_true", help="include the standalone API 3 guest")
    args = parser.parse_args()
    stage(args.output, args.modules, args.media_library)
