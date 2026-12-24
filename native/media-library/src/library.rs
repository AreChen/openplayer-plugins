use super::*;
use openplayer_plugin_sdk::NativePage;
use std::hash::{DefaultHasher, Hash, Hasher};

// A new result set starts at the top, while density and layout changes keep
// the current item in view. Never put a search string in a component ID.
fn titles_page(q: &Query) -> String {
    let mut id = DefaultHasher::new();
    (&q.text, &q.order, q.season).hash(&mut id);
    format!("titles-{:x}", id.finish())
}

fn home_shelf(title: &str) -> &'static str {
    match title {
        "继续观看" | "Continue watching" => "continue",
        "最近添加" | "Recently added" => "recent",
        "最近更新的剧集" | "New episodes" => "shows",
        "我的收藏" | "Favorites" => "favorites",
        _ => "collections",
    }
}

fn tile(item: &Item, id: String, wide: bool) -> PageItem {
    let image = if wide && !item.backdrop.is_empty() {
        &item.backdrop
    } else {
        &item.image
    };
    PageItem {
        id,
        title: if item.title.is_empty() {
            "—".into()
        } else {
            item.title.clone()
        },
        detail: item.subtitle.clone(),
        // The host supplies only series artwork for hidden episodes.
        image: (!image.is_empty()).then(|| image.clone()),
        page: Some(format!("open.{}", item.id)),
        progress: item
            .position
            .saturating_mul(100)
            .checked_div(item.duration)
            .unwrap_or_default()
            .min(100) as u8,
        badge: item.badge.clone(),
        play: (!item.folder && !item.unavailable).then(|| format!("play.{}", item.id)),
    }
}

struct Ui<'a> {
    out: &'a mut ViewResponse,
    zh: bool,
}
impl Ui<'_> {
    fn t<'a>(&self, cn: &'a str, en: &'a str) -> &'a str {
        if self.zh { cn } else { en }
    }
    fn button(&mut self, id: &str, cn: &str, en: &str) {
        self.out.button(id, self.t(cn, en), false)
    }
    fn primary(&mut self, id: &str, cn: &str, en: &str) {
        self.out.button(id, self.t(cn, en), true)
    }
    fn submit(&mut self, id: &str, cn: &str, en: &str) {
        self.out.components.push(Component::ActionBar {
            items: vec![openplayer_plugin_sdk::ViewAction {
                id: id.into(),
                label: self.t(cn, en).into(),
                primary: true,
                disabled_reason: None,
            }],
        })
    }
    fn label(&mut self, cn: &str, en: &str) {
        self.out.label(self.t(cn, en))
    }
    fn input(&mut self, id: &str, cn: &str, en: &str, value: &str) {
        self.out.input(id, self.t(cn, en), value)
    }
    fn row(&mut self, id: &str, label: &str, detail: &str) {
        self.out.components.push(Component::Row {
            id: id.into(),
            label: if label.is_empty() {
                "—".into()
            } else {
                label.into()
            },
            detail: detail.into(),
        })
    }
    fn toggle(&mut self, id: &str, cn: &str, en: &str, on: bool) {
        self.row(
            id,
            self.t(cn, en),
            if on {
                self.t("已开启", "On")
            } else {
                self.t("已关闭", "Off")
            },
        )
    }
    fn add(&mut self, first: bool) {
        let items = [
            (
                "local",
                "folder",
                "本地文件夹",
                "Local folder",
                "电脑、移动硬盘或映射的网络目录",
                "This computer, external drives or mounted shares",
            ),
            (
                "protocol.jellyfin",
                "tv",
                "Jellyfin",
                "Jellyfin",
                "浏览服务器上的影片、分集和收藏",
                "Browse server libraries, episodes and favorites",
            ),
            (
                "protocol.openlist",
                "category",
                "OpenList",
                "OpenList",
                "通过文件接口选择要加入的目录",
                "Pick folders through the file API",
            ),
            (
                "protocol.webdav",
                "stream",
                "WebDAV",
                "WebDAV",
                "连接 NAS 或支持 WebDAV 的网盘",
                "Connect a NAS or WebDAV storage",
            ),
            (
                "protocol.openlist-media",
                "frames",
                "OpenList Media · 实验",
                "OpenList Media · Experimental",
                "使用服务器的媒体接口浏览",
                "Browse through the server’s Media API",
            ),
        ]
        .into_iter()
        .map(
            |(id, icon, cn, en, zh, help)| openplayer_plugin_sdk::ActionChoice {
                id: id.into(),
                icon: icon.into(),
                title: self.t(cn, en).into(),
                description: self.t(zh, help).into(),
            },
        )
        .collect();
        self.out.components.push(Component::Choices {
            title: if first {
                self.t("创建你的媒体库", "Build your library")
            } else {
                self.t("添加媒体源", "Add a source")
            }
            .into(),
            description: self
                .t(
                    "选择视频目录或连接服务器。原文件会保留在原来的位置。",
                    "Choose a video folder or connect a server. Original files stay in place.",
                )
                .into(),
            items,
        });
    }
    fn name(&mut self) {
        self.input("name", "名称（可选）", "Name (optional)", "");
        self.input(
            "category",
            "分类 · 电影、剧集、课程、合集或自定义",
            "Category · Movies, TV, Courses, Collection or custom",
            "",
        );
    }
    fn pagination(&mut self, q: &Query, total: u32) {
        if q.offset > 0 {
            self.button("prev", "上一页", "Previous")
        }
        if q.offset.saturating_add(u32::from(q.limit)) < total {
            self.button("next", "下一页", "Next")
        }
    }
}

