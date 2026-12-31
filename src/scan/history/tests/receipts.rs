use crate::scan::host::{read_regular, with_receipt_probe};
use std::fs;

#[test]
fn receipt_stability_reopens_a_replaced_receipt() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("receipt.json");
    fs::write(&path, b"old receipt").unwrap();
    let replacement = fixture.path().join("replacement");
    fs::write(&replacement, b"new receipt").unwrap();
    let mut replaced = false;

    let read = with_receipt_probe(
        move |path| {
            if !replaced {
                fs::rename(&replacement, path).unwrap();
                replaced = true;
            }
        },
        || read_regular(&path, 32).ok(),
    );

    assert_eq!(
        read.as_deref(),
        Some(b"new receipt".as_slice()),
        "a witnessed replacement requires reopening the receipt",
    );
}
