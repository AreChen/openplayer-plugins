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

    def test_remote_versions_are_independent(self):
        def release(tag):
            return dict(tag_name=tag, draft=False, prerelease=False,
                        assets=[dict(name="iptv.opplugin.json")])
        rows = [release("v2.2.0"), release("v3.0.0"), release("v2.4.0"), release("v3.0.1")]
        rows[-1]["draft"] = True
        with patch.dict(index["remote"].__globals__, github=lambda _: json.dumps(rows)):
            self.assertEqual(next(iter(index["remote"](2)))[1], "v2.4.0")
            self.assertEqual(next(iter(index["remote"](3)))[1], "v3.0.0")


if __name__ == "__main__":
    unittest.main()
