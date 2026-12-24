"""Verify the translated plugin tables against the local catalog-v4 build."""
import argparse
import json
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]
PAGES = {"en": ROOT / "README.md", "zhCn": ROOT / "README.zh-CN.md"}
for key, tag in (("zhHant", "zh-Hant"), ("ja", "ja-JP"), ("ko", "ko-KR"), ("es", "es-ES"),
                 ("ptBr", "pt-BR"), ("fr", "fr-FR"), ("de", "de-DE")):
    PAGES[key] = ROOT / "docs/readme" / f"{tag}.md"


def verify_page(locale, page, plugins):
    text = page.read_text(encoding="utf-8")
    linked = set()
    for target in re.findall(r'(?:\]\(|(?:href|src|srcset)=")([^")]+)', text):
        if target.startswith("https://"):
            continue
        if target.startswith("#"):
            if f'<a name="{target[1:]}">' not in text:
                raise SystemExit(f"{page}: missing anchor {target}")
            continue
        path = (page.parent / target).resolve()
        if not path.is_relative_to(ROOT) or not path.exists():
            raise SystemExit(f"{page}: broken local link {target}")
        if path in PAGES.values():
            linked.add(path)
    if linked != set(PAGES.values()) - {page}:
        raise SystemExit(f"{page}: incomplete language switcher")

    rows = re.findall(r"^\| \[([^\]]+)\]\(([^)]+/SKILL.md)\) \| .*? \| (.*?) \| `([^`]+)` \|$", text, re.M)
    if len(rows) != len(plugins) or {Path(row[1]).parent.name for row in rows} != plugins.keys():
        raise SystemExit(f"{page}: expected one row per catalog plugin")
    for name, guide, requirements, tool in rows:
        manifest = plugins[Path(guide).parent.name]
        if name != manifest["name"][locale]:
            raise SystemExit(f"{page}: wrong plugin name for {guide}")
        if not manifest["ai"]["supported"] or tool not in {item["id"] for item in manifest["tools"]}:
            raise SystemExit(f"{page}: {name} has no AI tool {tool}")
        if requirements.startswith("Windows x64") != (manifest["platforms"] == ["windows-x64"]):
            raise SystemExit(f"{page}: check the platform label for {name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalog", type=Path)
    entries = json.loads(parser.parse_args().catalog.read_bytes())["entries"]
    manifests = [json.loads(entry["manifest"]) for entry in entries]
    plugins = {Path(m["ai"]["skill"]).parent.name: m for m in manifests}
    for locale, page in PAGES.items():
        verify_page(locale, page, plugins)
    print(f"{len(PAGES)} README editions, {len(plugins)} catalog plugins")
