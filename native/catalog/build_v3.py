"""Stage SDK 3 packages independently from the SDK 2 compatibility build."""
import argparse
import themes
import hashlib
from io import BytesIO
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

CATALOG = Path(__file__).resolve().parent
NATIVE = CATALOG.parent
VERSION = "3.0.0"
LOCALIZED_VERSION = "3.6.0"
DESKTOP_PLATFORMS = ("windows-x64", "macos-x64", "macos-arm64", "linux-x64", "linux-arm64")
LOCALES = {"en", "zhCn", "zhHant", "ja", "ko", "es", "ptBr", "fr", "de"}
FORM_GUESTS = ("media-library", "iptv", "multi-stream-wall", "segment-export")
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
    base = NATIVE / "media-library" if name in FORM_GUESTS else NATIVE
    return base / f"target/wasm32-unknown-unknown/release/{name.replace('-', '_')}.wasm"


def localized_texts(value):
    if isinstance(value, list):
        for item in value:
            yield from localized_texts(item)
    elif isinstance(value, dict):
        if value.keys() == {"en", "zhCn"}:
            yield value
        else:
            for child in value.values():
                yield from localized_texts(child)


def localize(name, manifest):
    # Older SDKs reject additional LocalizedText keys. Only enrich the new
    # catalog, matching both source strings so stale translations fail the build.
    rows = json.loads((CATALOG / "locales" / f"{name}.json").read_bytes())
    translations = {}
    for row in rows:
        if row.keys() != LOCALES or not all(
            isinstance(text, str) and text.strip() and text.isprintable() and len(text.encode()) <= 256
            for text in row.values()
        ):
            raise ValueError(f"Invalid localized text for {name}: {row.get('en')}")
        key = row["en"], row["zhCn"]
        if key in translations:
            raise ValueError(f"Duplicate localized text for {name}: {key}")
        translations[key] = row
    for setting in manifest.get("videoSettings", []):
        if options := setting.get("zhOptions"):
            setting["localizedOptions"] = [
                {"en": en, "zhCn": zh} for en, zh in zip(setting["widget"]["options"], options, strict=True)
            ]
    for text in localized_texts(manifest):
        key = text["en"], text["zhCn"]
        if key not in translations:
            raise ValueError(f"Missing localized text for {name}: {key}")
        text.update(translations[key])
    manifest.update(version=LOCALIZED_VERSION, minimumHostVersion=LOCALIZED_VERSION)
    # Native providers use D3D11. Service variants are added only for verified binaries below.
    manifest["platforms"] = (["windows-x64"] if manifest.get("runtime") in ("native", "service")
                             else list(DESKTOP_PLATFORMS))
    for action in manifest["actions"]:
        command = action["command"]
        if command["type"] == "openView":
            command["view"].update(localized=True, minimumHostVersion=LOCALIZED_VERSION)


