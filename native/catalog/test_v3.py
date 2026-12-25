"""Run offline against the same release assets used by the catalog."""
import hashlib
from io import BytesIO
import json
from pathlib import Path
from runpy import run_path
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import build_v3

index = run_path(str(Path(__file__).with_name("build-index.py")))


class Packages(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name)
        self.modules, self.output = root / "modules", root / "packages"
        self.modules.mkdir()
        self.legacy = {}
        for name, path in build_v3.BASE.items():
            data = path.read_bytes()
            self.legacy[name] = json.loads(data)
            (self.modules / f"{name}.opplugin.json").write_bytes(data)
            runtime = self.legacy[name].get("runtime")
            if runtime:
                ext = build_v3.EXTENSIONS[runtime]
                code = b"MZ" if runtime != "wasm" else b"\0asm\x01\0\0\0"
                (self.modules / f"{name}.{ext}").write_bytes(code)
        build_v3.stage(self.output, self.modules)

    def test_dual_indexes_and_package_contracts(self):
        v2 = json.loads(index["build"](2, self.modules))
        v3 = json.loads(index["build"](3, self.output))
        self.assertEqual(len(v2["entries"]), 9)
        self.assertEqual(len(v3["entries"]), 9)
        self.assertTrue(all("skill" not in e for e in v2["entries"]))
        for entry in v3["entries"]:
            manifest = json.loads(entry["manifest"])
            stem = manifest["repository"]["manifest"].removesuffix(".opplugin.json")
            with self.subTest(plugin=stem):
                legacy = self.legacy[stem]
                self.assertEqual(legacy["apiVersion"], 2)
                self.assertNotIn("platforms", legacy)
                if stem == "subtitle-typography":
                    self.assertEqual(manifest["settings"], [
                        s for s in legacy["settings"] if s["id"] != "assOverride"
                    ])
                if stem in build_v3.FORM_GUESTS:
                    self.assertEqual(manifest["minimumHostVersion"], "3.5.0")
                    self.assertEqual(manifest["version"], "3.5.0")
                    self.assertEqual(manifest["actions"][0]["command"]["view"]["minimumHostVersion"], "3.5.0")
                if stem == "segment-export":
                    self.assertEqual(manifest["actions"][0]["command"]["view"]["placement"], "videoExport")
                    self.assertTrue(manifest["iconPath"].startswith("M "))
                    self.assertEqual(legacy["actions"][0]["command"]["view"]["placement"], "panel")
                    self.assertEqual({entry["slot"] for entry in manifest["panelContributions"]},
                                     {"browserFolder", "browserMedia"})
                    export_tools = {tool["id"]: tool for tool in manifest["tools"]}
                    self.assertEqual(set(export_tools), {"export", "queue"})
                    self.assertEqual(export_tools["export"]["inputSchema"]["properties"]["enhanced"], {"type": "boolean"})
                    self.assertIn("jobId", export_tools["export"]["outputSchema"]["required"])
                    self.assertEqual(export_tools["queue"]["inputSchema"]["required"], ["jobId"])
                    for tool in export_tools.values():
                        self.assertNotIn("path", tool["inputSchema"]["properties"])
                        self.assertNotIn("url", tool["inputSchema"]["properties"])
                else:
                    if stem in build_v3.FORM_GUESTS:
                        for action in legacy["actions"]:
                            if view := action["command"].get("view"):
                                view["minimumHostVersion"] = "3.5.0"
                    self.assertEqual(manifest["actions"], legacy["actions"])
                expected_permissions = legacy["permissions"] + (["browserSelection", "capture"] if stem == "segment-export" else [])
                self.assertEqual(manifest["permissions"], expected_permissions)
                for key in ["id", "repository"]:
                    self.assertEqual(manifest[key], legacy[key])
                guide = (self.output / manifest["ai"]["skill"]).read_bytes()
                self.assertEqual(guide, (self.output / entry["skill"]["name"]).read_bytes())
                self.assertEqual(entry["skill"]["digest"], "sha256:" + hashlib.sha256(guide).hexdigest())
                actions = {a["id"] for a in manifest["actions"]}
                providers = {p["tool"] for p in manifest["provides"]}
                self.assertTrue(manifest["tools"])
                for tool in manifest["tools"]:
                    self.assertIn(tool["action"], actions)
                    self.assertIn(tool["id"], providers)
                    self.assertIn(f"\x60{tool['id']}\x60", guide.decode())
                    self.assertTrue(tool["examples"])
                    self.assertTrue(set(tool["permissions"]) <= set(manifest["permissions"]))
                    for part in ("input", "output"):
                        schema = tool[part + "Schema"]
                        self.assertFalse(schema["additionalProperties"])
                        for example in tool["examples"]:
                            keys = set(example[part])
                            self.assertTrue(set(schema["required"]) <= keys <= set(schema["properties"]))
                with ZipFile(BytesIO((self.output / f"{stem}.opplugin").read_bytes())) as bundle:
                    self.assertEqual(bundle.read(manifest["ai"]["skill"]), guide)
                    self.assertEqual(bundle.read("plugin.opplugin.json").decode(), entry["manifest"])
                    self.assertEqual(len(bundle.namelist()), 2 + bool(entry["module"]))
        for line in (self.output / "SHA256SUMS").read_text().splitlines():
            checksum, member = line.split("  ")
            self.assertEqual(hashlib.sha256((self.output / member).read_bytes()).hexdigest(), checksum)

    def test_capture_overrides_do_not_require_new_permissions(self):
        manifest = json.loads((self.output / "capture-tools.opplugin.json").read_bytes())
        self.assertEqual(manifest["minimumHostVersion"], "3.4.0")
        self.assertEqual(manifest["permissions"], ["capture"])
        tools = {tool["id"]: tool for tool in manifest["tools"]}
        for tool in ("screenshot", "start"):
            schema = tools[tool]["inputSchema"]
            self.assertFalse(schema["required"])
            self.assertEqual(schema["properties"]["source"]["enum"],
                             ["automatic", "original", "enhanced"])
            self.assertEqual(schema["properties"]["subtitles"]["type"], "boolean")
        self.assertNotIn("maxFps", tools["screenshot"]["inputSchema"]["properties"])
        self.assertEqual(tools["start"]["inputSchema"]["properties"]["maxFps"]["type"], "integer")
        self.assertEqual(tools["stop"]["examples"][0]["output"], {"ok": True})

    def test_service_variants_are_architecture_specific(self):
        elf = bytearray(64)
        elf[:7] = b"\x7fELF\x02\x01\x01"
        elf[16:20] = b"\x03\x00\x3e\x00"
        (self.modules / "ai-subtitles.linux-x64").write_bytes(elf)
        files = build_v3.package("ai-subtitles", self.modules, localized=True)
        with ZipFile(BytesIO(files["ai-subtitles-linux-x64.opplugin"])) as package:
            self.assertEqual(package.read("plugin.linux-x64"), elf)
            self.assertNotIn("plugin.exe", package.namelist())
        (self.modules / "ai-subtitles.linux-arm64").write_bytes(elf)
        with self.assertRaisesRegex(ValueError, "linux-arm64"):
            build_v3.package("ai-subtitles", self.modules, localized=True)

    def test_localized_catalog_covers_all_official_text_and_keeps_legacy_packages(self):
        (self.modules / "lsfg4.dll").write_bytes(b"MZ")
        (self.modules / "media-library.wasm").write_bytes(b"\0asm\x01\0\0\0")
        destination = self.output.parent / "localized"
        build_v3.stage(destination, self.modules, media_library=True, lsfg4=True, localized=True)
        catalog = json.loads(index["build"](4, destination))
        self.assertEqual(catalog["schema"], 4)
        self.assertEqual(len(catalog["entries"]), 11)
        for entry in catalog["entries"]:
            plugin = json.loads(entry["manifest"])
            filename = plugin["repository"]["manifest"]
            name = filename.removesuffix(".opplugin.json")
            with self.subTest(plugin=name):
                self.assertEqual(plugin["apiVersion"], 3)
                self.assertEqual(plugin["minimumHostVersion"], "3.6.0")
                self.assertEqual(entry["tag"], "v3.6.0")
                self.assertIn("skill", entry)
                with ZipFile(destination / f"{name}.opplugin") as bundle:
                    self.assertEqual(bundle.read("plugin.opplugin.json").decode(), entry["manifest"])
                legacy = json.loads(build_v3.package(name, self.modules)[filename])
                self.assertNotIn("platforms", legacy)
                legacy["platforms"] = ["windows-x64"]
                if name not in {"lsfg4", "xefg", "dlssnr", "ai-subtitles"}:
                    legacy["platforms"].extend(["macos-x64", "macos-arm64", "linux-x64", "linux-arm64"])
                self.assertEqual(plugin["platforms"], legacy["platforms"])
                if name == "dlssnr":
                    style = next(s for s in legacy["videoSettings"] if s["id"] == "style")
                    self.assertNotIn("localizedOptions", style)
                    style["localizedOptions"] = [
                        {"en": "Standard", "zhCn": "标准"},
                        {"en": "Natural", "zhCn": "自然"},
                        {"en": "Cinema", "zhCn": "电影"},
                    ]
                    options = next(s for s in plugin["videoSettings"] if s["id"] == "style")["localizedOptions"]
                    self.assertEqual([o["fr"] for o in options], ["Standard", "Naturel", "Cinéma"])
                rows = json.loads((build_v3.CATALOG / "locales" / f"{name}.json").read_bytes())
                expected = {(t["en"], t["zhCn"]) for source in [legacy, self.legacy.get(name)]
                            for t in build_v3.localized_texts(source)}
                self.assertEqual({(t["en"], t["zhCn"]) for t in rows}, expected)
                for action in legacy["actions"]:
                    if view := action["command"].get("view"):
                        self.assertNotIn("localized", view)
                        view.update(localized=True, minimumHostVersion="3.6.0")
                legacy.update(version="3.6.0", minimumHostVersion="3.6.0")
                for text in build_v3.localized_texts(legacy):
                    row = next(r for r in rows if r["en"] == text["en"] and r["zhCn"] == text["zhCn"])
                    self.assertEqual(row.keys(), {"en", "zhCn", "zhHant", "ja", "ko", "es", "ptBr", "fr", "de"})
                    text.update(row)
                self.assertEqual(plugin, legacy)
        with self.assertRaises(ValueError):
            index["build"](3, destination)
        with self.assertRaises(ValueError):
            index["build"](4, self.output)

    def test_localization_rejects_stale_source_text(self):
        manifest = self.legacy["iptv"]
        manifest["name"]["zhCn"] = "未翻译"
        with self.assertRaisesRegex(ValueError, "Missing localized text"):
            build_v3.localize("iptv", manifest)

    def test_lsfg4_is_a_separate_native_package(self):
        (self.modules / "lsfg4.dll").write_bytes(b"MZ")
        assets = build_v3.package("lsfg4", self.modules)
        manifest = json.loads(assets["lsfg4.opplugin.json"])
        self.assertEqual(manifest["permissions"], ["frameGeneration"])
        self.assertEqual(manifest["frameGenerationFactors"], [2, 3, 4])
        self.assertNotIn("panelOpacity", manifest)
        with ZipFile(BytesIO(assets["lsfg4.opplugin"])) as bundle:
            self.assertEqual(set(bundle.namelist()), {
                "plugin.opplugin.json", "plugin.dll", "skills/lsfg4/SKILL.md"
            })

    def test_official_panels_inherit_player_opacity(self):
        for path in [*build_v3.BASE.values(), build_v3.NATIVE / "media-library/manifest.json"]:
            with self.subTest(path=path):
                self.assertNotIn("panelOpacity", json.loads(path.read_bytes()))
        path = self.output / "iptv.opplugin.json"
        manifest = json.loads(path.read_bytes())
        manifest["panelOpacity"] = 0.8
        path.write_text(json.dumps(manifest), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "global panel opacity"):
            index["build"](3, self.output)

    def test_wall_binding_and_subtitle_capability(self):
        def tool(stem, name):
            data = json.loads((self.output / f"{stem}.opplugin.json").read_bytes())
            return next(t for t in data["tools"] if t["id"] == name)
        source = tool("iptv", "search-many")
        sink = tool("multi-stream-wall", "open")
        self.assertEqual(source["outputSchema"]["properties"]["streams"],
                         sink["inputSchema"]["properties"]["streams"])
        streams = source["examples"][0]["output"]["streams"]
        self.assertEqual(len(set(streams)), 4)
        self.assertEqual(sink["examples"][0]["input"], {"streams": streams, "audioIndex": 0})
        data = json.loads((self.output / "ai-subtitles.opplugin.json").read_bytes())
        self.assertIn(dict(capability="subtitles.segments", version="1.0.0", tool="segments"),
                      data["provides"])

    def test_mismatched_schema_and_missing_asset_are_rejected(self):
        with self.assertRaises(ValueError):
            index["build"](3, self.modules)
        (self.output / "iptv.SKILL.md").unlink()
        with self.assertRaises(KeyError):
            index["build"](3, self.output)

    def test_appearance_catalog(self):
        (self.modules / "lsfg4.dll").write_bytes(b"MZ")
        (self.modules / "media-library.wasm").write_bytes(b"\0asm\x01\0\0\0")
        folder = self.output.parent / "appearance"
        build_v3.stage(folder, self.modules, True, True, localized=True, appearance=True)
        entries = json.loads(index["build"](5, folder))["entries"]
        self.assertEqual(len(entries), 17)
        for entry in entries:
            plugin = json.loads(entry["manifest"])
            self.assertEqual(entry["tag"], "v3.8.0")
            name = plugin["repository"]["manifest"].removesuffix(".json")
            with ZipFile(folder / name) as archive:
                self.assertEqual(archive.read("plugin.opplugin.json").decode(), entry["manifest"])
                if plugin.get("runtime") == "theme":
                    self.assertNotIn("skill", entry)
                    self.assertEqual(plugin["permissions"], [])
                    self.assertEqual(plugin["name"].keys(), build_v3.LOCALES)
                    self.assertEqual(plugin["description"].keys(), build_v3.LOCALES)
                    with ZipFile(BytesIO(archive.read("plugin.optheme"))) as payload:
                        self.assertIn(b"MIT License", payload.read("LICENSE"))
                        theme = json.loads(payload.read("theme.json"))
                        for path in theme.get("icons", {}).values():
                            self.assertIn(path, payload.namelist())
                else:
                    path = plugin["iconPath"]
                    self.assertTrue(path.startswith("M "))
                    self.assertLessEqual(len(path), 1024)
                    tokens = iter(path.split())
                    for op in tokens:
                        count = {"M":2, "L":2, "H":1, "V":1, "Z":0, "Q":4, "C":6}[op]
                        for _ in range(count):
                            n = next(tokens)
                            self.assertRegex(n, r"^\d+(?:\.\d+)?$")
                            self.assertTrue(0 <= float(n) <= 24)
        with self.assertRaises(ValueError):
            index["build"](4, folder)

    def test_remote_versions_are_independent(self):
        def release(tag):
            return dict(tag_name=tag, draft=False, prerelease=False,
                        assets=[dict(name="iptv.opplugin.json")])
        rows = [release("v2.2.0"), release("v3.0.0"), release("v2.4.0"), release("v3.6.0"),
                release("v3.6.1"), release("v3.7.0")]
        rows[-1]["draft"] = True
        with patch.dict(index["remote"].__globals__, github=lambda _: json.dumps(rows)):
            self.assertEqual(next(iter(index["remote"](2)))[1], "v2.4.0")
            self.assertEqual(next(iter(index["remote"](3)))[1], "v3.0.0")
            self.assertEqual(next(iter(index["remote"](4)))[1], "v3.6.1")


if __name__ == "__main__":
    unittest.main()
