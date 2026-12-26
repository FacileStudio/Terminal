use super::super::lifecycle::current_index_after_tab_removal;
use super::super::*;
use crate::ansi::mode::{NamedPrivateMode, PrivateMode};
use crate::ansi::{CursorShape, KeyboardModes, KeyboardModesApplyBehavior};
use crate::event::VoidListener;
use crate::performer::handler::Handler;

#[test]
fn test_capacity() {
    let window_id = WindowId::from(0);
    let cm = ContextManager::start_with_capacity(5, VoidListener {}, window_id).unwrap();
    assert_eq!(cm.capacity, 5);
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, window_id).unwrap();
    cm.increase_capacity(3);
    assert_eq!(cm.capacity, 8);
}

#[test]
fn test_add_context() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    assert_eq!((cm.capacity, cm.current_index), (5, 0));
    cm.add_context(false, 0);
    assert_eq!((cm.capacity, cm.current_index), (5, 0));
    cm.add_context(true, 0);
    assert_eq!((cm.capacity, cm.current_index), (5, 2));
}

#[test]
fn new_terminals_take_the_configured_cursor() {
    let mut manager =
        ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    manager.config.cursor_shape = CursorShape::Underline;
    manager.config.cursor_blinking = Some(false);
    {
        let mut terminal = manager.current().terminal.lock();
        terminal.cursor_shape = CursorShape::Beam;
        terminal.blinking_cursor = true;
    }
    let check = |manager: &ContextManager<VoidListener>| {
        let terminal = manager.current().terminal.lock();
        assert_eq!(terminal.cursor_shape, CursorShape::Underline);
        assert_eq!(terminal.default_cursor_shape, CursorShape::Underline);
        assert!(!terminal.blinking_cursor);
    };
    manager.add_context(true, 0);
    check(&manager);
    manager.split(0, false);
    check(&manager);
}

#[test]
fn test_add_context_start_with_capacity_limit() {
    let mut cm = ContextManager::start_with_capacity(3, VoidListener {}, WindowId::from(0)).unwrap();
    assert_eq!((cm.capacity, cm.current_index), (3, 0));
    cm.add_context(false, 0);
    assert_eq!(cm.len(), 2);
    cm.add_context(false, 0);
    assert_eq!(cm.len(), 3);
    for _ in 0..20 {
        cm.add_context(false, 0);
    }
    assert_eq!((cm.len(), cm.capacity), (3, 3));
}

#[test]
fn current_index_adjusts_after_tab_removal() {
    assert_eq!(current_index_after_tab_removal(1, 0), 0);
    assert_eq!(current_index_after_tab_removal(3, 1), 2);
    assert_eq!(current_index_after_tab_removal(0, 1), 0);
    assert_eq!(current_index_after_tab_removal(2, 3), 2);
    assert_eq!(current_index_after_tab_removal(0, 0), 0);
    assert_eq!(current_index_after_tab_removal(2, 2), 1);
}

#[test]
fn test_set_current() {
    let mut cm = ContextManager::start_with_capacity(8, VoidListener {}, WindowId::from(0)).unwrap();
    cm.add_context(true, 0);
    assert_eq!(cm.current_index, 1);
    cm.set_current(0);
    assert_eq!((cm.current_index, cm.len(), cm.capacity), (0, 2, 8));
    cm.add_context(false, 0);
    cm.add_context(false, 0);
    cm.set_current(3);
    assert_eq!(cm.current_index, 3);
    cm.set_current(8);
    assert_eq!(cm.current_index, 3);
}

#[test]
fn bell_marks_background_tabs_only_and_clears_on_focus() {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    cm.add_context(true, 0);
    cm.add_context(true, 0);
    cm.set_current(0);
    let background_route = cm.contexts[2].current().route_id;
    let focused_route = cm.contexts[0].current().route_id;

    cm.set_window_focus(true);
    assert!(cm.ring_bell(background_route) && cm.bell(2));
    assert!(!cm.ring_bell(background_route) && cm.bell(2));
    assert!(!cm.ring_bell(focused_route) && !cm.bell(0));

    cm.set_window_focus(false);
    assert!(cm.ring_bell(focused_route) && cm.bell(0));
    cm.contexts[0].bell = false;
    cm.set_window_focus(true);

    assert!(!cm.ring_bell(usize::MAX));
    cm.set_current(2);
    assert!(cm.bell(2) && cm.clear_current_bell() && !cm.bell(2));
}

#[test]
fn hold_keeps_exited_pane_until_closed() {
    use terminal_backend::crosswords::pos::{Column, Line, Pos};
    use terminal_backend::crosswords::{CrosswordsSize, Mode};

    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    let route = cm.current().route_id;
    {
        let mut terminal = cm.current().terminal.lock();
        terminal.resize(CrosswordsSize::new(80, 4));
        Handler::set_keyboard_mode(
            &mut *terminal,
            KeyboardModes::DISAMBIGUATE_ESC_CODES,
            KeyboardModesApplyBehavior::Replace,
        );
        terminal.set_private_mode(PrivateMode::Named(NamedPrivateMode::ReportAllMouseMotion));
        terminal.toggle_vi_mode();
    }
    assert!(!cm.close_if_exited());
    assert!(cm.hold_exited(route) && cm.current().exited);
    let mode = cm.current().terminal.lock().mode();
    assert!(!mode.contains(Mode::SHOW_CURSOR) && !mode.intersects(Mode::KITTY_KEYBOARD_PROTOCOL));
    assert!(!mode.intersects(Mode::MOUSE_MODE) && !mode.contains(Mode::VI));
    let text = {
        let terminal = cm.current().terminal.lock();
        let end = Pos::new(Line(terminal.screen_lines() as i32 - 1), Column(terminal.columns() - 1));
        terminal.bounds_to_string(Pos::new(Line(0), Column(0)), end)
    };
    assert!(text.contains("Process exited. Press any key to close the terminal."), "{text:?}");
    assert!(cm.close_if_exited() && !cm.hold_exited(route) && !cm.hold_exited(usize::MAX));
}
