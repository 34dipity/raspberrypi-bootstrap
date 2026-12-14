use std::{fs, path::Path};

fn source(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join(path),
    )
    .unwrap()
}

#[test]
fn rootless_unit_keeps_records_on_disk_behind_a_loopback_listener() {
    let unit = source("apps/typing/whole-sentence-typing.container");
    for line in [
        "Image=localhost/whole-sentence-typing:installed",
        "Pull=never",
        "UserNS=keep-id",
        "User=%U:%G",
        "PublishPort=127.0.0.1:8094:8080",
        "Volume=%h/whole-sentence-typing:/data",
        "ReadOnly=true",
        "DropCapability=all",
        "NoNewPrivileges=true",
        "WantedBy=default.target",
    ] {
        assert!(unit.lines().any(|s| s == line), "missing {line}");
    }
    assert!(
        !unit.contains("app-state@"),
        "records stay on disk, outside the in-memory app state"
    );
    assert!(
        unit.lines()
            .filter(|line| line.starts_with("PublishPort="))
            .count()
            == 1
    );
}
