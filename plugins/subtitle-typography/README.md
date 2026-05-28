# Subtitle Typography

Official OpenPlayer plugin for subtitle typography controls.

## Features

- Font family selection.
- Font size adjustment.
- Subtitle scale adjustment.
- Letter spacing from `-10` to `10`.
- Vertical subtitle position.
- Text color.
- Outline thickness.
- Shadow offset.

The plugin intentionally does not expose line spacing because the current mpv
property behavior is unreliable in OpenPlayer's embedded host path.

## Build

Run from the repository root:

```powershell
npm run build
```

The package is written to:

```text
dist/SubtitleTypography_1.5.1.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.
