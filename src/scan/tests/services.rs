use crate::records::live::Collector;
use crate::scan::tests::Scan;
use crate::scan::tests::support::{Denied, FakeHost};
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::symlink;
use std::time::Duration;

const MARKER: &str = "private-marker";

/// One row as systemctl writes it.
fn row(unit_file: &str, state: &str, preset: Option<&str>) -> Value {
    json!({"unit_file": unit_file, "state": state, "preset": preset})
}

/// A script that prints JSON text, which holds no single quote.
fn print(text: &str) -> String {
    format!("printf '%s\\n' '{text}'")
}

/// A host whose user manager lists rows.
fn host(rows: &[Value]) -> FakeHost {
    let host = FakeHost::new();
    host.script("bin/systemctl", &print(&json!(rows).to_string()));
    host
}

fn scan(host: &FakeHost) -> Scan {
    host.scan(Collector::UserServices)
}

fn names(scan: &Scan) -> Vec<&str> {
    scan.rows("items")
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

fn state<'a>(scan: &'a Scan, name: &str) -> &'a Value {
    let item = scan.rows("items").iter().find(|item| item["name"] == name);
    &item.unwrap_or_else(|| panic!("{name} is listed\n{}", scan.text))["state"]
}

/// Checks the only coverage row, and that no report shows the marker.
fn assert_coverage(scan: &Scan, status: &str, reasons: &[&str], withheld: usize) {
    let row = scan.coverage();
    assert_eq!(row["status"], status, "{}", scan.text);
    assert_eq!(row["reasons"], json!(reasons), "{}", scan.text);
    assert_eq!(row["withheld"], withheld, "{}", scan.text);
    assert_no_marker(scan);
}

fn assert_no_marker(scan: &Scan) {
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(
            !report.contains(MARKER),
            "the instance name is not reported"
        );
    }
}

#[test]
fn services_withhold_instance_names() {
    let host = host(&[
        row("example-sync@.service", "static", None),
        row("example-sync@private-marker.service", "enabled", None),
    ]);
    let one = scan(&host);
    assert_no_marker(&one);
    assert_eq!(names(&one), ["example-sync@.service"]);
    let item = &one.rows("items")[0];
    assert_eq!(item["class"], "services");
    assert_eq!(item["scope"], "user");
    assert_eq!(
        item["state"],
        json!({
            "kind": "unit",
            "state": {"known": "static"},
            "preset": "unknown",
            "local": "unknown",
            "instances_withheld": true,
        })
    );
    let reasons = ["identifier-withheld", "instance-withheld"];
    assert_coverage(&one, "partial", &reasons, 1);
    let line = "  user-services user services example-sync@.service: \
                state static; preset unknown; definition unknown; instances withheld";
    assert!(one.text.lines().any(|text| text == line), "{}", one.text);
    one.assert_incomplete(true);

    // An instance can hold dots and more signs. Each one is counted and none is shown.
    host.script(
        "bin/systemctl",
        &print(
            &json!([
                row("example-sync@.service", "static", None),
                row("example-sync@private-marker.service", "enabled", None),
                row("example-sync@a.private-marker.service", "enabled", None),
                row("example-sync@a@private-marker.service", "disabled", None),
                row(
                    "example-sync@autostart.private-marker.service",
                    "enabled",
                    None
                ),
            ])
            .to_string(),
        ),
    );
    let more = scan(&host);
    assert_eq!(names(&more), ["example-sync@.service"]);
    assert_coverage(&more, "partial", &reasons, 4);
    assert_eq!(
        one.json["digest"], more.json["digest"],
        "the number of instances is not part of the inventory"
    );
}

#[test]
fn services_instance_without_template() {
    let host = host(&[
        row(
            "example-sync@private-marker.timer",
            "enabled",
            Some("enabled"),
        ),
        row("example-tool.socket", "disabled", Some("enabled")),
    ]);
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-sync@.timer", "example-tool.socket"]);
    let template = state(&scan, "example-sync@.timer");
    assert_eq!(
        template["state"], "unknown",
        "the state of an instance is not the state of its template"
    );
    assert_eq!(template["preset"], "unknown");
    assert_eq!(template["instances_withheld"], true);
    let plain = state(&scan, "example-tool.socket");
    assert_eq!(plain["state"], json!({"known": "disabled"}));
    assert_eq!(plain["preset"], json!({"known": "enabled"}));
    assert_eq!(plain["instances_withheld"], false);
    let reasons = ["identifier-withheld", "instance-withheld"];
    assert_coverage(&scan, "partial", &reasons, 1);
}

