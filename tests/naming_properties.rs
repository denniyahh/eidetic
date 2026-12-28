#[allow(dead_code)]
#[path = "../src/names.rs"]
mod names;

use proptest::prelude::*;
use std::fs;
use std::path::Path;

/// Short contents over two bytes, so that equal and different pairs are both common.
fn content() -> impl Strategy<Value = Option<Vec<u8>>> {
    proptest::option::of(proptest::collection::vec(0u8..2, 0..3))
}

fn put(path: &Path, content: Option<&Vec<u8>>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    if let Some(bytes) = content {
        fs::write(path, bytes).unwrap();
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Whatever exists under the two names, a move loses nothing: it leaves the content
    /// under the new name alone, or refuses a pair that differs and changes neither file.
    #[test]
    fn moving_to_the_new_name_never_loses_content(
        new in content(),
        old in content(),
        sibling in any::<bool>(),
    ) {
        let root = tempfile::tempdir().unwrap();
        let current = root.path().join(names::STATE_FILE);
        let legacy = root.path().join(names::LEGACY_STATE_FILE);
        put(&current, new.as_ref());
        put(&legacy, old.as_ref());
        let other = legacy.with_file_name("other");
        if sibling {
            fs::write(&other, b"kept").unwrap();
        }

        let resolved = names::resolve(&current, &legacy);
        let adopted = names::adopt(&current, &legacy);
        let old_was_absent = old.is_none();
        if new.is_some() && old.is_some() && new != old {
            prop_assert!(resolved.is_err() && adopted.is_err());
            prop_assert_eq!(fs::read(&current).ok(), new);
            prop_assert_eq!(fs::read(&legacy).ok(), old);
        } else {
            let read_from = if new.is_none() && old.is_some() { &legacy } else { &current };
            prop_assert_eq!(resolved.as_ref(), Ok(read_from));
            prop_assert_eq!(adopted, Ok(old.is_some()));
            prop_assert_eq!(fs::read(&current).ok(), new.or(old));
            prop_assert!(!legacy.exists());
            // The old directory goes with its last file.
            prop_assert_eq!(legacy.parent().unwrap().exists(), sibling || old_was_absent);
            prop_assert_eq!(names::adopt(&current, &legacy), Ok(false));
            prop_assert_eq!(names::resolve(&current, &legacy), Ok(current));
        }
        prop_assert_eq!(other.exists(), sibling);
    }
}
