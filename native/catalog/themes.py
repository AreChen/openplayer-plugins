"""OpenPlayer 3.7 static themes. No native modules, permissions or AI hooks."""
import json
import re
from pathlib import Path

VERSION = "3.7.0"
LOCALES = "en zhCn zhHant ja ko es ptBr fr de".split()
LABELS = {
    "midnight-blue": "Midnight Blue|午夜蓝|午夜藍|ミッドナイトブルー|미드나이트 블루|Azul medianoche|Azul da meia-noite|Bleu nuit|Mitternachtsblau",
    "oled-black": "OLED Black|极夜黑|極夜黑|有機ELブラック|OLED 블랙|Negro OLED|Preto OLED|Noir OLED|OLED-Schwarz",
    "arctic-white": "Arctic White|极地白|極地白|アークティックホワイト|북극 화이트|Blanco ártico|Branco ártico|Blanc polaire|Polarweiß",
    "lavender": "Lavender|薰衣草|薰衣草|ラベンダー|라벤더|Lavanda|Lavanda|Lavande|Lavendel",
    "outline": "Fine Outline|纤细线条|纖細線條|細線|가는 선|Trazo fino|Traço fino|Trait fin|Feine Linien",
    "rounded": "Soft Rounded|柔和圆角|柔和圓角|ソフトラウンド|둥근 모서리|Bordes suaves|Cantos suaves|Angles doux|Sanfte Rundungen",
}
PALETTES = {
    # Surface, panel, strong panel, accent, text, secondary text, controls, border, radius
    "midnight-blue": ("091323", "101f34", "1b304d", "66d9eb", "edf6ff", "a1b7d0", "233954", "384d67", 12),
    "oled-black": ("000000", "000000", "131313", "f5ac66", "ffffff", "bcbcbc", "191919", "333333", 6),
    "arctic-white": ("f3f7fa", "ffffff", "e1ebf4", "12639b", "12273a", "465f75", "e8eff5", "c4d4e1", 9),
    "lavender": ("1b1626", "251e34", "36294c", "d7b6ff", "f9f4ff", "c6b6da", "3f3256", "59486c", 16),
}
# The same stable IDs work for a plugin installed before or after the pack.
PLUGIN_PATHS = {
    "ai.subtitles": "M3 5H15M21 12V19H3V5M6 14H10M14 14H17M18 2V10M14 6H22",
    "media.library": "M3 5V19M7 5V19M11 5V19M15 6L21 18M16 10L19 9",
    "lsfg4": "M3 6L10 12L3 18M10 6L17 12L10 18M20 5V19",
    "xefg": "M3 5L15 19M3 19L15 5M17 8L21 12L17 16",
    "dlssnr": "M3 12L12 3L21 12L12 21ZM8 12L12 8L16 12L12 16Z",
    "iptv": "M3 6H21V18H3ZM8 21H16M10 10L14 12L10 14Z",
    "segment.export": "M13 4H3V20H20V12M15 3H21V9M21 3L12 12M7 9L10 12L7 15Z",
    "multi.stream.wall": "M3 4H21V20H3ZM12 4V20M3 12H21",
    "subtitle.typography": "M4 6V4H20V6M12 4V16M9 16H15M5 20H19",
    "capture.tools": "M3 7H7L9 4H15L17 7H21V20H3ZM8 13C8 7.67 16 7.67 16 13C16 18.33 8 18.33 8 13Z",
    "network.stream": "M6 6L18 12L6 18ZM20 7Q24 12 20 17M3 7Q0 12 3 17",
}
# The SDK's manifest path grammar requires separate tokens, even around Z.
PLUGIN_PATHS = {
    key: " ".join(re.sub(r"([A-Za-z])", r" \1 ", path).split())
    for key, path in PLUGIN_PATHS.items()
}
PATHS = {
    "play": "M6 3.5L20 12L6 20.5Z", "pause": "M6 4H9V20H6ZM15 4H18V20H15Z",
    "next": "M5 5L16 12L5 19ZM19 5V19", "previous": "M19 5L8 12L19 19ZM5 5V19",
    "stop": "M5 5H19V19H5Z", "list": "M4 5H20M4 12H16M4 19H12M18 16L22 19L18 22Z",
    "fullscreen": "M4 9V4H9M15 4H20V9M20 15V20H15M9 20H4V15",
    "exitFullscreen": "M4 9H9V4M15 4V9H20M20 15H15V20M9 20V15H4",
    "close": "M6 6L18 18M6 18L18 6", "maximize": "M5 5H19V19H5Z",
    "minimize": "M5 12H19", "restore": "M5 9H15V19H5ZM9 5H19V15",
    "volumeMuted": "M3 9H7L12 5V19L7 15H3ZM16 10L21 15M16 15L21 10",
    "volumeLow": "M3 9H7L12 5V19L7 15H3ZM16 10Q18 12 16 14",
    "volumeMedium": "M3 9H7L12 5V19L7 15H3ZM16 8Q20 12 16 16",
    "volumeHigh": "M3 9H7L12 5V19L7 15H3ZM15 9Q18 12 15 15M18 6Q24 12 18 18",
    "settings": "M3 7H8M13 7H21M8 5H13V9H8ZM3 17H12M17 17H21M12 15H17V19H12Z",
    "folder": "M3 5H10L13 8H21V19H3ZM3 10H21", "search": "M17 10A7 7 0 1 0 3 10A7 7 0 1 0 17 10M15 15L21 21",
    "chevronRight": "M9 5L16 12L9 19", "chevronDown": "M5 9L12 16L19 9",
    "subtitles": "M3 5H21V19H3ZM6 12H9M12 12H18M6 15H12M15 15H18",
    "record": "M20 12A8 8 0 1 0 4 12A8 8 0 1 0 20 12ZM15 12A3 3 0 1 0 9 12A3 3 0 1 0 15 12Z",
    "arrowLeft": "M20 12H4M11 5L4 12L11 19", "arrowRight": "M4 12H20M13 5L20 12L13 19",
    "check": "M4 12L10 18L21 6",
    **{f"plugin:dev.openplayer.{k}:icon": v for k, v in PLUGIN_PATHS.items()},
}