def package(name, modules=None, localized=False):
    filename = f"{name}.opplugin.json"
    skill = f"skills/{name}/SKILL.md"
    if name in ("media-library", "lsfg4"):
        root = NATIVE / name if name == "media-library" else NATIVE / "gpu/lsfg4"
        manifest = json.loads((root / "manifest.json").read_bytes())
        guide_path = root / skill
        if (manifest["apiVersion"] != 3 or manifest["repository"]["manifest"] != filename
                or manifest["ai"]["skill"] != skill or manifest["runtime"] != ("wasm" if name == "media-library" else "native")):
            raise ValueError(f"Invalid {name} package")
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
        if name == "segment-export":
            label = {"en": "Video Export", "zhCn": "视频导出"}
            manifest.update(name=label,
                            iconPath="M 12 4 H 4 Q 2 4 2 6 V 18 Q 2 20 4 20 H 18 Q 20 20 20 18 V 12 "
                                     "M 16 3 H 22 V 9 M 22 3 L 13 12 M 7 9 L 11 12 L 7 15 Z",
                            description={"en": "Export a whole video or range as MP4, MKV, GIF or animated WebP.",
                                         "zhCn": "选取整片或片段，导出为 MP4、MKV、GIF 或动态 WebP。"})
            manifest["permissions"] = [*base["permissions"], "browserSelection", "capture"]
            manifest["panelContributions"] = [
                {"slot": slot, "icon": "frames", "actions": ["open"]}
                for slot in ("browserMedia", "browserFolder")
            ]
            manifest["actions"][0]["label"] = label
            manifest["actions"][0]["command"]["view"]["placement"] = "videoExport"
        if name in FORM_GUESTS:
            manifest.update(minimumHostVersion="3.5.0", version="3.5.0")
            for action in manifest["actions"]:
                if view := action["command"].get("view"):
                    view["minimumHostVersion"] = "3.5.0"
        if name == "capture-tools":
            manifest.update(minimumHostVersion="3.4.0", version="3.4.0")
        if name == "xefg":
            manifest.update(frameGenerationFactors=[2, 4, 6], minimumHostVersion="3.3.0", version="3.3.0")
        if name == "ai-subtitles":
            manifest["version"] = "3.1.1"
        if name == "subtitle-typography":
            # The 3.0 host applies only explicitly edited ASS attributes.
            manifest["settings"] = [s for s in base["settings"] if s["id"] != "assOverride"]
    if localized:
        localize(name, manifest)
    guide = guide_path.read_text(encoding="utf-8").encode()
    variants = {}
    if localized and modules and manifest.get("runtime") == "service":
        for target in DESKTOP_PLATFORMS[1:]:
            path = modules / f"{name}.{target}"
            if not path.exists():
                continue
            binary = path.read_bytes()
            arm = target.endswith("-arm64")
            if target.startswith("linux"):
                valid = (binary.startswith(b"\x7fELF\x02\x01\x01") and binary[16:18] in (b"\x02\0", b"\x03\0")
                         and binary[18:20] == (183 if arm else 62).to_bytes(2, "little"))
            else:
                valid = (binary.startswith(b"\xcf\xfa\xed\xfe") and binary[12:16] == b"\x02\0\0\0"
                         and binary[4:8] == (0x100000c if arm else 0x1000007).to_bytes(4, "little"))
            if not valid or not 64 <= len(binary) <= 16 * 1024 * 1024:
                raise ValueError(f"Invalid service executable for {target}")
            variants[target] = binary
            manifest["platforms"].append(target)
    # Compact the nine-language media library to fit the existing 64 KiB limit.
    formatting = {"separators": (",", ":")} if localized else {"indent": 2}
    data = (json.dumps(manifest, ensure_ascii=False, **formatting) + "\n").encode()
    if not guide.strip() or max(len(guide), len(data)) > 65536:
        raise ValueError(f"Invalid package document size for {name}")
    # The local loader resolves ai.skill relative to the manifest. GitHub release
    # assets are flat, so the remote catalog references the same bytes by stem.
    files = {filename: data, skill: guide, f"{name}.SKILL.md": guide}
    contents = {"plugin.opplugin.json": data, skill: guide}
    for target, binary in variants.items():
        files[f"{name}.{target}"] = binary
        files[f"{name}-{target}.opplugin"] = archive_bytes({**contents, f"plugin.{target}": binary})
    if runtime := manifest.get("runtime"):
        asset = f"{name}.{EXTENSIONS[runtime]}"
        path = modules / asset if modules else local_module(name, runtime)
        code = path.read_bytes()
        magic = b"\0asm\x01\0\0\0" if runtime == "wasm" else b"MZ"
        if not code.startswith(magic):
            raise ValueError(f"Invalid module format for {asset}")
        files[asset] = code
        contents[f"plugin.{EXTENSIONS[runtime]}"] = code
    files[f"{name}.opplugin"] = archive_bytes(contents)
    return files


def archive_bytes(contents):
    archive = BytesIO()
    with ZipFile(archive, "w") as package_file:
        for member, value in contents.items():
            package_file.writestr(ZipInfo(member), value, compress_type=ZIP_DEFLATED)
    return archive.getvalue()


def stage(output, modules=None, media_library=False, lsfg4=False, only=None, localized=False, appearance=False):
    if appearance and not localized:
        raise ValueError("Appearance packages require --localized")
    files = {}
    for name in ([only] if only else BASE):
        files.update(package(name, modules, localized))
    if media_library:
        files.update(package("media-library", modules, localized))
    if lsfg4:
        files.update(package("lsfg4", modules, localized))
    if appearance:
        # Keep old catalogs stable. The executable ABI is unchanged.
        for filename in list(files):
            if not filename.endswith(".opplugin.json"):
                continue
            manifest = json.loads(files[filename])
            manifest["version"] = themes.VERSION
            key = manifest["id"].removeprefix("dev.openplayer.")
            manifest["iconPath"] = themes.PLUGIN_PATHS[key]
            data = json.dumps(manifest, ensure_ascii=False, separators=(",", ":")).encode()
            if len(data) > 65536:
                raise ValueError(filename)
            files[filename] = data
            stem = filename.removesuffix(".opplugin.json")
            for name in list(files):
                if name == stem + ".opplugin" or (name.startswith(stem + "-") and name.endswith(".opplugin")):
                    with ZipFile(BytesIO(files[name])) as zipped:
                        contents = {f: zipped.read(f) for f in zipped.namelist()}
                    contents["plugin.opplugin.json"] = data
                    files[name] = archive_bytes(contents)
        if not only:
            files.update(themes.build(archive_bytes, DESKTOP_PLATFORMS))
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
    parser.add_argument("--modules", type=Path, help="directory of same-stem API 3 release modules")
    parser.add_argument("--media-library", action="store_true", help="include the standalone API 3 guest")
    parser.add_argument("--lsfg4", action="store_true", help="include the standalone LSFG4 provider")
    parser.add_argument("--localized", action="store_true",
                        help="stage nine-language API 3 packages for catalog-v4 and OpenPlayer 3.6+")
    parser.add_argument("--appearance", action="store_true", help="stage 3.7 themes, icons and catalog-v5")
    parser.add_argument("--only", choices=[*BASE, "lsfg4", "media-library"],
                        help="stage one local SDK 3 package")
    args = parser.parse_args()
    stage(args.output, args.modules, args.media_library, args.lsfg4, args.only, args.localized, args.appearance)