impl State {
    pub(super) fn render_page(&mut self, mut page: Page, zh: bool, out: &mut ViewResponse) {
        if let Some(account) = page.options.remove("remoteSource")
            && self.query.section != Section::Remote
        {
            self.enter(Self::query(Section::Remote));
            self.query.source = account;
        }
        if let Some(active) = page.options.remove("activeSource") {
            if self.query.section == Section::Remote {
                self.enter(Self::query(Section::Browse));
            }
            self.query.source = active;
        }
        if let Some(group) = page.options.remove("activeGroup") {
            self.query.group = group;
            if self.query.group.is_empty() {
                self.query.offset = 0;
            }
        }
        self.options = std::mem::take(&mut page.options);
        let q = &self.query;
        let mut u = Ui { out, zh };
        let active = match q.section {
            Section::Home => 0,
            Section::Collections => 2,
            Section::Remote | Section::Sources => 3,
            Section::Settings | Section::Tasks | Section::Maintenance => 4,
            _ => 1,
        };
        u.out.components.push(Component::FormScope {
            id: format!(
                "{:?}/{}/{}/{}/{}/{}/{}",
                q.section, self.pane, q.item, q.source, q.group, self.selected, self.protocol
            ),
        });
        u.out.components.push(Component::IconTabs {
            active,
            items: [
                ("home", "home", "首页", "Home"),
                ("browse", "frames", "浏览", "Browse"),
                ("collections", "bookmark", "合集", "Collections"),
                ("sources", "drive", "媒体源", "Sources"),
                ("settings", "settings", "设置", "Settings"),
            ]
            .into_iter()
            .map(|(id, icon, cn, en)| openplayer_plugin_sdk::ViewTab {
                id: id.into(),
                icon: icon.into(),
                label: u.t(cn, en).into(),
            })
            .collect(),
        });
        if !self.parents.is_empty() || !self.pane.is_empty() || q.section != Section::Home {
            u.button("back", "返回", "Back")
        }
        if !page.message.is_empty() {
            u.out.label(&page.message)
        }
        if !self.pane.is_empty() {
            if self.pane == "discovery" {
                self.lookup = page
                    .items
                    .iter()
                    .map(|i| (i.id.clone(), i.subtitle.clone()))
                    .collect();
            }
            self.panel(&mut u, &page);
            return;
        }
        if let Some(i) = &page.feature {
            let mut item = tile(i, "feature".into(), true);
            if q.section == Section::Detail {
                item.page = None
            }
            let action = if i.position > 0 && !i.watched {
                format!(
                    "{}  {}:{:02}",
                    u.t("继续观看", "Resume"),
                    i.position / 60000,
                    i.position / 1000 % 60
                )
            } else {
                u.t("播放", "Play").into()
            };
            u.out.components.push(Component::Spotlight {
                item,
                summary: i.description.clone(),
                action,
            });
        }
        match q.section {
            Section::Home if page.total == 0 => {
                u.add(true);
            }
            Section::Home => {
                u.out.components.push(Component::Search {
                    id: "query".into(),
                    label: u
                        .t(
                            "搜索媒体库 · 支持拼音和首字母",
                            "Search your library · Titles, cast or summary",
                        )
                        .into(),
                    value: String::new(),
                    submit: "search".into(),
                    clear: Some("clear".into()),
                });
                u.button("resume", "继续观看", "Continue watching");
                u.button("favorites", "我的收藏", "Favorites");
                u.button("unmatched", "待匹配", "Unmatched");
            }
            Section::Sources => {
                for item in page.sources.iter().filter(|s| s.group.is_empty()).take(96) {
                    u.row(&format!("source.{}", item.id), &item.title, &item.subtitle);
                }
                u.add(false);
            }
            Section::Remote => {
                for i in &page.items {
                    if i.unavailable {
                        u.out.label(&i.title);
                        continue;
                    }
                    let prefix = if i.folder { "folder" } else { "play" };
                    u.row(
                        &format!("{prefix}.{}", i.id),
                        &i.title,
                        if i.folder {
                            u.t("打开目录", "Open folder")
                        } else {
                            u.t("播放", "Play")
                        },
                    );
                }
                u.pagination(q, page.total);
                u.name();
                u.submit(
                    "import",
                    "将当前目录加入媒体库",
                    "Add this directory to library",
                );
            }
            Section::Settings => self.settings(&mut u),
            Section::Tasks => {
                if page.items.is_empty() {
                    u.label("暂无后台任务", "No active tasks")
                }
                for item in &page.items {
                    u.out.label(format!("{} · {}%", item.title, item.position));
                    if item.watched {
                        u.button(&format!("resumejob.{}", item.id), "继续", "Resume")
                    } else {
                        u.button(&format!("pause.{}", item.id), "暂停", "Pause")
                    }
                    u.button(&format!("cancel.{}", item.id), "取消", "Cancel");
                }
            }
            Section::Detail => {
                if let Some(i) = &page.feature {
                    if i.hidden {
                        u.primary("reveal", "显示本集内容", "Reveal this episode");
                    }
                    if !i.unavailable {
                        u.primary("play", "播放", "Play");
                        if i.position > 0 {
                            u.button("restart", "从头播放", "Start over")
                        }
                    } else {
                        u.label(
                            "文件失联，请检查媒体源。",
                            "File unavailable. Check the source.",
                        )
                    }
                    if !i.unavailable {
                        u.button("inspect", "媒体信息", "Media info");
                    }
                    if !self.text("technical").is_empty() {
                        u.out.components.push(Component::TextBlock {
                            id: "technical-info".into(),
                            text: self.text("technical").into(),
                        });
                    }
                    if !i.group.is_empty() {
                        u.button(&format!("show.{}", i.group), "全部分集", "All episodes");
                        u.button("skip", "片头片尾", "Intro & credits")
                    }
                    if i.favorite {
                        u.button("unfavorite", "取消收藏", "Unfavorite")
                    } else {
                        u.button("favorite", "收藏", "Favorite")
                    }
                    if i.watched {
                        u.button("unwatch", "标为未看", "Mark unwatched")
                    } else {
                        u.button("watch", "标为已看", "Mark watched")
                    }
                    if i.season.is_some() {
                        u.button(
                            if i.watched {
                                "unwatch-season"
                            } else {
                                "watch-season"
                            },
                            if i.watched {
                                "整季未看"
                            } else {
                                "整季已看"
                            },
                            if i.watched {
                                "Reset season"
                            } else {
                                "Watched season"
                            },
                        )
                    }
                    if !i.hidden {
                        for s in [&i.original, &i.genres, &i.cast] {
                            if !s.is_empty() {
                                u.out.label(s);
                            }
                        }
                        if !i.description.is_empty() {
                            u.out.components.push(Component::TextBlock {
                                id: "overview".into(),
                                text: i.description.clone(),
                            })
                        }
                        u.button("edit", "编辑资料", "Edit details");
                    }
                    u.button("correct", "匹配影片", "Find match");
                    u.button("manage", "管理", "Manage");
                }
            }
            _ => {
                if q.section == Section::Collections && q.group.is_empty() {
                    u.input("collection", "新合集名称", "New collection name", "");
                    u.button("new-collection", "创建合集", "Create collection");
                }
                if matches!(q.section, Section::Collections | Section::Episodes)
                    && !q.group.is_empty()
                {
                    if page.total > 0 {
                        u.primary("play-all", "顺序播放", "Play all");
                        u.button("shuffle", "随机播放", "Shuffle");
                    }
                    if q.group.starts_with('c') {
                        u.button("organize", "编辑合集", "Edit collection");
                    }
                }
                let label = match q.section {
                    Section::Continue => u.t("继续观看", "Continue watching"),
                    Section::Favorites => u.t("收藏", "Favorites"),
                    Section::Episodes => u.t("分集", "Episodes"),
                    Section::Collections => u.t("合集", "Collections"),
                    Section::Maintenance => u.t("缺失文件或海报", "Missing files or posters"),
                    Section::Unmatched => u.t("待匹配", "Unmatched"),
                    _ => u.t("全部影片", "All titles"),
                };
                if q.section == Section::Episodes {
                    u.button("season.all", "全部", "All");
                    for season in page.seasons.iter().take(48) {
                        u.out.button(
                            &format!("season.s{season}"),
                            match season {
                                0 => u.t("特别篇", "Specials").into(),
                                s if zh => format!("第 {s} 季"),
                                s => format!("Season {s}"),
                            },
                            Some(*season) == q.season,
                        );
                    }
                }
                u.out.components.push(Component::Search {
                    id: "query".into(),
                    label: u
                        .t(
                            "影片、演员、简介 · 支持拼音和首字母",
                            "Title, cast or summary · Pinyin and initials supported",
                        )
                        .into(),
                    value: q.text.clone(),
                    submit: "search".into(),
                    clear: Some("clear".into()),
                });
                let density = match self.text("density") {
                    "compact" => PosterDensity::Compact,
                    "comfortable" => PosterDensity::Comfortable,
                    _ => PosterDensity::Standard,
                };
                let layout = match self.text("layout") {
                    "list" => PageLayout::List {},
                    "landscape" => PageLayout::Landscape { density },
                    _ => PageLayout::Posters { density },
                };
                u.button("layout", "切换视图", "Change view");
                if q.section == Section::Browse {
                    let order = match q.order.as_str() {
                        "name" => u.t("名称", "Title"),
                        "year" => u.t("年份", "Year"),
                        "rating" => u.t("评分", "Rating"),
                        "flat" => u.t("不分组", "Ungrouped"),
                        _ => u.t("最近添加", "Newest"),
                    };
                    u.out.button("sort", order, false);
                }
                if q.section == Section::Unmatched {
                    u.primary("match", "自动匹配", "Match automatically")
                }
                if page.items.is_empty() {
                    if q.text.is_empty() {
                        u.label("这里还没有内容", "No items here yet");
                    } else {
                        u.label(
                            "没有匹配的影片，请更换关键词或清空搜索。",
                            "No matches. Try another keyword or clear the search.",
                        );
                    }
                } else {
                    u.out.components.push(Component::Page {
                        page: NativePage {
                            page: titles_page(q),
                            title: format!("{label} · {}", page.total),
                            layout,
                            offset: q.offset,
                            total: page.total,
                            items: page
                                .items
                                .iter()
                                .enumerate()
                                .map(|(n, item)| {
                                    tile(
                                        item,
                                        format!("item-{n}"),
                                        self.text("layout") == "landscape",
                                    )
                                })
                                .collect(),
                        },
                    });
                }
                u.pagination(q, page.total);
            }
        }
        if q.section == Section::Home {
            let layout = self.home_order();
            let rank = |title: &str| layout.iter().position(|v| *v == home_shelf(title));
            page.shelves.retain(|(title, _)| rank(title).is_some());
            page.shelves.sort_by_key(|(title, _)| rank(title));
        }
        for (n, (title, items)) in page.shelves.into_iter().enumerate() {
            let landscape = home_shelf(&title) == "continue";
            u.out.components.push(Component::Shelf {
                id: if q.section == Section::Home {
                    format!("shelf-{}", home_shelf(&title))
                } else {
                    format!("shelf-{n}")
                },
                title,
                landscape,
                items: items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| tile(item, format!("cover-{n}-{i}"), landscape))
                    .collect(),
            });
        }
    }
    fn home_order(&self) -> Vec<&str> {
        match self.text("home") {
            "" => vec!["continue", "recent", "shows", "favorites", "collections"],
            v => v.split(',').collect(),
        }
    }
    fn settings(&self, u: &mut Ui<'_>) {
        let start = match self.text("start") {
            "library" => u.t("媒体库", "Library"),
            "last" => u.t("上次页面", "Last page"),
            "browser" => u.t("资源浏览器", "Browser"),
            _ => u.t("播放器", "Player"),
        };
        u.row("start", u.t("启动首页", "Start page"), start);
        u.row(
            "default-layout",
            u.t("默认视图", "Default view"),
            match self.text("layout") {
                "list" => u.t("列表", "List"),
                "landscape" => u.t("宽幅", "Wide"),
                _ => u.t("海报", "Posters"),
            },
        );
        u.row(
            "density",
            u.t("海报密度", "Poster density"),
            match self.text("density") {
                "compact" => u.t("紧凑", "Compact"),
                "comfortable" => u.t("宽松", "Comfortable"),
                _ => u.t("标准", "Standard"),
            },
        );
        u.toggle(
            "spoilers",
            "防剧透",
            "Hide spoilers",
            self.text("spoilers") != "show",
        );
        u.toggle(
            "autoplay",
            "连续播放",
            "Autoplay",
            self.text("autoplay") != "off",
        );
        u.toggle(
            "auto-refresh",
            "打开时刷新",
            "Refresh on open",
            self.text("refresh") == "on",
        );
        u.row(
            "tmdb",
            "TMDB",
            if self.text("tmdb") == "on" {
                u.t("已配置", "Configured")
            } else {
                u.t("设置凭据", "Set credentials")
            },
        );
        u.toggle(
            "auto-match",
            "扫描后自动匹配",
            "Match after scan",
            self.text("scrape") == "on",
        );
        let used = self.text("cacheBytes").parse::<u64>().unwrap_or_default() / 1048576;
        let budget = self.text("cache").parse::<u64>().unwrap_or(2);
        u.row(
            "cache",
            u.t("图片缓存", "Image cache"),
            &format!("{used} MiB / {budget} GiB"),
        );
        u.button("clear-cache", "清理缓存", "Clear cache");
        u.button("sections", "首页栏目", "Home sections");
        u.toggle(
            "auto-skip",
            "跳过已标记的片头片尾",
            "Skip marked intros & credits",
            self.text("skip") != "off",
        );
        u.button("tasks", "任务", "Tasks");
        u.button("maintenance", "检查缺失", "Missing items");
        u.button("backup", "备份与恢复", "Backup & restore");
        u.button("about", "关于", "About");
    }
    fn panel(&self, u: &mut Ui<'_>, p: &Page) {
        match self.pane.as_str() {
            "sections" => {
                let layout = self.home_order();
                u.label(
                    "用数字排列栏目顺序，填 0 隐藏。",
                    "Number sections in order. Enter 0 to hide.",
                );
                for (k, cn, en) in [
                    ("continue", "继续观看", "Continue watching"),
                    ("recent", "最近添加", "Recently added"),
                    ("shows", "最新剧集", "New episodes"),
                    ("favorites", "我的收藏", "Favorites"),
                    ("collections-order", "我的合集", "Collections"),
                ] {
                    let key = if k == "collections-order" {
                        "collections"
                    } else {
                        k
                    };
                    u.input(
                        k,
                        cn,
                        en,
                        &layout
                            .iter()
                            .position(|v| *v == key)
                            .map_or(0, |i| i + 1)
                            .to_string(),
                    );
                }
                u.primary("save-home", "保存首页", "Save layout");
            }
            "organize" => {
                u.input("collection", "名称", "Name", self.text("collectionTitle"));
                u.input("from", "移动第几项", "Move item number", "");
                u.input("to", "至第几项", "To position", "");
                u.primary("save-order", "保存", "Save");
                u.button("confirm-delete", "删除合集", "Delete collection");
            }
            "confirm-delete" => {
                u.label(
                    "移除合集，保留其中的影片。",
                    "Delete the collection and keep the titles.",
                );
                u.primary("delete", "确认删除", "Delete");
            }
            "local" => {
                if !self.selection.is_empty() {
                    u.out
                        .label(&self.selection[..self.selection.floor_char_boundary(512)]);
                }
                u.name();
                u.toggle(
                    "recursive",
                    "包含子目录",
                    "Include subfolders",
                    self.recursive,
                );
                if self.selection.is_empty() {
                    u.primary("pick", "选择文件夹", "Choose folder")
                } else {
                    u.primary("preview", "加入媒体库", "Add to library")
                }
            }
            "connect" => {
                u.out.label(match self.protocol.as_str() {
                    "jellyfin" => "Jellyfin",
                    "webdav" => "WebDAV",
                    "openlist-media" => "OpenList Media",
                    _ => "OpenList",
                });
                if self.protocol == "jellyfin" {
                    u.button("discover", "发现局域网服务器", "Find LAN servers")
                }
                u.input(
                    "address",
                    "服务地址（含协议和端口）",
                    "Server URL including port",
                    &self.address,
                );
                u.input("name", "显示名称", "Display name", "");
                u.input("username", "用户名", "Username", "");
                u.input("catalog-secret", "密码或令牌", "Password or token", "");
                u.submit("connect", "测试并连接", "Test & connect");
            }
            "discovery" => {
                for i in p.items.iter().take(64) {
                    u.row(&format!("discovered.{}", i.id), &i.title, &i.subtitle)
                }
                u.button("protocol.jellyfin", "手动填写", "Enter manually")
            }
            "source" => {
                if let Some(s) = p.sources.iter().find(|i| i.id == self.selected) {
                    u.out.label(&s.subtitle);
                    if s.folder {
                        let mut libraries = p
                            .sources
                            .iter()
                            .filter(|child| child.group == s.id)
                            .peekable();
                        if libraries.peek().is_some() {
                            u.label("已导入的媒体库", "Imported libraries");
                            for child in libraries.take(40) {
                                u.row(
                                    &format!("filter.{}", child.id),
                                    &child.title,
                                    &child.subtitle,
                                );
                                u.button(
                                    &format!("source.{}", child.id),
                                    "管理此媒体库",
                                    "Manage this library",
                                );
                            }
                            u.label("服务器设置", "Server settings");
                        }
                        u.primary(&format!("remote.{}", s.id), "浏览服务器", "Browse server");
                        u.button(
                            &format!("protocol.{}", s.original),
                            "重新登录",
                            "Sign in again",
                        );
                        u.input(
                            "consumer",
                            "只读共享 · 目标插件 ID",
                            "Read access · plugin ID",
                            "",
                        );
                        u.button("share", "授权浏览", "Share listing");
                        u.button("unshare", "撤销共享", "Revoke");
                        if s.original == "jellyfin" {
                            u.toggle(
                                if s.favorite {
                                    "toggle.sync.off"
                                } else {
                                    "toggle.sync.on"
                                },
                                "同步进度与收藏",
                                "Sync progress & favorites",
                                s.favorite,
                            );
                            u.toggle(
                                if s.watched {
                                    "toggle.transcode.off"
                                } else {
                                    "toggle.transcode.on"
                                },
                                "允许转码回退",
                                "Allow transcoding",
                                s.watched,
                            );
                        }
                    } else {
                        u.primary(&format!("filter.{}", s.id), "浏览媒体库", "Browse library");
                        u.button("refresh", "刷新", "Refresh");
                        if s.original == "local" {
                            u.button("relocate", "重映射路径", "Remap path")
                        }
                        u.input("category", "分类", "Category", &s.category);
                        u.button("source-category", "保存分类", "Save category");
                    }
                    u.button("test", "检测连接", "Check connection");
                    u.input("name", "名称", "Name", &s.title);
                    u.button("save-source", "保存名称", "Save name");
                    u.button("confirm-source", "移除媒体源", "Remove source");
                }
            }
            "confirm-source" | "confirm-remove" => {
                u.label(
                    "只移除索引和关联资料，源文件会保留。",
                    "Only the index and related details will be removed. Original files are kept.",
                );
                u.primary(
                    if self.pane == "confirm-source" {
                        "remove-source"
                    } else {
                        "remove"
                    },
                    "确认移除",
                    "Remove",
                );
            }
            "backup" => {
                u.toggle(
                    "backups-history",
                    "进度和收藏",
                    "Progress & favorites",
                    self.flags[0],
                );
                u.toggle("backups-art", "自定义图片", "Custom images", self.flags[1]);
                u.toggle(
                    "backups-host",
                    "服务器地址（排除凭据）",
                    "Server addresses without credentials",
                    self.flags[2],
                );
                u.primary("export", "导出到文件夹", "Export to folder");
                u.label(
                    "导入会保留已有条目。导入后请重新连接服务器或重映射目录。",
                    "Import keeps existing entries. Reconnect servers or remap folders afterwards.",
                );
                u.button("restore", "从 .oplibrary 恢复", "Restore .oplibrary");
            }
            "tmdb" => {
                u.label(
                    "在 themoviedb.org/settings/api 申请凭据。留空保存将移除凭据。",
                    "Apply at themoviedb.org/settings/api. Save blank to disconnect.",
                );
                u.input(
                    "language",
                    "资料语言 · 留空跟随界面",
                    "Language · blank follows app",
                    self.text("language"),
                );
                u.input(
                    "catalog-secret",
                    "TMDB 读取令牌或 API 密钥",
                    "TMDB read token or API key",
                    "",
                );
                u.submit("set-tmdb", "测试并保存", "Test & save");
            }
            "about" => {
                u.label("媒体库 · 3.5.0", "Media Library · 3.5.0");
                u.out.label(
                    "This product uses the TMDB API but is not endorsed or certified by TMDB.",
                )
            }
            "results" => {
                if p.items.is_empty() {
                    u.label("没有匹配结果", "No matches")
                }
                for i in &p.items {
                    u.row(
                        &format!("choose.{}.{}", i.category, i.id),
                        &i.title,
                        &i.subtitle,
                    )
                }
            }
            _ => {
                if let Some(i) = &p.feature {
                    match self.pane.as_str() {
                        "manage" => {
                            u.input("collection", "合集名称", "Collection name", "");
                            u.button("add-to", "加入合集", "Add to collection");
                            u.button("remove-from", "从合集移除", "Remove from collection");
                            u.button("picture", "更换海报", "Change poster");
                            u.button("background", "更换背景", "Change backdrop");
                            if self.text("location") == "local" {
                                u.button("locate", "定位文件", "Locate file")
                            }
                            u.button("confirm-remove", "从媒体库移除", "Remove from library");
                        }
                        "correct" => {
                            u.input(
                                "title",
                                "片名",
                                "Title",
                                if i.series.is_empty() {
                                    &i.title
                                } else {
                                    &i.series
                                },
                            );
                            u.primary("candidates", "搜索 TMDB", "Search TMDB");
                            u.input(
                                "tmdb-id",
                                "TMDB ID",
                                "TMDB ID",
                                &i.tmdb.map(|n| n.to_string()).unwrap_or_default(),
                            );
                            u.button("match-id", "按电影 ID 匹配", "Use movie ID");
                            u.button("series-id", "按剧集 ID 匹配", "Use TV ID");
                        }
                        "edit" => {
                            u.input("title", "标题", "Title", &i.title);
                            u.out.components.push(Component::TextArea {
                                id: "summary".into(),
                                label: u.t("简介", "Overview").into(),
                                value: i.description.clone(),
                            });
                            u.input("series", "剧集名称", "Series", &i.series);
                            u.input(
                                "season",
                                "季 · 0 为特别篇",
                                "Season · 0 for specials",
                                &i.season.map(|s| s.to_string()).unwrap_or_default(),
                            );
                            u.input(
                                "episode",
                                "集",
                                "Episode",
                                &i.episode.map(|s| s.to_string()).unwrap_or_default(),
                            );
                            u.submit("save", "保存资料", "Save details");
                        }
                        "skip" => {
                            u.input(
                                "intro",
                                "片头结束时间（秒）",
                                "Intro end (seconds)",
                                self.text("intro"),
                            );
                            u.input(
                                "end",
                                "片尾开始时间（秒）",
                                "Credits start (seconds)",
                                self.text("end"),
                            );
                            u.submit("save-skip", "应用到本剧", "Apply to series");
                        }
                        _ => (),
                    }
                }
            }
        }
    }
}
