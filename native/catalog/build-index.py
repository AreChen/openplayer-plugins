"""Assemble a versioned official index from stable releases or staged packages."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor

REPO = os.environ.get("GITHUB_REPOSITORY", "AreChen/openplayer-plugins")
SUFFIX = ".opplugin.json"
LOCALIZED_FROM = (3, 6, 0)


def matches_catalog(schema, tag):
    # Catalog v4 still uses plugin API 3. Older hosts reject extra translation
    # keys, so select the compatible release before taking the latest per plugin.
    if not re.fullmatch(r"v[23]\.\d+\.\d+", tag):
        return False
    version = tuple(map(int, tag[1:].split(".")))
    if schema == 5:
        return version[0] == 3 and version >= (3, 7, 0)
    return (version[0] == min(schema, 3) and version < (3, 7, 0)
            and (version >= LOCALIZED_FROM) == (schema == 4))


def github(path, accept="application/vnd.github+json"):
    prefix = ["rtk", "proxy"] if shutil.which("rtk") else []
    return subprocess.check_output(prefix + [
        "gh", "api", f"repos/{REPO}/{path}", "-H", f"Accept: {accept}"
    ])


def verified(asset):
    if asset["state"] != "uploaded" or not re.fullmatch(
        "sha256:[0-9a-f]{64}", asset.get("digest") or ""
    ):
        raise ValueError(f"Missing digest for {asset['name']}")
    return {key: asset[key] for key in ("name", "size", "digest")}


def package(job):
    schema, tag, name, assets, folder = job
    meta = verified(assets[name])
    if not 0 < meta["size"] <= 65536:
        raise ValueError(name)
    data = ((folder / name).read_bytes() if folder else
            github(f"releases/assets/{assets[name]['id']}", "application/octet-stream"))
    if len(data) != meta["size"] or meta["digest"] != "sha256:" + hashlib.sha256(data).hexdigest():
        raise ValueError(f"Invalid manifest bytes: {name}")
    plugin = json.loads(data)
    if "panelOpacity" in plugin:
        raise ValueError(f"Official plugins must inherit global panel opacity: {name}")
    repo = plugin["repository"]
    if (not matches_catalog(schema, tag) or plugin["apiVersion"] != min(schema, 3)
            or plugin["version"] != tag.removeprefix("v")
            or f"{repo['owner']}/{repo['name']}".lower() != REPO.lower()
            or repo["manifest"] != name):
        raise ValueError(f"Invalid source for {name}")
    module = None
    if plugin.get("runtime"):
        ext = {"native": "dll", "wasm": "wasm", "service": "exe", "theme": "optheme"}[plugin["runtime"]]
        module = verified(assets[name.removesuffix(SUFFIX) + "." + ext])
    item = dict(tag=tag, manifest=data.decode("utf-8"), digest=meta["digest"], module=module)
    if schema >= 4 and plugin.get("runtime") == "service":
        item["serviceModules"] = {
            target: verified(assets[name.removesuffix(SUFFIX) + "." + target])
            for target in plugin["platforms"] if target != "windows-x64"
        }
    if schema >= 3 and plugin["ai"]["supported"]:
        guide = verified(assets[name.removesuffix(SUFFIX) + ".SKILL.md"])
        if not 0 < guide["size"] <= 65536:
            raise ValueError(f"Invalid guide size for {name}")
        item["skill"] = guide
    return item


def remote(schema):
    releases = []
    for page in range(1, 101):
        group = json.loads(github(f"releases?per_page=100&page={page}"))
        releases.extend(r for r in group if not r["draft"] and not r["prerelease"]
                        and matches_catalog(schema, r["tag_name"]))
        if len(group) < 100:
            break
    releases.sort(key=lambda r: tuple(map(int, r["tag_name"][1:].split("."))), reverse=True)
    jobs = {}
    for release in releases:
        assets = {a["name"]: a for a in release["assets"]}
        for name in sorted(assets):
            if name.endswith(SUFFIX):
                jobs.setdefault(name, (schema, release["tag_name"], name, assets, None))
    return jobs.values()


def local(schema, folder):
    assets = {}
    for path in folder.iterdir():
        if path.is_file():
            data = path.read_bytes()
            assets[path.name] = dict(name=path.name, state="uploaded", size=len(data),
                                     digest="sha256:" + hashlib.sha256(data).hexdigest())
    for name in sorted(assets):
        if name.endswith(SUFFIX):
            plugin = json.loads((folder / name).read_bytes())
            yield schema, "v" + plugin["version"], name, assets, folder


def build(schema, folder=None, optional=False):
    jobs = local(schema, folder) if folder else remote(schema)
    with ThreadPoolExecutor(max_workers=4) as pool:
        entries = list(pool.map(package, jobs))
    ids = {json.loads(item["manifest"])["id"] for item in entries}
    if not entries and optional:
        return None
    if not entries or len(ids) != len(entries) or len(ids) > 128:
        raise ValueError("Empty, oversized or ambiguous index")
    data = json.dumps(dict(schema=schema, source=REPO, entries=entries),
                      ensure_ascii=False, separators=(",", ":")).encode()
    if len(data) > 4 * 1024 * 1024:
        raise ValueError("Catalog exceeds the client limit")
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--schema", type=int, choices=(2, 3, 4, 5))
    parser.add_argument("--local", type=Path, help="use staged packages without network access")
    parser.add_argument("--optional", action="store_true", help="skip if no matching stable release exists")
    args = parser.parse_args()
    version = args.schema or {"catalog-v3.json": 3, "catalog-v4.json": 4, "catalog-v5.json": 5}.get(args.output.name, 2)
    if args.local:
        REPO = "AreChen/openplayer-plugins"
    if data := build(version, args.local, args.optional):
        args.output.write_bytes(data)
