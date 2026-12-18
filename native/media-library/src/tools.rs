//! The host validates the closed manifest schema before invoking the guest.
//! Convert only declared fields into typed requests. No connection or file I/O.
use openplayer_plugin_sdk::{
    CatalogAction as Action, CatalogQuery, CatalogRequest, Section, ToolRequest,
};
use serde_json::Value;

fn required(value: &Value, field: &str) -> Result<String, String> {
    value[field]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("Missing {field}"))
}

fn number(value: &Value, field: &str) -> Result<Option<u32>, String> {
    value
        .get(field)
        .map(|n| {
            n.as_u64()
                .and_then(|n| n.try_into().ok())
                .ok_or_else(|| format!("Invalid {field}"))
        })
        .transpose()
}

fn absolute_folder(folder: &str) -> bool {
    let chars = folder.as_bytes();
    (folder.starts_with('/')
        || folder.starts_with(r"\\")
        || (chars.len() >= 3
            && chars[0].is_ascii_alphabetic()
            && chars[1] == b':'
            && matches!(chars[2], b'\\' | b'/')))
        && !folder.split(['/', '\\']).any(|s| s == "..")
        && !folder.chars().any(char::is_control)
}

pub(super) fn request(req: &ToolRequest) -> Result<CatalogRequest, String> {
    let value = &req.input;
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let flag = |key: &str| value[key].as_bool().unwrap_or(false);
    let id = || required(value, "id");
    let scan = req.tool == "scan";
    let mut query = CatalogQuery {
        section: Section::Browse,
        source: text("source"),
        order: "flat".into(),
        offset: if scan {
            0
        } else {
            number(value, "offset")?.unwrap_or(0)
        },
        limit: if scan {
            1
        } else {
            number(value, "limit")?.unwrap_or(20).clamp(1, 20) as u16
        },
        ..Default::default()
    };
    if matches!(
        req.tool.as_str(),
        "list" | "search" | "episodes" | "unmatched"
    ) {
        query.season = number(value, "season")?;
    }
    let action = match req.tool.as_str() {
        "scan" => {
            let folder = required(value, "folder")?;
            if !absolute_folder(&folder) {
                return Err("Use an approved absolute folder".into());
            }
            Action::Scan {
                folder,
                label: text("label"),
                category: text("category"),
                recursive: true,
            }
        }
        "sources" => {
            query.section = Section::Sources;
            Action::Read
        }
        "remote" => {
            query.section = Section::Remote;
            query.source = required(value, "source")?;
            query.group = text("parent");
            Action::Read
        }
        "create" => Action::ImportRemote {
            source: required(value, "source")?,
            parent: text("parent"),
            label: required(value, "label")?,
            category: text("category"),
        },
        "refresh" => Action::Refresh {
            id: required(value, "source")?,
        },
        "search" => {
            query.text = text("query");
            Action::Read
        }
        "list" => {
            query.category = text("category");
            query.section = match text("section").as_str() {
                "" | "browse" => Section::Browse,
                "continue" => Section::Continue,
                "favorites" => Section::Favorites,
                "maintenance" => Section::Maintenance,
                "collection" => {
                    query.group = required(value, "group")?;
                    Section::Collections
                }
                _ => return Err("Invalid list section".into()),
            };
            Action::Read
        }
        "episodes" => {
            query.section = Section::Episodes;
            query.group = required(value, "group")?;
            query.order = "episode".into();
            Action::Read
        }
        "collections" => {
            query.section = Section::Collections;
            Action::Read
        }
        "unmatched" => {
            query.section = Section::Unmatched;
            Action::Read
        }
        "details" => {
            query.section = Section::Detail;
            query.item = id()?;
            Action::Read
        }
        "candidates" => Action::Candidates {
            id: id()?,
            text: text("text"),
        },
        "match" => Action::Match {
            id: id()?,
            tmdb: value["tmdb"]
                .as_u64()
                .filter(|v| *v > 0)
                .ok_or("Invalid TMDB ID")?,
            series: flag("series"),
        },
        "auto" => {
            query.item = text("id");
            Action::AutoMatch {
                source: required(value, "source")?,
            }
        }
        "annotate" | "update" => {
            let title = required(value, "title")?;
            let summary = text("summary");
            let series = text("series");
            if title.len() > 384 || summary.len() > 1800 || series.len() > 256 {
                return Err("Metadata exceeds UTF-8 byte limits".into());
            }
            if req.tool == "annotate" {
                Action::Annotate {
                    id: id()?,
                    title,
                    summary: required(value, "summary")?,
                }
            } else {
                Action::Edit {
                    id: id()?,
                    title,
                    summary,
                    series,
                    season: number(value, "season")?,
                    episode: number(value, "episode")?,
                }
            }
        }
        "collection" => {
            let input = value["items"]
                .as_array()
                .filter(|items| (1..=100).contains(&items.len()))
                .ok_or("Expected 1–100 item IDs")?;
            let items = input
                .iter()
                .map(|id| {
                    id.as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .ok_or("Missing item ID")
                })
                .collect::<Result<Vec<_>, _>>()?;
            Action::Collection {
                name: required(value, "name")?,
                items,
                remove: flag("remove"),
            }
        }
        "progress" => Action::Watched {
            id: id()?,
            value: flag("watched"),
            season: flag("season"),
        },
        "favorite" => Action::Favorite {
            id: id()?,
            value: flag("value"),
        },
        "tasks" => {
            query.section = Section::Tasks;
            Action::Read
        }
        "task" => {
            query.section = Section::Tasks;
            Action::Task {
                id: id()?,
                command: required(value, "command")?,
            }
        }
        "play" => Action::Play {
            id: id()?,
            restart: flag("restart"),
        },
        _ => return Err("Unknown catalog tool".into()),
    };
    Ok(CatalogRequest { query, action })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openplayer_plugin_sdk::{
        PluginManifest, ToolResult, ViewCommand, ViewEvent, ViewRequest, ViewResponse,
    };
    use serde_json::json;

    fn call(name: &str, input: Value) -> Result<CatalogRequest, String> {
        request(&ToolRequest {
            tool: name.into(),
            input,
        })
    }

    #[test]
    fn declared_examples_have_the_necessary_grants() {
        let manifest = PluginManifest::from_json(include_bytes!("../manifest.json")).unwrap();
        assert!(manifest.to_json().unwrap().len() < 64 * 1024);
        for tool in &manifest.tools {
            for example in &tool.examples {
                let req = ToolRequest {
                    tool: tool.id.clone(),
                    input: example.input.clone(),
                };
                let command = request(&req).unwrap();
                let event = ViewRequest {
                    action: tool.action.clone(),
                    event: ViewEvent::Tool { request: req },
                    ..Default::default()
                };
                let response = ViewResponse {
                    command: Some(ViewCommand::Catalog {
                        request: Box::new(command),
                    }),
                    result: Some(ToolResult::Accepted),
                    ..Default::default()
                };
                response
                    .validate(&event, &tool.permissions)
                    .unwrap_or_else(|e| panic!("{} {e}", tool.id));
            }
        }
    }

    #[test]
    fn indexing_is_recursive_and_pages_are_bounded() {
        for folder in ["D:\\Shows", "/vol/shows", r"\\server\library"] {
            let req = call("scan", json!({"folder":folder,"limit":1})).unwrap();
            assert!(matches!(
                req.action,
                Action::Scan {
                    recursive: true,
                    ..
                }
            ));
        }
        for folder in [
            "relative/path",
            "/media/../private",
            "https://example.invalid",
        ] {
            assert!(call("scan", json!({"folder":folder})).is_err());
        }
        let req = call(
            "episodes",
            json!({"group":"g012","offset":10,"season":0,"limit":500}),
        )
        .unwrap();
        assert_eq!(req.query.season, Some(0));
        assert_eq!(req.query.offset, 10);
        assert_eq!(req.query.limit, 20);
        assert_eq!(req.query.group, "g012");
        assert!(!req.query.reveal);
        assert!(call("search", json!({"query":"","offset":-1})).is_err());
        assert!(call("collection", json!({"name":"Set","remove":true,"items":[]})).is_err());
        assert!(call("auto", json!({"source":""})).is_err());
    }
}