#[test]
fn services_autostart_instances_are_kept() {
    let host = host(&[
        row("app-example@.service", "static", None),
        row("app-example@autostart.service", "generated", None),
    ]);
    let scan = scan(&host);
    assert_eq!(
        names(&scan),
        ["app-example@.service", "app-example@autostart.service"]
    );
    let autostart = state(&scan, "app-example@autostart.service");
    assert_eq!(autostart["state"], json!({"known": "generated"}));
    assert_eq!(
        state(&scan, "app-example@.service")["instances_withheld"],
        false
    );
    assert_coverage(&scan, "complete", &[], 0);
}

#[test]
fn services_transient_units_are_dropped() {
    let kept = row("example-tool.service", "enabled", Some("disabled"));
    let without = scan(&host(std::slice::from_ref(&kept)));
    let with = scan(&host(&[
        row("run-1a2b.service", "transient", None),
        kept,
        row("example-run@private-marker.service", "transient", None),
    ]));
    assert_eq!(names(&with), ["example-tool.service"]);
    assert_eq!(
        with.json["digest"], without.json["digest"],
        "transient units do not change the inventory"
    );
    assert_coverage(&with, "complete", &[], 0);
}

#[test]
fn services_local_file_is_evidence() {
    let units = [
        "example-file.service",
        "example-linked.service",
        "example-nested.service",
        "example-packaged.service",
        "example-sync@.service",
    ];
    let mut rows: Vec<_> = units.map(|unit| row(unit, "enabled", None)).into();
    rows.push(row("example-instance@private-marker.path", "enabled", None));
    let host = host(&rows);
    let directory = "home/.config/systemd/user";
    for name in [
        "example-file.service",
        "example-sync@.service",
        "example-nested.service.d/example-nested.service",
        // The file of an instance is not the file of its template.
        "example-instance@private-marker.path",
    ] {
        host.file(&format!("{directory}/{name}"), MARKER);
    }
    host.file("work/example-linked.service", MARKER);
    symlink(
        host.path("work/example-linked.service"),
        host.path(directory).join("example-linked.service"),
    )
    .unwrap();
    let found = scan(&host);
    let local: Vec<_> = found
        .rows("items")
        .iter()
        .filter(|item| item["state"]["local"] == "local-file")
        .map(|item| &item["name"])
        .collect();
    assert_eq!(local, ["example-file.service", "example-sync@.service"]);
    assert_eq!(names(&found).len(), 6);
    let reasons = ["identifier-withheld", "instance-withheld"];
    assert_coverage(&found, "partial", &reasons, 1);
}

/// Without the directory it is unknown which units are local, and the report says so.
#[test]
fn services_unreadable_directory_is_partial() {
    let host = host(&[row("example-file.service", "enabled", None)]);
    host.file("home/.config/systemd/user/example-file.service", "");
    assert_coverage(&scan(&host), "complete", &[], 0);
    let Some(denied) = Denied::new(&host.path("home/.config/systemd/user")) else {
        return;
    };
    let hidden = scan(&host);
    assert_eq!(state(&hidden, "example-file.service")["local"], "unknown");
    assert_coverage(&hidden, "partial", &["items-unreadable"], 0);
    drop(denied);

    fs::remove_dir_all(host.path("home")).unwrap();
    let homeless = scan(&host);
    assert_eq!(names(&homeless), ["example-file.service"]);
    assert_coverage(&homeless, "partial", &["home-unknown"], 0);
}

#[test]
fn services_unreachable_manager_is_failed() {
    for exit in [0, 1] {
        let host = FakeHost::new();
        let script = format!("echo {MARKER} >&2; exit {exit}");
        host.script("bin/systemctl", &script);
        let scan = scan(&host);
        assert_eq!(names(&scan), [] as [&str; 0]);
        assert_coverage(&scan, "failed", &["provider-unreachable"], 0);
    }

    let missing = scan(&FakeHost::new());
    assert_coverage(&missing, "unsupported", &["provider-missing"], 0);
    // A manager without units is not an unreachable one.
    assert_coverage(&scan(&host(&[])), "complete", &[], 0);
}

