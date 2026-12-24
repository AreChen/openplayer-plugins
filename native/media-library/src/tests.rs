use super::*;
use openplayer_plugin_sdk::{Permission, PluginManifest};

fn grants() -> Vec<Permission> {
    serde_json::from_str::<PluginManifest>(include_str!("../manifest.json"))
        .unwrap()
        .permissions
}

fn sample() -> Page {
    let movie = Item {
        id: "m123".into(),
        title: "无名之城".into(),
        category: "movie".into(),
        image: "m123".into(),
        group: "g123".into(),
        season: Some(1),
        duration: 3800,
        position: 1900,
        ..Default::default()
    };
    let source = Item {
        id: "s123".into(),
        title: "Home".into(),
        original: "jellyfin".into(),
        folder: true,
        ..Default::default()
    };
    Page {
        total: 1,
        items: vec![movie.clone()],
        feature: Some(movie.clone()),
        seasons: vec![0, 1],
        sources: vec![source],
        shelves: vec![("New".into(), vec![movie])],
        ..Default::default()
    }
}
fn page_for(mut state: State, page: Page) -> ViewResponse {
    state.pending = true;
    let req = ViewRequest {
        state: serde_json::to_string(&state).unwrap(),
        event: ViewEvent::Completed {
            text: serde_json::to_string(&page).unwrap(),
        },
        action: "open".into(),
        chinese: true,
        ..Default::default()
    };
    let permissions = grants();
    let out = render(req.clone());
    out.validate(&req, &permissions)
        .unwrap_or_else(|e| panic!("{} {:?}: {e}", state.pane, state.query.section));
    for locale in [
        "en-US", "zh-CN", "zh-Hant", "ja-JP", "ko-KR", "es-ES", "pt-BR", "fr-FR", "de-DE",
    ] {
        let localized = ViewRequest {
            locale: Some(locale.into()),
            ..req.clone()
        };
        let reply = render(localized.clone());
        reply
            .validate(&localized, &permissions)
            .unwrap_or_else(|e| panic!("{locale} {} {:?}: {e}", state.pane, state.query.section));
        assert_eq!(reply.state, out.state);
        assert_eq!(reply.components.len(), out.components.len());
    }
    assert!(!out.components.is_empty());
    out
}
#[test]
fn every_panel_uses_the_bounded_host_contract() {
    for section in [
        Section::Home,
        Section::Browse,
        Section::Continue,
        Section::Favorites,
        Section::Collections,
        Section::Sources,
        Section::Episodes,
        Section::Detail,
        Section::Remote,
        Section::Settings,
        Section::Tasks,
        Section::Maintenance,
        Section::Unmatched,
    ] {
        page_for(
            State {
                query: State::query(section),
                ..Default::default()
            },
            sample(),
        );
    }
    for pane in [
        "local",
        "source",
        "confirm-source",
        "confirm-remove",
        "backup",
        "sections",
        "organize",
        "confirm-delete",
        "results",
        "tmdb",
        "connect",
        "discovery",
        "about",
        "manage",
        "correct",
        "edit",
        "skip",
    ] {
        page_for(
            State {
                query: State::query(Section::Detail),
                pane: pane.into(),
                selected: "s123".into(),
                protocol: "jellyfin".into(),
                ..Default::default()
            },
            sample(),
        );
    }
    page_for(State::default(), Page::default());
}

