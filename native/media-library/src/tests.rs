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
    let out = render(req.clone());
    out.validate(&req, &grants())
        .unwrap_or_else(|e| panic!("{} {:?}: {e}", state.pane, state.query.section));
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
