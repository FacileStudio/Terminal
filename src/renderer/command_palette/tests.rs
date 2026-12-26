use super::commands::{fuzzy_score, PaletteMode, COMMANDS};
use super::render::MAX_VISIBLE_RESULTS;
use super::{CommandPalette, PaletteAction};

#[test]
fn state_resets_on_enable_and_query() {
    let mut palette = CommandPalette::new();
    palette.set_query("test".to_string());
    palette.selected_index = 3;
    palette.scroll_offset = 2;
    palette.set_enabled(true);
    assert!(palette.query.is_empty());
    assert_eq!(palette.selected_index, 0);
    assert_eq!(palette.scroll_offset, 0);

    palette.selected_index = 5;
    palette.scroll_offset = 3;
    palette.set_query("test".to_string());
    assert_eq!(palette.selected_index, 0);
    assert_eq!(palette.scroll_offset, 0);
}

#[test]
fn filters_commands_and_scores_fuzzy_queries() {
    let mut palette = CommandPalette::new();
    assert_eq!(palette.filtered_rows().len(), COMMANDS.len() - 1);

    palette.query = "split".to_string();
    let split = palette.filtered_rows();
    assert!(split.len() >= 2);
    assert!(split.iter().all(|(_, r)| r.title().to_lowercase().contains("split")));

    palette.query = "QUIT".to_string();
    let quit = palette.filtered_rows();
    assert_eq!(quit.len(), 1);
    assert_eq!(quit[0].1.title(), "Quit");

    palette.query = "nt".to_string();
    assert!(!palette.filtered_rows().is_empty());

    assert!(fuzzy_score("nt", "New Tab").is_some());
    assert!(fuzzy_score("xyz", "New Tab").is_none());
    assert!(fuzzy_score("", "New Tab").is_some());
    assert!(fuzzy_score("net", "New Tab").unwrap_or(-100) > -100);
    assert!(fuzzy_score("net", "Next Tab").unwrap_or(-100) > -100);
}

#[test]
fn selection_movement_bounds_and_actions() {
    let mut palette = CommandPalette::new();
    palette.set_enabled(true);
    assert_eq!(palette.get_selected_action(), Some(PaletteAction::TabCreate));

    palette.move_selection_up();
    assert_eq!(palette.selected_index, 0);
    palette.move_selection_down();
    palette.move_selection_down();
    assert_eq!(palette.selected_index, 2);
    palette.move_selection_up();
    assert_eq!(palette.selected_index, 1);

    let count = palette.filtered_rows().len();
    palette.selected_index = count - 1;
    palette.move_selection_down();
    assert_eq!(palette.selected_index, count - 1);

    palette.set_query("quit".to_string());
    assert_eq!(palette.get_selected_action(), Some(PaletteAction::Quit));
    assert!(palette.hit_test(0.0, 0.0, 1200.0, 1.0).is_err());
}

#[test]
fn fonts_mode_filters_selects_and_resets_on_reopen() {
    let mut palette = CommandPalette::new();
    palette.set_enabled(true);
    palette.set_query("ab".to_string());
    palette.selected_index = 2;

    let fonts = vec!["JetBrains Mono".to_string(), "Fira Code".to_string(), "Cascadia Code".to_string()];
    palette.enter_fonts_mode(fonts);
    assert!(palette.query.is_empty());
    assert_eq!(palette.selected_index, 0);
    assert_eq!(palette.filtered_rows().len(), 3);
    assert!(palette.get_selected_action().is_none());
    assert_eq!(palette.filtered_rows()[0].1.shortcut(), "");

    let selected = palette.get_selected_font().unwrap();
    assert!(matches!(selected.as_str(), "JetBrains Mono" | "Fira Code" | "Cascadia Code"));

    palette.set_query("cas".to_string());
    assert!(palette.filtered_rows().iter().any(|(_, r)| r.title() == "Cascadia Code"));
    palette.set_query("zzzz".to_string());
    assert!(palette.get_selected_font().is_none());

    palette.set_enabled(false);
    palette.set_enabled(true);
    assert!(matches!(palette.mode, PaletteMode::Commands));
    assert!(palette.get_selected_font().is_none());
}

#[test]
fn list_fonts_command_is_actionable() {
    let mut palette = CommandPalette::new();
    palette.set_query("list fonts".to_string());
    let filtered = palette.filtered_rows();
    assert_eq!(filtered[0].1.title(), "List Fonts");
    assert_eq!(palette.get_selected_action(), Some(PaletteAction::ListFonts));
}

#[test]
fn scrollbar_wakes_on_scroll_and_resets_on_query_or_reopen() {
    let mut palette = CommandPalette::new();
    palette.enter_fonts_mode((0..50).map(|i| format!("Family {i:02}")).collect());
    assert!(palette.last_scroll_time.is_none());

    for _ in 0..MAX_VISIBLE_RESULTS {
        palette.move_selection_down();
    }
    assert!(palette.scroll_offset > 0);
    assert!(palette.last_scroll_time.is_some());

    palette.set_query("Family 00".to_string());
    assert!(palette.last_scroll_time.is_none());

    palette.set_query(String::new());
    for _ in 0..MAX_VISIBLE_RESULTS {
        palette.move_selection_down();
    }
    assert!(palette.last_scroll_time.is_some());
    palette.set_enabled(false);
    palette.set_enabled(true);
    assert!(palette.last_scroll_time.is_none());
}
