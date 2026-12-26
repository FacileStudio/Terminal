use super::title::{shorten_path, update_title};
use super::{create_mock_context, Context, ContextDimension};
use terminal_backend::config::layout::Margin;
use terminal_backend::event::{VoidListener, WindowId};
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

fn mock_ctx() -> Context<VoidListener> {
    let dim = ContextDimension::build(
        (1200.0, 800.0),
        (
            TextDimensions {
                scale: 2.,
                width: 18.,
                height: 9.,
            },
            CellMetrics {
                cell_width: 18,
                cell_height: 9,
                cell_baseline: 0,
                face_width: 18.0,
                face_height: 9.0,
                face_y: 0.0,
            },
        ),
        1.0,
        14.0,
        Margin::default(),
    );
    create_mock_context(VoidListener {}, WindowId::from(0), 0, dim)
}

#[test]
fn test_update_title() {
    let context = mock_ctx();
    assert_eq!(
        (context.dimension.columns, context.dimension.lines),
        (64, 84)
    );
    let cases = [
        ("", None, ""),
        ("my title, columns", Some("shell"), "my title, columns"),
        ("{{columns}}", None, "64"),
        ("{{COLUMNS}}", None, "64"),
        ("{{ COLUMNS }}", None, "64"),
        ("{{ columns }}", None, "64"),
        ("hello {{ COLUMNS }} AbC", None, "hello 64 AbC"),
        ("hello {{ Lines }} AbC", None, "hello 84 AbC"),
        ("{{ columns }}x{{lines}}", None, "64x84"),
        ("{{ title }}", None, ""),
    ];
    for (tpl, prefetched, expected) in cases {
        assert_eq!(update_title(tpl, &context, prefetched), expected);
    }
}

#[test]
fn test_update_title_with_logical_or() {
    let context = mock_ctx();
    assert_eq!(update_title("", &context, None), "");
    assert_eq!(update_title("{{title}}", &context, None), "");
    assert_eq!(update_title("{{ title || columns }}", &context, None), "64");
    assert_eq!(update_title("{{ title || title }}", &context, None), "");

    context.terminal.lock().title = "Something".to_string();
    assert_eq!(
        update_title("{{ title || columns }}", &context, None),
        "Something"
    );
    assert_eq!(update_title("{{ columns || title }}", &context, None), "64");

    context.terminal.lock().current_directory =
        Some(std::path::PathBuf::from("/rio-sandbox-test-dir"));
    assert_eq!(
        update_title("{{ absolute_path || title }}", &context, None),
        "/rio-sandbox-test-dir"
    );
    assert_eq!(
        update_title("{{ relative_path || title }}", &context, None),
        "/rio-sandbox-test-dir"
    );
}

#[test]
fn test_update_title_program_is_spawned_command() {
    let mut context = mock_ctx();
    context.spawned_program = "fish".to_string();
    assert_eq!(update_title("{{ program }}", &context, None), "fish");
    assert_eq!(
        update_title("{{ title || program }}", &context, None),
        "fish"
    );
    assert_eq!(update_title("{{ relative_path }}", &context, None), "");
    assert_eq!(update_title("{{ absolute_path }}", &context, None), "");
    assert_eq!(update_title("{{ title }}", &context, Some("t")), "t");
}

#[test]
fn test_shorten_path() {
    assert_eq!(
        shorten_path("/rio-sandbox-test-dir"),
        "/rio-sandbox-test-dir"
    );
    assert_eq!(
        shorten_path("/rio-sandbox-test-dir/sub"),
        "/rio-sandbox-test-dir/sub"
    );
    assert_eq!(shorten_path("/a/b/c/d/e"), "…/c/d/e");
    assert_eq!(shorten_path("/a/b/c/d"), "…/b/c/d");
    assert_eq!(shorten_path("/a/b/c"), "/a/b/c");
}
