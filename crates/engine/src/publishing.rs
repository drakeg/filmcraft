//! Sequence-specific publishing metadata, stored in the existing project metadata map.
use crate::{EngineError, Result, Session, commands::bad};
use serde_json::{Value, json};

pub(crate) const FIELDS: [&str; 4] = ["Publishing Title", "Publishing Description", "Publishing Tags", "Publishing Visibility"];

pub(crate) fn export(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "file.exportPublishingMetadata";
    let path = p.get("path").and_then(Value::as_str).filter(|v| !v.trim().is_empty() && !v.contains('\0')).ok_or_else(|| bad(CMD, "need a non-empty path"))?;
    let item = s.state.active_sequence.and_then(|id| s.project.item(id)).ok_or(EngineError::NoSequence)?;
    let value = |key: &str| item.metadata.get(key).map_or("", String::as_str);
    let title = value(FIELDS[0]).trim();
    let description = value(FIELDS[1]);
    let tags = value(FIELDS[2]);
    let visibility = value(FIELDS[3]).trim();
    if title.is_empty() || title.chars().count() > 100 || title.chars().any(char::is_control) {
        return Err(bad(CMD, "publishing title must be 1–100 characters on one line"));
    }
    if description.chars().count() > 5000 || tags.len() > 4096 {
        return Err(bad(CMD, "publishing description or tags exceed size limits"));
    }
    if !matches!(visibility, "" | "private" | "unlisted" | "public") {
        return Err(bad(CMD, "visibility must be private, unlisted or public"));
    }
    let tags: Vec<_> = tags.split(',').map(str::trim).filter(|v| !v.is_empty()).collect();
    let metadata =
        json!({"schemaVersion":1,"title":title,"description":description,"tags":tags,"visibility":if visibility.is_empty(){"private"}else{visibility}});
    let bytes = serde_json::to_vec_pretty(&metadata).map_err(|e| bad(CMD, e.to_string()))?;
    s.services.write_file(path, &bytes).map_err(|e| EngineError::Other(format!("{path}: {e}")))?;
    Ok(json!({"path":path,"bytes":bytes.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_publishing_metadata_is_editable_and_export_is_read_only() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name":"Episode"})).unwrap();
        let id = s.state.active_sequence.unwrap();
        let fields = crate::panels::metadata_fields(&s.project, id);
        assert!(FIELDS.iter().all(|key| fields.iter().any(|f| f.name == *key && f.editable)));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("publishing.json");
        let cmd = "file.exportPublishingMetadata";
        assert!(s.execute(cmd, json!({"path":path})).is_err());
        assert!(!path.exists());
        s.execute(
            "metadata.set",
            json!({"item":id.0,"fields":{"Publishing Title":"RV tour","Publishing Description":"First line\nSecond line","Publishing Tags":"RV, travel"}}),
        )
        .unwrap();
        let before = s.project.clone();
        let undo = s.history.undo.len();
        s.execute(cmd, json!({"path":path})).unwrap();
        let exported: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(exported["title"], "RV tour");
        assert_eq!(exported["tags"], json!(["RV", "travel"]));
        assert_eq!(exported["visibility"], "private");
        assert_eq!(*s.project, *before);
        assert_eq!(s.history.undo.len(), undo);
    }
}
