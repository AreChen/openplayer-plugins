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

// The host returns English or Chinese headings. Keep stable shelf IDs across languages.
fn shelf(title: &str) -> (&'static str, Option<tr::Text>) {
    match title {
        "继续观看" | "Continue watching" => ("continue", Some(tr::CONTINUE)),
        "最近添加" | "Recently added" => ("recent", Some(tr::RECENT)),
        "最近更新的剧集" | "New episodes" => ("shows", Some(tr::NEW_EPISODES)),
        "我的收藏" | "Favorites" => ("favorites", Some(tr::MY_FAVORITES)),
        "我的合集" | "Collections" => ("collections", Some(tr::MY_COLLECTIONS)),
        "来自同一媒体库" | "From the same library" => ("same", Some(tr::SAME_LIBRARY)),
        "相关影片" | "Related" => ("related", Some(tr::RELATED)),
        _ => ("collections", None),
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
    language: usize,
}
impl Ui<'_> {
    fn t(&self, text: tr::Text) -> &'static str {
        text[self.language]
    }
    fn button(&mut self, id: &str, text: tr::Text) {
        self.out.button(id, self.t(text), false)
    }
    fn primary(&mut self, id: &str, text: tr::Text) {
        self.out.button(id, self.t(text), true)
    }
    fn submit(&mut self, id: &str, text: tr::Text) {
        self.out.components.push(Component::ActionBar {
            items: vec![openplayer_plugin_sdk::ViewAction {
                id: id.into(),
                label: self.t(text).into(),
                primary: true,
                disabled_reason: None,
            }],
        })
    }
    fn label(&mut self, text: tr::Text) {
        self.out.label(self.t(text))
    }
    fn input(&mut self, id: &str, text: tr::Text, value: &str) {
        self.out.input(id, self.t(text), value)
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
    fn toggle(&mut self, id: &str, text: tr::Text, on: bool) {
        self.row(
            id,
            self.t(text),
            if on { self.t(tr::ON) } else { self.t(tr::OFF) },
        )
    }
    fn add(&mut self, first: bool) {
        let items = [
            ("local", "folder", tr::LOCAL, tr::LOCAL_HINT),
            (
                "protocol.jellyfin",
                "tv",
                &["Jellyfin"; 9],
                tr::JELLYFIN_HINT,
            ),
            (
                "protocol.openlist",
                "category",
                &["OpenList"; 9],
                tr::OPENLIST_HINT,
            ),
            ("protocol.webdav", "stream", &["WebDAV"; 9], tr::WEBDAV_HINT),
            (
                "protocol.openlist-media",
                "frames",
                tr::OPENLIST_MEDIA,
                tr::MEDIA_HINT,
            ),
        ]
        .into_iter()
        .map(
            |(id, icon, text, help)| openplayer_plugin_sdk::ActionChoice {
                id: id.into(),
                icon: icon.into(),
                title: self.t(text).into(),
                description: self.t(help).into(),
            },
        )
        .collect();
        self.out.components.push(Component::Choices {
            title: if first {
                self.t(tr::BUILD)
            } else {
                self.t(tr::ADD_SOURCE)
            }
            .into(),
            description: self.t(tr::ADD_HINT).into(),
            items,
        });
    }
    fn name(&mut self) {
        self.input("name", tr::OPTIONAL_NAME, "");
        self.input("category", tr::CATEGORY_HINT, "");
    }
    fn pagination(&mut self, q: &Query, total: u32) {
        if q.offset > 0 {
            self.button("prev", tr::PREVIOUS)
        }
        if q.offset.saturating_add(u32::from(q.limit)) < total {
            self.button("next", tr::NEXT)
        }
    }
}

