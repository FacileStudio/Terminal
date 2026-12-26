use super::resolve_path_for_opening;
use std::path::Path;

#[test]
fn test_resolve_path_skips_scheme_urls() {
    assert!(resolve_path_for_opening("https://example.com", None).is_none());
    assert!(resolve_path_for_opening("mailto:a@b.c", None).is_none());
    assert!(resolve_path_for_opening("file:///tmp", None).is_none());
    assert!(resolve_path_for_opening("ssh://host/path", None).is_none());
}

#[test]
fn test_resolve_path_returns_none_when_nonexistent() {
    let cwd = std::env::temp_dir();
    assert!(resolve_path_for_opening("rio-definitely-does-not-exist-xyz", Some(&cwd)).is_none());
    assert!(resolve_path_for_opening("./rio-definitely-does-not-exist-xyz", Some(&cwd)).is_none());
}

#[test]
fn test_resolve_path_absolute_existing_file() {
    let file = std::env::temp_dir().join("rio-test-resolve-abs.txt");
    std::fs::write(&file, "hi").unwrap();

    let resolved = resolve_path_for_opening(&file.to_string_lossy(), None).unwrap();
    assert!(resolved.exists());

    let _ = std::fs::remove_file(&file);
}

#[test]
fn test_resolve_path_relative_joined_with_cwd() {
    let subdir = std::env::temp_dir().join("rio-test-resolve-dir");
    std::fs::create_dir_all(&subdir).unwrap();
    let file = subdir.join("child.txt");
    std::fs::write(&file, "hi").unwrap();

    let resolved = resolve_path_for_opening("child.txt", Some(&subdir)).unwrap();
    assert!(resolved.exists());
    assert!(resolved.ends_with("child.txt"));

    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_dir(&subdir);
}

#[test]
fn test_resolve_path_dot_relative_joined_with_cwd() {
    let subdir = std::env::temp_dir().join("rio-test-resolve-dot-dir");
    std::fs::create_dir_all(&subdir).unwrap();
    let file = subdir.join("dot-child.txt");
    std::fs::write(&file, "hi").unwrap();

    let resolved = resolve_path_for_opening("./dot-child.txt", Some(&subdir)).unwrap();
    assert!(resolved.exists());

    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_dir(&subdir);
}

#[test]
fn test_resolve_path_ignores_a_cwd_that_isnt_absolute_here() {
    assert!(Path::new("Cargo.toml").exists());
    let cwd = Path::new("C:\\Users\\user");
    assert!(resolve_path_for_opening("Cargo.toml", Some(cwd)).is_none());
    assert!(resolve_path_for_opening("Cargo.toml", Some(Path::new("."))).is_none());
}

#[test]
fn test_resolve_path_requires_cwd_for_relative() {
    assert!(resolve_path_for_opening("foo/bar.txt", None).is_none());
}

#[test]
fn test_resolve_path_expands_env_var() {
    let tmp = std::env::temp_dir();
    unsafe {
        std::env::set_var("TERMINAL_TEST_PATH_VAR", tmp.to_string_lossy().to_string());
    }

    let file = tmp.join("rio-test-env-var.txt");
    std::fs::write(&file, "hi").unwrap();

    let resolved =
        resolve_path_for_opening("$TERMINAL_TEST_PATH_VAR/rio-test-env-var.txt", None).unwrap();
    assert!(resolved.exists());

    let _ = std::fs::remove_file(&file);
    unsafe {
        std::env::remove_var("TERMINAL_TEST_PATH_VAR");
    }
}