#[test]
fn language_change_reads_the_same_record_and_preserves_the_form_scope() {
    let mut state = State {
        query: State::query(Section::Detail),
        pane: "edit".into(),
        ..Default::default()
    };
    state.query.item = "m123".into();
    let mut request = ViewRequest {
        action: "open".into(),
        event: ViewEvent::LanguageChanged,
        state: serde_json::to_string(&state).unwrap(),
        fields: BTreeMap::from([("title".into(), "Unsaved".into())]),
        ..Default::default()
    };
    let mut scope = None;
    for (locale, overview) in [
        ("en-US", "Overview"),
        ("zh-CN", "简介"),
        ("zh-Hant", "簡介"),
        ("ja-JP", "概要"),
        ("ko-KR", "개요"),
        ("es-ES", "Sinopsis"),
        ("pt-BR", "Sinopse"),
        ("fr-FR", "Résumé"),
        ("de-DE", "Übersicht"),
    ] {
        request.locale = Some(locale.into());
        let read = render(request.clone());
        read.validate(&request, &grants()).unwrap();
        assert!(
            matches!(read.command, Some(ViewCommand::Catalog { request })
            if request.action == Action::Read && request.query.item == "m123")
        );
        let done = ViewRequest {
            event: ViewEvent::Completed {
                text: serde_json::to_string(&sample()).unwrap(),
            },
            state: read.state,
            ..request.clone()
        };
        let page = render(done.clone());
        page.validate(&done, &grants()).unwrap();
        let id = page
            .components
            .iter()
            .find_map(|c| match c {
                Component::FormScope { id } => Some(id),
                _ => None,
            })
            .unwrap();
        assert_eq!(scope.get_or_insert_with(|| id.clone()), id);
        assert!(page.components.iter().any(|c|
            matches!(c, Component::TextArea { id, label, .. } if id == "summary" && label == overview)));
        assert!(page.components.iter().any(|c|
            matches!(c, Component::Input { id, value, .. } if id == "title" && value == "无名之城")));
        request.state = page.state;
    }
}

#[test]
fn open_does_not_import_a_previous_snapshot() {
    let req = ViewRequest {
        action: "open".into(),
        preference: Some("obsolete".into()),
        event: ViewEvent::Open,
        ..Default::default()
    };
    let out = render(req.clone());
    out.validate(&req, &grants()).unwrap();
    assert!(
        matches!(out.command,Some(ViewCommand::Catalog{request}) if request.action==Action::Read && request.query.section==Section::Home)
    );
    assert!(!out.state.contains("obsolete"));
}
#[test]
fn card_scroll_keys_follow_content_not_row_numbers() {
    let shelf = |mut page: Page| {
        let movie = page.items[0].clone();
        page.shelves.push(("最近添加".into(), vec![movie]));
        page_for(
            State {
                query: State::query(Section::Home),
                ..Default::default()
            },
            page,
        )
        .components
        .into_iter()
        .find_map(|c| match c {
            Component::Shelf { id, title, .. } if title == "最近添加" => Some(id),
            _ => None,
        })
        .unwrap()
    };
    let mut home = sample();
    home.shelves.clear();
    let first = shelf(home.clone());
    home.shelves.push(("继续观看".into(), home.items.clone()));
    assert_eq!(shelf(home), first);

    let key = |query| {
        page_for(
            State {
                query,
                ..Default::default()
            },
            sample(),
        )
        .components
        .into_iter()
        .find_map(|c| match c {
            Component::Page { page } => Some(page.page),
            _ => None,
        })
        .unwrap()
    };
    let mut query = State::query(Section::Browse);
    let initial = key(query.clone());
    query.text = "私有查询".into();
    let search = key(query.clone());
    assert_ne!(search, initial);
    assert!(!search.contains(&query.text));
    assert_eq!(search, key(query.clone()));
    query.order = "year".into();
    let sorted = key(query.clone());
    assert_ne!(search, sorted);
    query.season = Some(0);
    assert_ne!(sorted, key(query));
}

