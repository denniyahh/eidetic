use crate::scan::Budget;
use crate::scan::CoverageReason;
use crate::scan::host::{
    FileIssue, ReceiptAllowance, read_receipt, read_receipt_until, with_receipt_probe,
};
use proptest::prelude::*;
use std::cell::Cell;
use std::fs;
use std::os::unix::fs::symlink;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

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
        || read_receipt(&path, &budget(), 32, &mut ReceiptAllowance::new(64)).ok(),
    );

    assert_eq!(
        read.as_deref(),
        Some(b"new receipt".as_slice()),
        "a witnessed replacement requires reopening the receipt",
    );
}

fn budget() -> Budget {
    Budget::start(Duration::from_secs(5))
}

#[test]
fn once_at_the_exact_limit() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("receipt.json");
    fs::write(&path, b"12345678").unwrap();
    let count = Rc::new(Cell::new(0));
    let seen = Rc::clone(&count);
    let mut allowance = ReceiptAllowance::new(8);
    let (initial, exhausted) = with_receipt_probe(
        move |_| seen.set(seen.get() + 1),
        || {
            let budget = budget();
            (
                read_receipt(&path, &budget, 8, &mut allowance),
                read_receipt(&path, &budget, 8, &mut allowance),
            )
        },
    );
    assert_eq!(initial.unwrap(), b"12345678");
    assert_eq!(
        exhausted,
        Err(FileIssue::Budget(CoverageReason::LimitReached))
    );
    assert_eq!(count.get(), 1);
}

#[test]
fn same_length_edit_gets_at_most_one_retry() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("receipt.json");
    fs::write(&path, b"aaa").unwrap();
    let count = Rc::new(Cell::new(0_u64));
    let seen = Rc::clone(&count);
    let result = with_receipt_probe(
        move |path| {
            let attempt = seen.get() + 1;
            seen.set(attempt);
            fs::write(path, if attempt == 1 { b"bbb" } else { b"ccc" }).unwrap();
            fs::File::options()
                .write(true)
                .open(path)
                .unwrap()
                .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(attempt))
                .unwrap();
        },
        || read_receipt(&path, &budget(), 8, &mut ReceiptAllowance::new(16)),
    );
    assert_eq!(result, Err(FileIssue::Unstable));
    assert_eq!(count.get(), 2, "the attempt cap prevents a third read");
}

#[test]
fn elapsed_deadline_prevents_retry() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("receipt.json");
    fs::write(&path, b"old").unwrap();
    let count = Rc::new(Cell::new(0));
    let seen = Rc::clone(&count);
    let result = with_receipt_probe(
        move |path| {
            let bytes = if seen.get() == 0 {
                b"updated".as_slice()
            } else {
                b"again".as_slice()
            };
            fs::write(path, bytes).unwrap();
            seen.set(seen.get() + 1);
        },
        || {
            read_receipt_until(&path, 8, &mut ReceiptAllowance::new(16), || {
                if count.get() == 0 {
                    Ok(())
                } else {
                    Err(CoverageReason::TimedOut)
                }
            })
        },
    );
    assert_eq!(result, Err(FileIssue::Unstable));
    assert_eq!(count.get(), 1, "the retry shares the expired deadline");
    assert_eq!(
        read_receipt(
            &path,
            &Budget::start(Duration::ZERO),
            8,
            &mut ReceiptAllowance::new(16)
        ),
        Err(FileIssue::Budget(CoverageReason::TimedOut)),
    );
}

#[test]
fn rejects_oversized_missing_and_nonregular_files() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("receipt.json");
    let budget = budget();
    let read =
        |path: &std::path::Path| read_receipt(path, &budget, 8, &mut ReceiptAllowance::new(16));
    assert_eq!(read(&path), Err(FileIssue::Missing));
    fs::write(&path, b"123456789").unwrap();
    assert_eq!(read(&path), Err(FileIssue::TooLarge));
    assert_eq!(read(fixture.path()), Err(FileIssue::NotRegular));
    let link = fixture.path().join("linked");
    symlink(&path, &link).unwrap();
    assert_eq!(read(&link), Err(FileIssue::NotRegular));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn retry_respects_aggregate_bytes(first in 1..16usize, second in 1..16usize, exact in any::<bool>()) {
        let fixture = tempfile::tempdir().unwrap();
        let path = fixture.path().join("receipt.json");
        fs::write(&path, vec![b'a'; first]).unwrap();
        let replacement = fixture.path().join("replacement");
        fs::write(&replacement, vec![b'b'; second]).unwrap();
        let count = Rc::new(Cell::new(0));
        let seen = Rc::clone(&count);
        let aggregate = first + second - usize::from(!exact);
        let result = with_receipt_probe(
            move |path| {
                if seen.get() == 0 {
                    fs::rename(&replacement, path).unwrap();
                }
                seen.set(seen.get() + 1);
            },
            || read_receipt(&path, &budget(), 16, &mut ReceiptAllowance::new(aggregate as u64)),
        );
        if exact {
            prop_assert_eq!(result.unwrap(), vec![b'b'; second]);
            prop_assert_eq!(count.get(), 2);
        } else {
            prop_assert_eq!(result, Err(FileIssue::Unstable));
            prop_assert_eq!(count.get(), 1, "an extra byte would require another read");
        }
    }
}
