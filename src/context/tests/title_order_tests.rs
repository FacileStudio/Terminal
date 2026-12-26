use super::super::*;
use crate::event::VoidListener;

fn set_tab_title(cm: &mut ContextManager<VoidListener>, index: usize, content: &str) {
    cm.contexts[index].current_mut().title.content = content.to_string();
}

fn tab_titles(cm: &ContextManager<VoidListener>) -> Vec<String> {
    (0..cm.len()).map(|i| cm.title(i).unwrap().content.clone()).collect()
}

#[test]
fn update_titles_only_current_leaves_other_tabs_dirty() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    cm.add_context(false, 0);
    cm.config.title.content = "{{ columns }}".to_string();
    cm.mark_all_titles_dirty();
    assert!(cm.contexts[0].current().title_dirty && cm.contexts[1].current().title_dirty);

    assert!(cm.update_titles(true));
    assert!(!cm.contexts[0].current().title_dirty && cm.contexts[1].current().title_dirty);
    let columns = cm.contexts[0].current().dimension.columns.to_string();
    assert_eq!(cm.contexts[0].current().title.content, columns);

    cm.set_current(1);
    assert!(!cm.contexts[1].current().title_dirty);
    let columns = cm.contexts[1].current().dimension.columns.to_string();
    assert_eq!(cm.contexts[1].current().title.content, columns);
}

#[test]
fn on_title_change_renders_displayed_pane_from_event_string() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    cm.add_context(false, 0);
    cm.config.title.content = "{{ title }}".to_string();
    let background_route = cm.contexts[1].current().route_id;
    cm.contexts[1].current_mut().title_dirty = true;

    assert!(cm.on_title_change(background_route, Some("hello")));
    assert_eq!(cm.contexts[1].current().title.content, "hello");
    assert!(!cm.contexts[1].current().title_dirty);
    assert!(!cm.on_title_change(background_route, Some("hello")));
    assert!(!cm.on_title_change(usize::MAX, Some("x")));
}

#[test]
fn test_title_follows_tab_move() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    for _ in 0..3 {
        cm.add_context(false, 0);
    }
    for (i, label) in ["a", "b", "c", "d"].iter().enumerate() {
        set_tab_title(&mut cm, i, label);
    }
    cm.set_current(1);
    cm.move_current_tab_to(3);
    assert_eq!(tab_titles(&cm), ["a", "c", "d", "b"]);
    assert_eq!(cm.current().title.content, "b");
}

#[test]
fn test_title_follows_tab_swap() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    for _ in 0..3 {
        cm.add_context(false, 0);
    }
    for (i, label) in ["a", "b", "c", "d"].iter().enumerate() {
        set_tab_title(&mut cm, i, label);
    }
    cm.set_current(0);
    cm.move_current_to_next();
    assert_eq!(tab_titles(&cm), ["b", "a", "c", "d"]);
}

#[test]
fn test_custom_title_follows_tab_move() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    for _ in 0..3 {
        cm.add_context(false, 0);
    }
    cm.set_custom_title(2, Some("work".to_string()));
    cm.set_current(1);
    cm.move_current_tab_to(3);
    assert_eq!(cm.custom_title(1), Some("work"));
    assert_eq!(cm.custom_title(2), None);
    cm.set_custom_title(1, None);
    assert_eq!(cm.custom_title(1), None);
}

#[test]
fn test_custom_color_follows_tab_move() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    for _ in 0..3 {
        cm.add_context(false, 0);
    }
    let red = [1.0, 0.0, 0.0, 1.0];
    cm.set_custom_color(2, Some(red));
    cm.set_current(1);
    cm.move_current_tab_to(3);
    assert_eq!(cm.custom_color(1), Some(red));
    assert_eq!(cm.custom_color(2), None);
    cm.set_custom_color(1, None);
    assert_eq!(cm.custom_color(1), None);
}
