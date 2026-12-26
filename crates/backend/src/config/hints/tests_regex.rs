use super::DEFAULT_URL_REGEX;

fn find_all(input: &str) -> Vec<&str> {
    let re = onig::Regex::new(DEFAULT_URL_REGEX).unwrap();
    re.find_iter(input).map(|(s, e)| &input[s..e]).collect()
}

#[test]
fn test_default_regex_compiles() {
    onig::Regex::new(DEFAULT_URL_REGEX).expect("default regex must compile");
}

#[test]
fn test_default_regex_matches_schemed_urls() {
    assert_eq!(
        find_all("visit https://terminal.com here"),
        vec!["https://terminal.com"]
    );
    assert_eq!(find_all("file://foo"), vec!["file://foo"]);
    assert_eq!(
        find_all("see https://example.com."),
        vec!["https://example.com"],
    );
}

#[test]
fn test_default_regex_matches_rooted_paths() {
    assert_eq!(find_all("open ~/notes.md please"), vec!["~/notes.md"]);
    assert_eq!(find_all("see ./script.sh"), vec!["./script.sh"]);
    assert_eq!(
        find_all("check ../parent/file.txt"),
        vec!["../parent/file.txt"],
    );
    assert_eq!(find_all("open ~/Desktop please"), vec!["~/Desktop please"]);
    assert_eq!(find_all("cd /tmp/foo"), vec!["/tmp/foo"]);
    assert_eq!(find_all("logs at $HOME/logs"), vec!["$HOME/logs"]);
}

#[test]
fn test_default_regex_matches_bare_relative_paths_with_extension() {
    assert_eq!(find_all("edit src/main.rs now"), vec!["src/main.rs"]);
    assert_eq!(
        find_all("see frontends/terminal/src/hints.rs"),
        vec!["frontends/terminal/src/hints.rs"]
    );
}

#[test]
fn test_default_regex_rejects_midword_anchors() {
    assert!(find_all("foo/bar").is_empty());
    assert!(find_all("foo~/bar").is_empty());
}

#[test]
fn test_default_regex_matches_dot_prefixed_paths() {
    assert_eq!(
        find_all(".config/rio/config.toml"),
        vec![".config/rio/config.toml"]
    );
}

#[test]
fn test_default_regex_prefers_bare_relative_over_embedded_slash() {
    assert_eq!(
        find_all("Compiling src/config/url.zig"),
        vec!["src/config/url.zig"],
    );
}
