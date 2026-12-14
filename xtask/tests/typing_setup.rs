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
fn profile_installs_the_unit_and_a_private_data_directory() {
    let profile = source("mise.typing.toml");
    assert!(profile.contains(
        "[bootstrap.directories.\"/var/lib/apps/whole-sentence-typing\"]\nos = \"linux\"\nowner = \"apps\"\ngroup = \"apps\"\nmode = \"0700\""
    ));
    assert!(profile.contains(
        "[bootstrap.files.\"/var/lib/apps/.config/containers/systemd/whole-sentence-typing.container\"]\nos = \"linux\"\nsource = \"apps/typing/whole-sentence-typing.container\"\nowner = \"apps\"\ngroup = \"apps\"\nmode = \"0644\""
    ));
    let commands = source("justfile");
    assert!(commands.contains(
        "typing-plan:\n    MISE_ENV=arm64,apps,typing mise bootstrap --dry-run --only files\n"
    ));
    assert!(commands.contains(
        "typing-apply:\n    MISE_ENV=arm64,apps,typing mise bootstrap --yes --only files\n"
    ));
    for line in commands
        .lines()
        .filter(|line| line.contains("mise.humidity.toml"))
    {
        assert!(line.contains("mise.typing.toml"), "{line}");
    }
    let layer = source("image/layer/tailscale-development.yaml");
    let install = layer
        .lines()
        .find(|line| line.contains("/../mise.humidity.toml"))
        .unwrap();
    for argument in ["mise.humidity.toml", "mise.typing.toml", "repository.toml"] {
        let quoted = format!("\"${{IGconf_access_source}}/../{argument}\"");
        assert!(
            install.split_whitespace().any(|word| word == quoted),
            "{argument} is not a separate argument"
        );
    }
}

#[test]
fn family_https_port_mounts_the_practice_under_its_own_path() {
    let commands = source("justfile");
    assert!(commands.contains(
        "typing-serve:\n    sudo tailscale serve --bg --https=443 --set-path=/typing/ http://127.0.0.1:8094/typing\n"
    ));
    assert!(
        commands.contains(
            "sites-serve:\n    sudo tailscale serve --bg --https=443 http://127.0.0.1:8080\n"
        ),
        "the study player keeps the root"
    );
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
