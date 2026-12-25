# Official marketplace assets

Run these commands from the native directory on a Linux runner with Python 3 and librsvg2-bin installed.

```sh
python3 -B catalog/previews.py target/market-svg
mkdir -p target/release-plugins
python3 -B catalog/render_previews.py target/market-svg target/release-plugins
```

The release workflow publishes the generated PNG files by content hash and a previews.json map. Keep the template list in sync with the official plugin set. Use the release's catalog-v5.json and matching previews.json as inputs to import_official.py in the market repository. Check the proposed descriptor diff, source, license and target platforms before publishing testing. Never promote local fixtures.