#[test]
fn back_keeps_query_and_offset_and_play_uses_opaque_id() {
    let mut s = State {
        query: Query {
            offset: 36,
            text: "test".into(),
            ..State::query(Section::Browse)
        },
        ..Default::default()
    };
    let fields = BTreeMap::new();
    s.click("open.g100", &fields).unwrap();
    s.click("season.s0", &fields).unwrap();
    assert_eq!(s.query.season, Some(0));
    s.click("open.m123", &fields).unwrap();
    assert_eq!(
        s.click("play", &fields).unwrap(),
        Action::Play {
            id: "m123".into(),
            restart: false
        }
    );
    s.back();
    s.back();
    assert_eq!(s.query.offset, 36);
    assert_eq!(s.query.text, "test");
}
#[test]
fn remote_navigation_keeps_its_parent_and_excludes_secret() {
    let mut p = sample();
    p.options.insert("remoteSource".into(), "s123".into());
    let out = page_for(
        State {
            pane: "connect".into(),
            ..Default::default()
        },
        p.clone(),
    );
    let mut s: State = serde_json::from_str(&out.state).unwrap();
    assert_eq!(s.query.source, "s123");
    s.click("folder.r101", &BTreeMap::new()).unwrap();
    let out = page_for(s, p);
    let s: State = serde_json::from_str(&out.state).unwrap();
    assert_eq!(s.query.group, "r101");
    assert!(!out.state.contains("catalog-secret"));
}

#[test]
fn hidden_episode_keeps_the_host_selected_show_art() {
    let mut page = sample();
    let feature = page.feature.as_mut().unwrap();
    feature.hidden = true;
    feature.backdrop = "bsm123".into();
    let out = page_for(
        State {
            query: State::query(Section::Detail),
            ..Default::default()
        },
        page,
    );
    assert!(out.components.iter().any(
        |c| matches!(c,Component::Spotlight{item,..} if item.image.as_deref()==Some("bsm123"))
    ));
    assert!(
        out.components
            .iter()
            .any(|c| matches!(c,Component::Button{id,..} if id=="reveal"))
    );
}

#[test]
fn source_list_groups_imports_under_their_server() {
    let mut page = sample();
    page.sources.push(Item {
        id: "s456".into(),
        group: "s123".into(),
        title: "Home".into(),
        ..Default::default()
    });
    let page_state = || State {
        query: State::query(Section::Sources),
        ..Default::default()
    };
    let sources = page_for(page_state(), page.clone());
    assert_eq!(
        sources
            .components
            .iter()
            .filter(|c| matches!(c, Component::Row { .. }))
            .count(),
        1
    );
    let server = page_for(
        State {
            selected: "s123".into(),
            pane: "source".into(),
            ..page_state()
        },
        page,
    );
    assert!(
        server
            .components
            .iter()
            .any(|c| matches!(c,Component::Row{id,..} if id=="filter.s456"))
    );
    assert!(
        server
            .components
            .iter()
            .any(|c| matches!(c,Component::Button{id,..} if id=="source.s456"))
    );
}

#[test]
fn home_search_and_field_errors_survive_round_trips() {
    let home = page_for(State::default(), sample());
    assert!(
        home.components
            .iter()
            .any(|c| matches!(c,Component::Search{submit,..} if submit=="search"))
    );
    let mut state = State::default();
    state
        .click(
            "search",
            &BTreeMap::from([("query".into(), " lbxx ".into())]),
        )
        .unwrap();
    assert_eq!(state.query.section, Section::Browse);
    assert_eq!(state.query.text, "lbxx");
    state.back();
    assert_eq!(state.query.section, Section::Home);
    let request = ViewRequest {
        event: ViewEvent::Click { id: "save".into() },
        fields: BTreeMap::from([
            ("season".into(), "A".into()),
            ("summary".into(), "First\nSecond".into()),
        ]),
        ..Default::default()
    };
    let reply = render(request.clone());
    reply.validate(&request, &grants()).unwrap();
    assert!(
        matches!(reply.components.as_slice(),[Component::FieldError{field,..}] if field=="season")
    );
    assert!(reply.command.is_none());
    let mut page = sample();
    page.feature.as_mut().unwrap().description = "First\nSecond".into();
    let edit = page_for(
        State {
            pane: "edit".into(),
            ..Default::default()
        },
        page,
    );
    assert!(
        edit.components
            .iter()
            .any(|c| matches!(c,Component::TextArea{value,..} if value=="First\nSecond"))
    );
    assert!(
        edit.components
            .iter()
            .any(|c| matches!(c,Component::ActionBar{items} if items[0].id=="save"))
    );
}
