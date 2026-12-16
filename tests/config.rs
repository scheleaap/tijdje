//! The config file: where it is, and reading the Moco credentials from it,
//! in a fresh folder under the system's temp folder.

use std::{
    ffi::OsStr,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use tijdje::{config, moco::MocoCredentials};

/// A new, empty folder for one test.
fn scratch_folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("tijdje-config-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Writes `content` to a config file in a new folder, with `mode`.
fn config_file(name: &str, content: &str, mode: u32) -> PathBuf {
    let path = scratch_folder(name).join("config.yaml");
    fs::write(&path, content).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    path
}

#[test]
fn the_moco_credentials_come_from_the_moco_section() {
    let path = config_file(
        "credentials",
        "moco:\n  account: acme\n  api_key: secret\n",
        0o600,
    );

    let credentials = config::load_moco_credentials(&path).unwrap();

    assert_eq!(
        credentials,
        Some(MocoCredentials {
            account: "acme".to_owned(),
            api_key: "secret".to_owned(),
        })
    );
}

#[test]
fn without_a_config_file_there_are_no_moco_credentials() {
    let path = scratch_folder("missing").join("config.yaml");

    assert_eq!(config::load_moco_credentials(&path).unwrap(), None);
}

#[test]
fn without_a_moco_setting_there_are_no_moco_credentials() {
    let contents = [
        ("empty", ""),
        ("no-section", "other: 1\n"),
        ("no-account", "moco:\n  api_key: secret\n"),
        ("no-key", "moco:\n  account: acme\n"),
        ("empty-key", "moco:\n  account: acme\n  api_key: ''\n"),
    ];
    for (name, content) in contents {
        let path = config_file(name, content, 0o600);

        assert_eq!(
            config::load_moco_credentials(&path).unwrap(),
            None,
            "{name}"
        );
    }
}

#[test]
fn a_config_file_with_invalid_yaml_is_an_error_naming_it() {
    let path = config_file("invalid", "moco: [acme\n", 0o600);

    let error = config::load_moco_credentials(&path).unwrap_err();

    assert!(
        error
            .to_string()
            .starts_with(&format!("{}: ", path.display())),
        "{error}"
    );
}

#[test]
fn a_config_file_of_the_wrong_shape_is_an_error() {
    let path = config_file("wrong-shape", "moco:\n  account: [acme]\n", 0o600);

    assert!(config::load_moco_credentials(&path).is_err());
}

#[test]
fn a_config_file_that_cant_be_read_is_an_error_naming_it() {
    let path = scratch_folder("unreadable").join("config.yaml");
    fs::create_dir(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();

    let error = config::load_moco_credentials(&path).unwrap_err();

    assert!(
        error
            .to_string()
            .starts_with(&format!("{}: ", path.display())),
        "{error}"
    );
}

#[test]
fn a_config_file_accessible_by_others_is_an_error_saying_to_chmod_it() {
    for mode in [0o640, 0o604, 0o601, 0o610] {
        let path = config_file(&format!("mode-{mode:o}"), "moco: {}\n", mode);

        let error = config::load_moco_credentials(&path).unwrap_err();

        let path = path.display();
        assert_eq!(
            error.to_string(),
            format!("{path} is accessible by others; run: chmod 600 {path}"),
        );
    }
}

#[test]
fn a_config_file_only_its_owner_can_access_is_fine() {
    for mode in [0o600, 0o400, 0o700] {
        let path = config_file(&format!("own-mode-{mode:o}"), "moco: {}\n", mode);

        assert_eq!(config::load_moco_credentials(&path).unwrap(), None);
    }
}

#[test]
fn the_path_is_under_xdg_config_home() {
    let path = config::path(Some(OsStr::new("/xdg")), Path::new("/home/me"));

    assert_eq!(path, PathBuf::from("/xdg/tijdje/config.yaml"));
}

#[test]
fn the_path_is_under_home_when_xdg_config_home_is_unset_or_empty() {
    for xdg_config_home in [None, Some(OsStr::new(""))] {
        let path = config::path(xdg_config_home, Path::new("/home/me"));

        assert_eq!(path, PathBuf::from("/home/me/.config/tijdje/config.yaml"));
    }
}
