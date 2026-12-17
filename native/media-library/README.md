# Media Library · 媒体库

An independent OpenPlayer 3 Wasm plugin for local episodes and courses. The host provides native components, selected folders, image handles, playback and private per-plugin storage. The plugin never renames files. No model, network service or external assistant is required for manual use.

这是独立的 OpenPlayer 3 Wasm 插件。宿主提供原生控件、已选目录、图片、播放和独立存储。插件不会修改媒体文件名，手工管理无需模型、网络服务或外部助手。

## Local use · 本地使用

1. Install the separately built package, review permissions and enable it. In the resource browser, open **Media Library** from a folder's menu. Choose **Preview one episode**.
2. Choose **Back to library** and **Scan next batch** to import up to 64 files at a time. Stop between pages and select the same folder later to resume. A refresh starts at the beginning and keeps manual edits. Import one folder at a time. It scans direct video children only.
3. Switch between a three-column poster grid and a list. Search visible titles or notes, filter by season for names containing `S01E02`, and choose **Continue watching** to find partial progress from the last scan. Refresh the folder to pick up newer history. Playback uses the player's own resume preferences.
4. Episodes hide generated titles and summaries until marked watched, played through 95%, or explicitly revealed. The file stem remains visible, shortened through the episode number for recognized episode names. Course names containing `lesson`, `lecture`, `course`, `课程`, `课时` or `讲座` show summaries by default. Change the classification on an item's detail page.
5. Save a title and single-line notes to protect them from automated edits. The library snapshot is limited to 512 KiB. A save that exceeds the limit leaves the previous snapshot intact.

单独安装插件包，检查权限并启用。在资源浏览器的文件夹菜单中选择 **媒体库**，先预览一集。返回列表后每次最多扫描 64 个视频，重新选中同一目录可继续上次的进度。仅扫描所选目录下的直接子文件，刷新会保留手工修改。

海报墙和列表可切换。可按可见标题、笔记或 `S01E02` 格式的季号筛选。续播列表使用最近一次扫描时的进度，刷新可更新。剧集在看完 95%、手工标记看完或主动显示前隐藏生成的标题和摘要。文件名仍可见，可识别的剧集名只显示到集号。课程默认显示摘要，详情页可修改分类。保存手工标题和单行笔记后，助手无法覆盖。媒体库快照上限为 512 KiB，超限会保留上次保存的数据。

## Build and test · 构建与检查

Use sibling `OpenPlayer` and `openplayer-plugins` checkouts with SDK 3 and the Rust `wasm32-unknown-unknown` target. From this directory run the following checks.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown
```

The separate SDK 3 [catalog builder](../catalog/build_v3.py) includes this package when invoked with `--media-library`. AI access requires an additional grant. See the [packaged guide](skills/media-library/SKILL.md) for tool inputs, batch checkpoints and consent boundaries.