#[test]
fn services_bad_output_is_failed() {
    let valid = json!([row("example-tool.service", "enabled", None)]).to_string();
    let print_valid = print(&valid);
    for (script, reason) in [
        (print(&valid[..valid.len() - 1]), "malformed-output"),
        (print(&format!("{valid} {MARKER}")), "malformed-output"),
        (
            print(r#"[{"state": "private-marker", "preset": null}]"#),
            "malformed-output",
        ),
        (
            print(r#"[{"unit_file": "private-marker.service", "preset": null}]"#),
            "malformed-output",
        ),
        (
            format!("{print_valid}; printf '%4194304s' ''; exit 0"),
            "output-limit",
        ),
        (
            format!("{print_valid}; echo {MARKER} >&2; exit 2"),
            "provider-error",
        ),
    ] {
        let host = FakeHost::new();
        host.script("bin/systemctl", &script);
        let scan = scan(&host);
        assert_eq!(names(&scan), [] as [&str; 0], "{reason}");
        assert_coverage(&scan, "failed", &[reason], 0);
    }
    let hung = FakeHost::new();
    let script = format!("{print_valid}; exec /bin/sleep 30");
    hung.script("bin/systemctl", &script);
    let scan_hung = hung.scan_within(Collector::UserServices, Duration::from_millis(500));
    assert_eq!(names(&scan_hung), [] as [&str; 0]);
    assert_coverage(&scan_hung, "failed", &["timed-out"], 0);

    // A null preset, an unlisted state and fields nobody asked for are not errors.
    let odd = json!([{
        "unit_file": "example-odd.path",
        "state": "example-state",
        "preset": null,
        "description": MARKER,
    }]);
    let host = FakeHost::new();
    host.script("bin/systemctl", &print(&odd.to_string()));
    let scan = scan(&host);
    let state = state(&scan, "example-odd.path");
    assert_eq!(state["state"], json!({"known": "example-state"}));
    assert_eq!(state["preset"], "unknown");
    assert_coverage(&scan, "complete", &[], 0);
}

/// The rows are real, but a tool that failed may have left some out.
#[test]
fn services_failed_listing_is_partial() {
    let unit = row("example-tool.service", "enabled", None);
    for (rows, count) in [(json!([unit]), 1), (json!([]), 0)] {
        let host = FakeHost::new();
        let script = format!("{}; echo {MARKER} >&2; exit 1", print(&rows.to_string()));
        host.script("bin/systemctl", &script);
        let scan = scan(&host);
        assert_eq!(
            scan.coverage()["status"],
            "partial",
            "a failed listing is not complete"
        );
        assert_coverage(&scan, "partial", &["provider-error"], 0);
        assert_eq!(names(&scan).len(), count, "the rows are kept");
    }
}

/// A name that cannot be split is counted, because all of it could be private.
#[test]
fn services_unknown_names_are_withheld() {
    let host = host(&[
        row("example-tool.service", "enabled", None),
        row("example-tool@private-marker", "enabled", None),
        row("example-tool@x.private-marker", "enabled", None),
        row("private-marker", "enabled", None),
        row("../private-marker.service", "enabled", None),
        row(
            "example-state.service",
            "private marker",
            Some("private marker"),
        ),
    ]);
    host.file("home/.config/systemd/private-marker.service", "");
    let scan = scan(&host);
    assert_eq!(
        names(&scan),
        ["example-state.service", "example-tool.service"]
    );
    assert_eq!(state(&scan, "example-state.service")["state"], "withheld");
    let reasons = ["identifier-withheld", "value-withheld"];
    assert_coverage(&scan, "partial", &reasons, 6);
}

#[test]
fn services_arguments_are_fixed() {
    let host = FakeHost::new();
    let log = host.path("calls/systemctl");
    host.script(
        "bin/systemctl",
        &format!("printf '%s\\n' \"$*\" >> '{}'; echo '[]'", log.display()),
    );
    assert_coverage(&scan(&host), "complete", &[], 0);
    let calls = host.calls("systemctl").expect("systemctl ran");
    let expected = "--user --no-ask-password --no-pager --output=json list-unit-files \
                    --type=service,timer,path,socket";
    // One scan for each report format. Neither asks for the text of a unit.
    assert_eq!(calls.lines().collect::<Vec<_>>(), [expected; 2]);
    for word in calls.split_whitespace() {
        assert!(!["show", "cat", "status"].contains(&word), "{calls}");
    }
}