impl State {
    pub(super) fn render_page(&mut self, mut page: Page, language: usize, out: &mut ViewResponse) {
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
        let mut u = Ui { out, language };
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
                ("home", "home", tr::HOME),
                ("browse", "frames", tr::BROWSE),
                ("collections", "bookmark", tr::COLLECTIONS),
                ("sources", "drive", tr::SOURCES),
                ("settings", "settings", tr::SETTINGS),
            ]
            .into_iter()
            .map(|(id, icon, text)| openplayer_plugin_sdk::ViewTab {
                id: id.into(),
                icon: icon.into(),
                label: u.t(text).into(),
            })
            .collect(),
        });
        if !self.parents.is_empty() || !self.pane.is_empty() || q.section != Section::Home {
            u.button("back", tr::BACK)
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
                    u.t(tr::RESUME),
                    i.position / 60000,
                    i.position / 1000 % 60
                )
            } else {
                u.t(tr::PLAY).into()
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
                    label: u.t(tr::LIBRARY_SEARCH).into(),
                    value: String::new(),
                    submit: "search".into(),
                    clear: Some("clear".into()),
                });
                u.button("resume", tr::CONTINUE);
                u.button("favorites", tr::MY_FAVORITES);
                u.button("unmatched", tr::UNMATCHED);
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
                            u.t(tr::OPEN_FOLDER)
                        } else {
                            u.t(tr::PLAY)
                        },
                    );
                }
                u.pagination(q, page.total);
                u.name();
                u.submit("import", tr::IMPORT_FOLDER);
            }
            Section::Settings => self.settings(&mut u),
            Section::Tasks => {
                if page.items.is_empty() {
                    u.label(tr::NO_TASKS)
                }
                for item in &page.items {
                    u.out.label(format!("{} · {}%", item.title, item.position));
                    if item.watched {
                        u.button(&format!("resumejob.{}", item.id), tr::RESUME_TASK)
                    } else {
                        u.button(&format!("pause.{}", item.id), tr::PAUSE)
                    }
                    u.button(&format!("cancel.{}", item.id), tr::CANCEL);
                }
            }
            Section::Detail => {
                if let Some(i) = &page.feature {
                    if i.hidden {
                        u.primary("reveal", tr::REVEAL);
                    }
                    if !i.unavailable {
                        u.primary("play", tr::PLAY);
                        if i.position > 0 {
                            u.button("restart", tr::RESTART)
                        }
                    } else {
                        u.label(tr::UNAVAILABLE)
                    }
                    if !i.unavailable {
                        u.button("inspect", tr::MEDIA_INFO);
                    }
                    if !self.text("technical").is_empty() {
                        u.out.components.push(Component::TextBlock {
                            id: "technical-info".into(),
                            text: self.text("technical").into(),
                        });
                    }
                    if !i.group.is_empty() {
                        u.button(&format!("show.{}", i.group), tr::ALL_EPISODES);
                        u.button("skip", tr::INTRO_CREDITS)
                    }
                    if i.favorite {
                        u.button("unfavorite", tr::UNFAVORITE)
                    } else {
                        u.button("favorite", tr::FAVORITE)
                    }
                    if i.watched {
                        u.button("unwatch", tr::UNWATCH)
                    } else {
                        u.button("watch", tr::WATCH)
                    }
                    if i.season.is_some() {
                        u.button(
                            if i.watched {
                                "unwatch-season"
                            } else {
                                "watch-season"
                            },
                            if i.watched {
                                tr::RESET_SEASON
                            } else {
                                tr::WATCH_SEASON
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
                        u.button("edit", tr::EDIT);
                    }
                    u.button("correct", tr::FIND_MATCH);
                    u.button("manage", tr::MANAGE);
                }
            }
            _ => {
                if q.section == Section::Collections && q.group.is_empty() {
                    u.input("collection", tr::NEW_COLLECTION, "");
                    u.button("new-collection", tr::CREATE);
                }
                if matches!(q.section, Section::Collections | Section::Episodes)
                    && !q.group.is_empty()
                {
                    if page.total > 0 {
                        u.primary("play-all", tr::PLAY_ALL);
                        u.button("shuffle", tr::SHUFFLE);
                    }
                    if q.group.starts_with('c') {
                        u.button("organize", tr::EDIT_COLLECTION);
                    }
                }
                let label = match q.section {
                    Section::Continue => u.t(tr::CONTINUE),
                    Section::Favorites => u.t(tr::FAVORITES),
                    Section::Episodes => u.t(tr::EPISODES),
                    Section::Collections => u.t(tr::COLLECTIONS),
                    Section::Maintenance => u.t(tr::MISSING_MEDIA),
                    Section::Unmatched => u.t(tr::UNMATCHED),
                    _ => u.t(tr::ALL_TITLES),
                };
                if q.section == Section::Episodes {
                    u.button("season.all", tr::ALL);
                    for season in page.seasons.iter().take(48) {
                        u.out.button(
                            &format!("season.s{season}"),
                            match season {
                                0 => u.t(tr::SPECIALS).into(),
                                s => u.t(tr::SEASON).replace("{s}", &s.to_string()),
                            },
                            Some(*season) == q.season,
                        );
                    }
                }
                u.out.components.push(Component::Search {
                    id: "query".into(),
                    label: u.t(tr::SEARCH).into(),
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
                u.button("layout", tr::LAYOUT);
                if q.section == Section::Browse {
                    let order = match q.order.as_str() {
                        "name" => u.t(tr::TITLE),
                        "year" => u.t(tr::YEAR),
                        "rating" => u.t(tr::RATING),
                        "flat" => u.t(tr::UNGROUPED),
                        _ => u.t(tr::NEWEST),
                    };
                    u.out.button("sort", order, false);
                }
                if q.section == Section::Unmatched {
                    u.primary("match", tr::AUTO_MATCH)
                }
                if page.items.is_empty() {
                    if q.text.is_empty() {
                        u.label(tr::EMPTY);
                    } else {
                        u.label(tr::NO_RESULTS);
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
            let rank = |title: &str| layout.iter().position(|v| *v == shelf(title).0);
            page.shelves.retain(|(title, _)| rank(title).is_some());
            page.shelves.sort_by_key(|(title, _)| rank(title));
        }
        for (n, (title, items)) in page.shelves.into_iter().enumerate() {
            let (key, text) = shelf(&title);
            let landscape = key == "continue";
            u.out.components.push(Component::Shelf {
                id: if q.section == Section::Home {
                    format!("shelf-{key}")
                } else {
                    format!("shelf-{n}")
                },
                title: text.map_or(title, |row| u.t(row).to_owned()),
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
            "library" => u.t(tr::LIBRARY),
            "last" => u.t(tr::LAST),
            "browser" => u.t(tr::BROWSER),
            _ => u.t(tr::PLAYER),
        };
        u.row("start", u.t(tr::START), start);
        u.row(
            "default-layout",
            u.t(tr::DEFAULT_VIEW),
            match self.text("layout") {
                "list" => u.t(tr::LIST),
                "landscape" => u.t(tr::WIDE),
                _ => u.t(tr::POSTERS),
            },
        );
        u.row(
            "density",
            u.t(tr::DENSITY),
            match self.text("density") {
                "compact" => u.t(tr::COMPACT),
                "comfortable" => u.t(tr::COMFORTABLE),
                _ => u.t(tr::STANDARD),
            },
        );
        u.toggle("spoilers", tr::SPOILERS, self.text("spoilers") != "show");
        u.toggle("autoplay", tr::AUTOPLAY, self.text("autoplay") != "off");
        u.toggle(
            "auto-refresh",
            tr::AUTO_REFRESH,
            self.text("refresh") == "on",
        );
        u.row(
            "tmdb",
            "TMDB",
            if self.text("tmdb") == "on" {
                u.t(tr::CONFIGURED)
            } else {
                u.t(tr::CREDENTIALS)
            },
        );
        u.toggle(
            "auto-match",
            tr::MATCH_AFTER_SCAN,
            self.text("scrape") == "on",
        );
        let used = self.text("cacheBytes").parse::<u64>().unwrap_or_default() / 1048576;
        let budget = self.text("cache").parse::<u64>().unwrap_or(2);
        u.row(
            "cache",
            u.t(tr::IMAGE_CACHE),
            &format!("{used} MiB / {budget} GiB"),
        );
        u.button("clear-cache", tr::CLEAR_CACHE);
        u.button("sections", tr::SECTIONS);
        u.toggle("auto-skip", tr::SKIP, self.text("skip") != "off");
        u.button("tasks", tr::TASKS);
        u.button("maintenance", tr::MISSING);
        u.button("backup", tr::BACKUP);
        u.button("about", tr::ABOUT);
    }
    fn panel(&self, u: &mut Ui<'_>, p: &Page) {
        match self.pane.as_str() {
            "sections" => {
                let layout = self.home_order();
                u.label(tr::ORDER_HINT);
                for (k, text) in [
                    ("continue", tr::CONTINUE),
                    ("recent", tr::RECENT),
                    ("shows", tr::NEW_EPISODES),
                    ("favorites", tr::MY_FAVORITES),
                    ("collections-order", tr::MY_COLLECTIONS),
                ] {
                    let key = if k == "collections-order" {
                        "collections"
                    } else {
                        k
                    };
                    u.input(
                        k,
                        text,
                        &layout
                            .iter()
                            .position(|v| *v == key)
                            .map_or(0, |i| i + 1)
                            .to_string(),
                    );
                }
                u.primary("save-home", tr::SAVE_LAYOUT);
            }
            "organize" => {
                u.input("collection", tr::NAME, self.text("collectionTitle"));
                u.input("from", tr::MOVE_ITEM, "");
                u.input("to", tr::POSITION, "");
                u.primary("save-order", tr::SAVE);
                u.button("confirm-delete", tr::DELETE_COLLECTION);
            }
            "confirm-delete" => {
                u.label(tr::DELETE_HINT);
                u.primary("delete", tr::DELETE);
            }
            "local" => {
                if !self.selection.is_empty() {
                    u.out
                        .label(&self.selection[..self.selection.floor_char_boundary(512)]);
                }
                u.name();
                u.toggle("recursive", tr::RECURSIVE, self.recursive);
                if self.selection.is_empty() {
                    u.primary("pick", tr::CHOOSE_FOLDER)
                } else {
                    u.primary("preview", tr::ADD_TO_LIBRARY)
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
                    u.button("discover", tr::DISCOVER)
                }
                u.input("address", tr::ADDRESS, &self.address);
                u.input("name", tr::DISPLAY_NAME, "");
                u.input("username", tr::USERNAME, "");
                u.input("catalog-secret", tr::SECRET, "");
                u.submit("connect", tr::CONNECT);
            }
            "discovery" => {
                for i in p.items.iter().take(64) {
                    u.row(&format!("discovered.{}", i.id), &i.title, &i.subtitle)
                }
                u.button("protocol.jellyfin", tr::MANUAL)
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
                            u.label(tr::IMPORTED);
                            for child in libraries.take(40) {
                                u.row(
                                    &format!("filter.{}", child.id),
                                    &child.title,
                                    &child.subtitle,
                                );
                                u.button(&format!("source.{}", child.id), tr::MANAGE_LIBRARY);
                            }
                            u.label(tr::SERVER_SETTINGS);
                        }
                        u.primary(&format!("remote.{}", s.id), tr::BROWSE_SERVER);
                        u.button(&format!("protocol.{}", s.original), tr::SIGN_IN);
                        u.input("consumer", tr::CONSUMER, "");
                        u.button("share", tr::SHARE);
                        u.button("unshare", tr::REVOKE);
                        if s.original == "jellyfin" {
                            u.toggle(
                                if s.favorite {
                                    "toggle.sync.off"
                                } else {
                                    "toggle.sync.on"
                                },
                                tr::SYNC,
                                s.favorite,
                            );
                            u.toggle(
                                if s.watched {
                                    "toggle.transcode.off"
                                } else {
                                    "toggle.transcode.on"
                                },
                                tr::TRANSCODE,
                                s.watched,
                            );
                        }
                    } else {
                        u.primary(&format!("filter.{}", s.id), tr::BROWSE_LIBRARY);
                        u.button("refresh", tr::REFRESH);
                        if s.original == "local" {
                            u.button("relocate", tr::REMAP)
                        }
                        u.input("category", tr::CATEGORY, &s.category);
                        u.button("source-category", tr::SAVE_CATEGORY);
                    }
                    u.button("test", tr::TEST);
                    u.input("name", tr::NAME, &s.title);
                    u.button("save-source", tr::SAVE_NAME);
                    u.button("confirm-source", tr::REMOVE_SOURCE);
                }
            }
            "confirm-source" | "confirm-remove" => {
                u.label(tr::REMOVE_HINT);
                u.primary(
                    if self.pane == "confirm-source" {
                        "remove-source"
                    } else {
                        "remove"
                    },
                    tr::REMOVE,
                );
            }
            "backup" => {
                u.toggle("backups-history", tr::PROGRESS, self.flags[0]);
                u.toggle("backups-art", tr::ART, self.flags[1]);
                u.toggle("backups-host", tr::SERVER_ADDRESSES, self.flags[2]);
                u.primary("export", tr::EXPORT);
                u.label(tr::IMPORT_HINT);
                u.button("restore", tr::RESTORE);
            }
            "tmdb" => {
                u.label(tr::TMDB_HINT);
                u.input("language", tr::LANGUAGE, self.text("language"));
                u.input("catalog-secret", tr::TMDB_SECRET, "");
                u.submit("set-tmdb", tr::TEST_SAVE);
            }
            "about" => {
                u.out.label(format!(
                    "{} · {}",
                    u.t(tr::MEDIA_LIBRARY),
                    env!("CARGO_PKG_VERSION")
                ));
                u.out.label(u.t(tr::TMDB_NOTICE))
            }
            "results" => {
                if p.items.is_empty() {
                    u.label(tr::NO_MATCH)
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
                            u.input("collection", tr::COLLECTION_NAME, "");
                            u.button("add-to", tr::ADD_COLLECTION);
                            u.button("remove-from", tr::REMOVE_COLLECTION);
                            u.button("picture", tr::POSTER);
                            u.button("background", tr::BACKDROP);
                            if self.text("location") == "local" {
                                u.button("locate", tr::LOCATE)
                            }
                            u.button("confirm-remove", tr::REMOVE_LIBRARY);
                        }
                        "correct" => {
                            u.input(
                                "title",
                                tr::MOVIE_TITLE,
                                if i.series.is_empty() {
                                    &i.title
                                } else {
                                    &i.series
                                },
                            );
                            u.primary("candidates", tr::SEARCH_TMDB);
                            u.input(
                                "tmdb-id",
                                &["TMDB ID"; 9],
                                &i.tmdb.map(|n| n.to_string()).unwrap_or_default(),
                            );
                            u.button("match-id", tr::MOVIE_ID);
                            u.button("series-id", tr::TV_ID);
                        }
                        "edit" => {
                            u.input("title", tr::EDIT_TITLE, &i.title);
                            u.out.components.push(Component::TextArea {
                                id: "summary".into(),
                                label: u.t(tr::OVERVIEW).into(),
                                value: i.description.clone(),
                            });
                            u.input("series", tr::SERIES, &i.series);
                            u.input(
                                "season",
                                tr::SEASON_HINT,
                                &i.season.map(|s| s.to_string()).unwrap_or_default(),
                            );
                            u.input(
                                "episode",
                                tr::EPISODE,
                                &i.episode.map(|s| s.to_string()).unwrap_or_default(),
                            );
                            u.submit("save", tr::SAVE_DETAILS);
                        }
                        "skip" => {
                            u.input("intro", tr::INTRO_END, self.text("intro"));
                            u.input("end", tr::CREDITS_START, self.text("end"));
                            u.submit("save-skip", tr::APPLY_SERIES);
                        }
                        _ => (),
                    }
                }
            }
        }
    }
}
