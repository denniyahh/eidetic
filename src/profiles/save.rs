use super::edit::ProposedEdit;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const INVALID_TOKEN: &str = "profiles.edit.invalid-confirmation";
const STALE: &str = "profiles.edit.stale-review";
const OCCUPIED: &str = "profiles.edit.destination-occupied";
const INVALID_DESTINATION: &str = "profiles.edit.invalid-destination";

fn fresh_path(path: &Path) -> Result<PathBuf, &'static str> {
    let name = path.file_name().ok_or(INVALID_DESTINATION)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    for ancestor in parent.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        let metadata = fs::symlink_metadata(ancestor).map_err(|_| INVALID_DESTINATION)?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(INVALID_DESTINATION);
        }
    }
    let destination = fs::canonicalize(parent)
        .map_err(|_| INVALID_DESTINATION)?
        .join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => Err(OCCUPIED),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(destination),
        Err(_) => Err(INVALID_DESTINATION),
    }
}

pub(super) fn confirm(
    destination: &Path,
    token: &str,
    reload: impl Fn() -> Result<ProposedEdit, &'static str>,
) -> Result<ProposedEdit, &'static str> {
    let digest = token.strip_prefix("v1-").ok_or(INVALID_TOKEN)?;
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(INVALID_TOKEN);
    }
    let proposal = reload()?;
    if token != proposal.preview.review_token {
        return Err(STALE);
    }
    fresh_path(destination)?;
    Ok(proposal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::edit::{EditOperation, EditRequest};
    use crate::profiles::prepare_edit;
    use serde_json::json;

    const INPUT: &[u8] = br#"{"profiles":[
        {"profile_id":"base","revision_id":"r1","entries":[{"key":"compiler","op":"set","value":"clang"}]},
        {"profile_id":"leaf","revision_id":"r1","entries":[{"key":"keep","op":"omit"}]}
    ]}"#;

    fn request(mapping: Option<&Path>) -> EditRequest<'_> {
        EditRequest {
            operation: EditOperation::Copy,
            from: Some("revision:base/r1"),
            mapping,
            key: "compiler",
            profile: "leaf",
            revision: "r1",
            new_revision: "next",
        }
    }

    #[test]
    fn edit_publication_boundaries() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let input = root.join("input.json");
        let destination = root.join("new.json");
        fs::write(&input, INPUT).unwrap();
        let request = request(None);
        let reload = || prepare_edit(&input, &request, &|_| true);
        let reviewed = reload().unwrap();
        let token = &reviewed.preview.review_token;
        confirm(&destination, token, reload).unwrap();
        assert_eq!(
            fs::read(&destination).expect("confirmed edit must install the destination"),
            reviewed.bytes
        );
        assert_eq!(fs::read(input).unwrap(), INPUT);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn edit_confirm_binds_complete_mapping() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.json");
        let mapping = directory.path().join("mapping.json");
        let destination = directory.path().join("new.json");
        fs::write(&input, INPUT).unwrap();
        let mapped_request = request(Some(&mapping));
        let sanitizer = crate::sanitizer::Sanitizer::new();
        let safe =
            |value: &str| super::super::screen_profile_token(&sanitizer, value, "profiles/edit");
        let reload = || prepare_edit(&input, &mapped_request, &safe);

        let empty = json!({"schema_revision":1});
        fs::write(&mapping, empty.to_string()).unwrap();
        let unmapped = prepare_edit(&input, &request(None), &safe).unwrap();
        assert_ne!(
            reload().unwrap().preview.review_token,
            unmapped.preview.review_token
        );

        let observed = json!({"target":"this-machine","collector":"rustup","scope":"user",
            "class":"language-runtimes","name":"stable","slot":null,"field":"versions"});
        let field = json!({"capture_id":"a".repeat(24),"target":{"kind":"local-unassigned"},
            "revision":{"profile_id":"base","revision_id":"r1"},"key":"unrelated","observed":observed});
        let mapping_value = json!({"schema_revision":1,"fields":[field]});
        fs::write(&mapping, mapping_value.to_string()).unwrap();
        let original = reload().unwrap();
        let token = &original.preview.review_token;
        let mut changed = mapping_value.clone();
        changed["fields"][0]["key"] = json!("other");
        fs::write(&mapping, changed.to_string()).unwrap();
        assert_eq!(reload().unwrap().bytes, original.bytes);
        assert_eq!(confirm(&destination, token, reload).err(), Some(STALE));
        assert!(!destination.exists());
        fs::write(&mapping, mapping_value.to_string()).unwrap();
        assert_eq!(
            confirm(&destination, token, reload).unwrap().bytes,
            original.bytes
        );

        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        assert!(safe("stable") && !safe(&marker));
        changed["fields"][0]["observed"]["name"] = json!(marker);
        fs::write(&mapping, changed.to_string()).unwrap();
        assert!(fs::read_to_string(&mapping).unwrap().contains(&marker));
        assert!(reload().is_err());
    }
}
