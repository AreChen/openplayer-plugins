# OpenPlayer Official Plugins

Official plugin source, examples, build tooling, and release packages for
[OpenPlayer](https://github.com/AreChen/OpenPlayer).

The player repository owns the plugin host API, runtime behavior, and security
model. This repository owns official plugin implementation code and packaged
`.opplugin` release assets.

## Repository Layout

```text
plugins/
  subtitle-typography/
    manifest.json
    README.md
scripts/
  validate-manifest.mjs
  package-plugin.mjs
dist/
```

Each directory under `plugins/` is one plugin package. A plugin must include a
root `manifest.json`. Optional runtime source and assets should live inside the
same plugin directory.

## Build

```powershell
npm run build
```

The build validates every plugin manifest and writes `.opplugin` packages to
`dist/`.

## Install

Download an `.opplugin` file from the releases page and install it from
OpenPlayer's Plugins settings page, or drag the package into the player window.

## License

MIT. See [LICENSE](LICENSE).
