use super::parse_home;

#[test]
fn a_missing_home_is_rejected() {
    assert_invalid_home(None);
}

#[test]
fn an_empty_home_is_rejected() {
    assert_invalid_home(Some(""));
}

#[test]
fn a_relative_home_is_rejected() {
    assert_invalid_home(Some("profile"));
}

fn assert_invalid_home(value: Option<&str>) {
    for key in ["HOME", "USERPROFILE"] {
        let error = parse_home(key, value.map(Into::into)).unwrap_err();
        assert!(error.to_string().contains(key), "{key}={value:?}: {error}");
    }
}

#[test]
fn an_absolute_home_preserves_the_supplied_path() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("user profile");
    let parsed = parse_home("HOME", Some(path.clone().into_os_string())).unwrap();
    assert_eq!(parsed, path);
}
