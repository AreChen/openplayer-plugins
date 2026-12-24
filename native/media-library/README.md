# Media Library · 媒体库

An independent Wasm plugin for OpenPlayer 3.5.0 and SDK 3.5.0. Review the requested permissions before confirming the import. The player enables the plugin on first installation. AI access stays off by default. The native workspace opens in the player window or docks beside playback. Local browsing and manual editing work offline without an assistant. The first launch starts with an empty index. Existing videos, history and older library snapshots remain in place.

这是面向 OpenPlayer 3.5.0 的独立 Wasm 插件。确认导入前请先检查权限。首次安装后插件默认启用，AI 接入仍默认关闭。媒体库可以展开到主窗口，也可以停靠在播放侧栏。离线浏览和手工编辑本地资料无需开启 AI。首次打开为空库，原视频、续播历史和旧媒体库文件保留。

Search from Home or Browse with Enter. Use Tab and Shift+Tab to move between fields. The details editor accepts multiple paragraphs and keeps your draft when an input needs correction. Click a caption for details, double-click the poster to play or use its play button.

在首页或浏览页输入关键词后按回车搜索。Tab 和 Shift+Tab 可在输入框间切换。资料编辑支持多行简介，输入有误时就地提示并保留草稿。点击标题直接进入详情，双击海报或点击播放键开始播放。

## Sources and playback · 来源与播放

- In **Sources**, select a local folder or use a folder's menu in the resource browser. Include subfolders for a recursive index. Removable drives and mapped paths must be available to the player. Refresh the corresponding library after reconnecting.
- For Jellyfin, OpenList or WebDAV, connect an account in the player, browse its folders and import the desired library. Credentials stay in the host's system credential service. Jellyfin synchronization can update server favorites and progress. Review sync per account. Avoid importing an OpenList folder twice through different protocols.
- Browse posters, lists and wide previews. Pick a density in Settings. Open a show to select a season and episode. Season 0 contains specials. Courses show summaries by default. Spoiler protection hides unwatched episode titles and descriptions until revealed, marked watched or 95% complete.
- Open a server under **Sources** to browse or manage its imported libraries. Search Chinese titles by text, full Pinyin or initials. Try `lbxx` for 蜡笔小新. Recent additions group episodes by show. Unwatched episodes can display the show's artwork without exposing episode stills.
- Each source keeps its own records and progress. A matching title or TMDB ID never combines accounts. Removing an index entry leaves the original media in place.

在**来源**中选择目录，也可从资源浏览器的文件夹菜单进入。递归扫描会索引子目录。移动硬盘或映射盘重新连接后可刷新对应媒体库。远程来源先在播放器里连接账号，再浏览并导入目标目录。Jellyfin 可按账号同步收藏与进度。请避免用两种协议重复导入同一 OpenList 目录。

在「媒体源」中打开服务器，即可浏览和管理已导入的库。片名支持中文、全拼和首字母搜索，例如输入 lbxx 可找到《蜡笔小新》。「最近添加」按剧集归并。未观看的分集保留整剧海报和背景图，隐藏分集剧照。

可切换海报、列表和宽幅预览，并在设置中调整密度。第 0 季显示特别篇，课程默认展示摘要。防剧透模式下，未看剧集的标题与简介会隐藏，直到主动显示、标记已看或观看达到 95%。各来源独立管理进度，同名和同一 TMDB ID 均不会跨源合并。移除索引条目会保留原文件。

## Metadata and backups · 资料与备份

Local scans read neighboring NFO and image files. Keep custom posters and manual edits separate from generated suggestions. Optional TMDB matching requires the user's own key or read token in the player. A search sends the title query to TMDB. Choose a language, check the connection and review uncertain matches before applying a movie or show ID. Review absolute anime numbering manually. Clearing thumbnails leaves custom covers intact.

Export a `.oplibrary` from the native controls. Review optional history, artwork and server settings. Treat the archive as private because it may contain folder names, file references and notes. It excludes video and connection credentials. Restore and remap local folders or reconnect servers before playback.

扫描会关联本地 NFO 和图片。可在播放器里设置 TMDB 凭据、测试连接并选择资料语言。查询会向 TMDB 发送片名。低置信度结果和动漫绝对集号请人工核对，需要时指定电影或剧集 ID。清理缩略图不会删除自定义封面。

从媒体库界面导出 `.oplibrary`。可选择是否包含历史、自定义图片和服务器设置。备份不包含视频和连接凭据，但可能含有目录、文件引用和笔记，请妥善保管。恢复后重新指定本地目录或连接服务器。

## Assistant access · 助手权限

The [packaged guide](skills/media-library/SKILL.md) covers 22 optional tools. Enable AI access in the player and check `plugin_list`. Start with `sources`. A `scan` indexes an entire approved folder tree. Use `list` with `limit: 1` to inspect one result. Lists return up to 20 entries. Match `details.mediaId` with a host `media_scan` file ID before authorized subtitle or frame extraction. Skip manual or completed records when resuming.

启用插件和播放器的 AI 开关后，可按需发现 [22 个工具](skills/media-library/SKILL.md)。`scan` 会递归索引整个授权目录。只预览一项时使用 `list` 并设置 `limit: 1`。字幕与抽帧须分别获得授权，使用 `details.mediaId` 核对宿主文件 ID。中断后重新查询，跳过人工内容和已完成的记录。

## Build and test · 构建与检查

Use sibling `OpenPlayer` and `openplayer-plugins` checkouts with SDK 3.5 and the Rust `wasm32-unknown-unknown` target. From this directory run the following checks.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked --release --target wasm32-unknown-unknown
```

The separate SDK 3 [catalog builder](../catalog/build_v3.py) includes this package when invoked with `--media-library`. AI tools require an enabled plugin and the player’s AI switch. See the [packaged guide](skills/media-library/SKILL.md) for tool inputs, batch checkpoints and consent boundaries.

The tool tests validate the 3.1 schemas, examples, page bounds and grants. Use a temporary profile for desktop verification. Check live server authentication, playback, remote synchronization and TMDB results with authorized accounts separately. The package includes no credentials or sample library.