def build(archive, platforms):
    files = {}
    for slug, label in LABELS.items():
        stem = "theme-" + slug
        filename = stem + ".opplugin.json"
        manifest = dict(apiVersion=3, runtime="theme", ai=dict(supported=False), permissions=[], actions=[],
                        id="dev.openplayer.theme." + slug.replace("-", "."), version=VERSION,
                        name=dict(zip(LOCALES, label.split("|"), strict=True)), minimumHostVersion=VERSION,
                        author="OpenPlayer contributors", platforms=platforms,
                        repository=dict(owner="AreChen", name="openplayer-plugins", manifest=filename))
        assets = {"LICENSE": (Path(__file__).resolve().parents[2] / "LICENSE").read_bytes()}
        theme = dict(schemaVersion=1, license="MIT")
        if slug in PALETTES:
            *colors, radius = PALETTES[slug]
            light = slug == "arctic-white"
            tokens = dict(zip("surface panel panelStrong accent text muted control line".split(),
                              ["#" + c for c in colors], strict=True))
            tokens.update(onAccent="#ffffff" if light else "#080b12", card=tokens["panelStrong"],
                          menu=tokens["panel"], sidebar=tokens["panel"], input=tokens["control"])
            theme.update(kind="complete", appearance="light" if light else "dark", colors=tokens,
                         controls=dict(radius=radius, borderWidth=1, shadow=radius, trackHeight=4,
                                       thumbSize=12, titlebarOpacity=.75, transportOpacity=.84, panelOpacity=.91))
        else:
            theme.update(kind="icons", icons={})
            rounded = slug == "rounded"
            cap, join, width = ("round", "round", 2.3) if rounded else ("square", "miter", 1.45)
            for key, d in PATHS.items():
                file = "icons/" + key.replace(":", "-").replace(".", "-") + ".svg"
                theme["icons"][key] = file
                assets[file] = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">'
                                f'<path fill="none" stroke="#fff" stroke-width="{width}" '
                                f'stroke-linecap="{cap}" stroke-linejoin="{join}" d="{d}"/></svg>').encode()
        data = json.dumps(manifest, ensure_ascii=False).encode()
        module = archive({"theme.json": json.dumps(theme).encode(), **assets})
        files[filename] = data
        files[stem + ".optheme"] = module
        files[stem + ".opplugin"] = archive({"plugin.opplugin.json": data, "plugin.optheme": module})
    return files
