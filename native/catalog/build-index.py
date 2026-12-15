"""Assemble a single SDK 2 index from public, stable GitHub releases."""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

REPO = os.environ.get("GITHUB_REPOSITORY", "AreChen/openplayer-plugins")
SUFFIX = ".opplugin.json"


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
    tag, name, assets = job
    meta = verified(assets[name])
    if not 0 < meta["size"] <= 65536:
        raise ValueError(name)
    data = github(f"releases/assets/{assets[name]['id']}", "application/octet-stream")
    if len(data) != meta["size"] or meta["digest"] != "sha256:" + hashlib.sha256(data).hexdigest():
        raise ValueError(f"Invalid manifest bytes: {name}")
    plugin = json.loads(data)
    repo = plugin["repository"]
    if (plugin["apiVersion"] != 2 or plugin["version"] != tag.removeprefix("v")
            or f"{repo['owner']}/{repo['name']}".lower() != REPO.lower()
            or repo["manifest"] != name):
        raise ValueError(f"Invalid source for {name}")
    module = None
    if plugin.get("runtime"):
        ext = {"native": "dll", "wasm": "wasm", "service": "exe"}[plugin["runtime"]]
        module = verified(assets[name.removesuffix(SUFFIX) + "." + ext])
    return dict(tag=tag, manifest=data.decode("utf-8"), digest=meta["digest"], module=module)


def main():
    releases = []
    for page in range(1, 101):
        group = json.loads(github(f"releases?per_page=100&page={page}"))
        releases.extend(r for r in group if not r["draft"] and not r["prerelease"]
                        and re.fullmatch(r"v2\.\d+\.\d+", r["tag_name"]))
        if len(group) < 100:
            break
    releases.sort(key=lambda r: tuple(map(int, r["tag_name"][1:].split("."))), reverse=True)
    jobs = {}
    for release in releases:
        assets = {a["name"]: a for a in release["assets"]}
        for name in sorted(assets):
            if name.endswith(SUFFIX):
                jobs.setdefault(name, (release["tag_name"], name, assets))
    with ThreadPoolExecutor(max_workers=4) as pool:
        entries = list(pool.map(package, jobs.values()))
    ids = {json.loads(item["manifest"])["id"] for item in entries}
    if not entries or len(ids) != len(entries) or len(ids) > 128:
        raise ValueError("Empty, oversized or ambiguous index")
    data = json.dumps(dict(schema=2, source=REPO, entries=entries),
                      ensure_ascii=False, separators=(",", ":")).encode()
    if len(data) > 4 * 1024 * 1024:
        raise ValueError("Catalog exceeds the client limit")
    Path(sys.argv[1]).write_bytes(data)
    print(f"Indexed {len(entries)} packages in {len(data)} bytes")


if __name__ == "__main__":
    main()
