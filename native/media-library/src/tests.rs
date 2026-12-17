use super::*;
use openplayer_plugin_sdk::{MediaListItem, PluginManifest, ToolRequest};
use serde_json::{Value, json};

fn manifest() -> PluginManifest {
    PluginManifest::from_json(include_bytes!("../manifest.json")).unwrap()
}

fn event(req: &mut ViewRequest, event: ViewEvent) -> ViewResponse {
    req.event = event;
    let response = render(req.clone());
    let manifest = manifest();
    response.validate(req, &manifest.permissions).unwrap();
    if let ViewEvent::Tool { request } = &req.event {
        let tool = manifest.validate_request(request).unwrap();
        tool.validate_result(response.result.as_ref().unwrap())
            .unwrap();
    }
    if let Some(data) = &response.save {
        req.preference = Some(data.clone());
    }
    req.state = response.state.clone();
    req.fields.clear();
    response
}
fn click(req: &mut ViewRequest, id: &str) -> ViewResponse {
    event(req, ViewEvent::Click { id: id.into() })
}
fn tool(req: &mut ViewRequest, id: &str, input: Value) -> ViewResponse {
    event(
        req,
        ViewEvent::Tool {
            request: ToolRequest {
                tool: id.into(),
                input,
            },
        },
    )
}
fn batch(start: u32, end: u32) -> ViewEvent {
    let items = (start..end)
        .map(|i| MediaListItem {
            id: format!("m{i}"),
            name: if i == 14 {
                "Course lesson 15.mp4".into()
            } else {
                format!("Pilot S01E{i:02} Secret.mkv")
            },
            position_ms: if i == 1 { 5000 } else { 0 },
            duration_ms: 10000,
        })
        .collect();
    ViewEvent::Completed {
        text: serde_json::to_string(&MediaList { total: 15, items }).unwrap(),
    }
}
fn page(r: &ViewResponse) -> &NativePage {
    r.components
        .iter()
        .find_map(|c| {
            if let Component::Page { page } = c {
                Some(page)
            } else {
                None
            }
        })
        .unwrap()
}

#[test]
fn checkpoints_scan_and_hides_spoilers_across_restarts() {
    let mut req = ViewRequest {
        action: "open".into(),
        chinese: true,
        ..Default::default()
    };
    let browser = ViewEvent::BrowserOpen {
        path: "D:\\Shows".into(),
        folder: true,
    };
    event(&mut req, browser.clone());
    assert!(matches!(
        click(&mut req, "preview").command,
        Some(ViewCommand::ListMedia {
            offset: 0,
            limit: 1,
            ..
        })
    ));
    let detail = event(&mut req, batch(0, 1));
    assert!(
        !serde_json::to_string(&detail.components)
            .unwrap()
            .contains("Secret")
    );
    req.state.clear();
    event(&mut req, browser);
    assert!(matches!(
        click(&mut req, "continue").command,
        Some(ViewCommand::ListMedia {
            offset: 1,
            limit: 64,
            ..
        })
    ));
    let response = event(&mut req, batch(1, 15));
    let grid = page(&response);
    assert_eq!(grid.items.len(), WINDOW);
    assert_eq!(grid.items[0].image.as_deref(), Some("m0"));
    assert_eq!(page(&click(&mut req, "next")).items.len(), 3);
    assert!(matches!(
        page(&click(&mut req, "layout")).layout,
        PageLayout::List {}
    ));
    req.fields.insert("season".into(), "1".into());
    assert_eq!(page(&click(&mut req, "search")).total, 14);
    assert_eq!(page(&click(&mut req, "resume")).total, 1);
    click(&mut req, "item-1");
    assert!(matches!(click(&mut req,"play").command,Some(ViewCommand::PlayMedia{id}) if id=="m1"));
    assert!(!req.preference.as_ref().unwrap().contains("Shows"));
}

#[test]
fn tools_scan_annotate_search_and_play_without_overwriting_manual_edits() {
    let mut req = ViewRequest {
        action: "open".into(),
        ..Default::default()
    };
    let scan = tool(
        &mut req,
        "scan",
        json!({"folder":"D:\\Shows","offset":0,"limit":15}),
    );
    assert!(matches!(scan.result, Some(ToolResult::Accepted)));
    assert!(matches!(
        scan.command,
        Some(ViewCommand::ListMedia { limit: 15, .. })
    ));
    event(&mut req, batch(0, 15));
    let edit = json!({"id":"m0","title":"Reveal","summary":"Spoiler"});
    let saved = tool(&mut req, "annotate", edit.clone());
    assert!(saved.save.is_some());
    let found = tool(
        &mut req,
        "search",
        json!({"query":"","offset":0,"season":1}),
    );
    let Some(ToolResult::Succeeded { output }) = found.result else {
        panic!()
    };
    assert_eq!(output["total"], 14);
    assert_eq!(output["items"][0]["summarized"], true);
    assert!(!output.to_string().contains("Reveal"));
    assert!(
        matches!(tool(&mut req,"play",json!({"id":"m0"})).command,Some(ViewCommand::PlayMedia{id}) if id=="m0")
    );
    assert!(matches!(
        tool(&mut req, "play", json!({"id":"m99"})).result,
        Some(ToolResult::Failed { .. })
    ));
    click(&mut req, "item-0");
    click(&mut req, "show");
    req.fields.insert("title".into(), "My title".into());
    req.fields.insert("summary".into(), "My notes".into());
    click(&mut req, "save");
    assert!(matches!(
        tool(&mut req, "annotate", edit).result,
        Some(ToolResult::Failed { .. })
    ));
    let mut lib = load(&req).unwrap();
    assert!(lib.items[14].visible());
    assert_eq!(lib.items[0].title, "My title");
    if let ViewEvent::Completed { text } = batch(0, 1) {
        lib.merge("D:\\Shows", 0, serde_json::from_str(&text).unwrap())
            .unwrap();
        assert_eq!(lib.items[0].summary, "My notes");
        assert_eq!(lib.items.len(), 15);
    }
}

#[test]
fn corrupt_storage_or_cancelled_scan_never_replaces_saved_data() {
    let mut req = ViewRequest {
        preference: Some("{invalid".into()),
        ..Default::default()
    };
    assert!(event(&mut req, ViewEvent::Open).save.is_none());
    assert!(
        tool(
            &mut req,
            "scan",
            json!({"folder":"D:\\Shows","offset":0,"limit":1})
        )
        .command
        .is_none()
    );
    req.preference = None;
    tool(
        &mut req,
        "scan",
        json!({"folder":"D:\\Shows","offset":0,"limit":1}),
    );
    event(&mut req, ViewEvent::Cancelled);
    event(&mut req, batch(0, 1));
    assert!(req.preference.is_none());
}
