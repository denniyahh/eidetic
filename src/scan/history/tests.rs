use super::{Capture, INVALID, Summary, Target};
use proptest::prelude::*;

fn capture(summary: Summary) -> Capture {
    Capture {
        id: "a".repeat(24),
        sequence: 1,
        target: Target::LocalUnassigned {},
        captured_at: 42,
        representation_version: 2,
        normalization_version: 2,
        digest: "0".repeat(64),
        summary,
    }
}

#[test]
fn stored_catalog_rejects_items_without_observed_coverage() {
    let mut entry = capture(Summary {
        items: 1,
        failed: 1,
        ..Summary::default()
    });
    assert_eq!(entry.validate(), Err(INVALID));
    entry.summary.complete = 1;
    assert!(entry.validate().is_ok());
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn stored_prop_unobserved_catalog_entries_have_no_items_or_withholding(
        items in 1usize..=100,
        failed in 1usize..=3,
        withheld in 1usize..=100,
    ) {
        let mut entry = capture(Summary { items, failed, ..Summary::default() });
        prop_assert_eq!(entry.validate(), Err(INVALID));
        entry.summary.items = 0;
        entry.summary.withheld = withheld;
        prop_assert_eq!(entry.validate(), Err(INVALID));
        entry.summary.withheld = 0;
        prop_assert!(entry.validate().is_ok());
    }
}
