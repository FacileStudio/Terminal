use super::super::*;
use super::sugarloaf_free::{manager, Images};
use crate::layout::BorderDirection;
use terminal_backend::event::VoidListener;

fn separator(cm: &ContextManager<VoidListener>, tab: usize) -> (f32, f32, f32, f32) {
    let grid = &cm.contexts[tab];
    let mut rects: Vec<[f32; 4]> = grid.contexts().values().map(|i| i.layout_rect).collect();
    rects.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (left, right) = (rects[0], rects[1]);
    let m = grid.scaled_margin;
    (
        m.left + ((left[0] + left[2]) + right[0]) / 2.0,
        m.top + left[1] + 1.0,
        left[2],
        right[2],
    )
}

fn widths(cm: &ContextManager<VoidListener>, tab: usize) -> (f32, f32) {
    let (_, _, l, r) = separator(cm, tab);
    (l, r)
}

const VERTICAL: Option<DragStep> =
    Some(DragStep { direction: BorderDirection::Vertical, visible: true });

#[test]
fn a_divider_drag_follows_the_pointer_and_survives_a_tab_switch() {
    let mut cm = manager();
    cm.split(1, false);
    let (x, y, lw, rw) = separator(&cm, 0);

    assert_eq!(cm.drag_border_to(x, y), None);
    assert_eq!(cm.begin_border_drag(x + 300.0, y), None);
    assert_eq!(cm.begin_border_drag(x, y), Some(BorderDirection::Vertical));
    assert_eq!(cm.drag_border_to(x + 100.0, y), VERTICAL);
    let (l, r) = widths(&cm, 0);
    assert!((l - (lw + 100.0)).abs() <= 1.0 && (r - (rw - 100.0)).abs() <= 1.0);

    cm.add_context(true, 9);
    assert_eq!(cm.current_index, 1);
    assert_eq!(
        cm.drag_border_to(x + 150.0, y),
        Some(DragStep { direction: BorderDirection::Vertical, visible: false })
    );
    assert!((widths(&cm, 0).0 - (lw + 150.0)).abs() <= 1.0);
    assert_eq!(cm.contexts[1].panel_count(), 1);
    assert!(cm.end_border_drag() && !cm.end_border_drag());
    assert_eq!(cm.drag_border_to(x, y), None);
    assert!((widths(&cm, 0).0 - (lw + 150.0)).abs() <= 1.0);
}

#[test]
fn a_divider_drag_survives_a_tab_closing_before_it() {
    let mut cm = manager();
    cm.add_context(true, 1);
    cm.split(2, false);
    let (x, y, lw, _) = separator(&cm, 1);
    assert_eq!(cm.begin_border_drag(x, y), Some(BorderDirection::Vertical));
    assert_eq!(cm.drag_border_to(x + 50.0, y), VERTICAL);

    cm.select_tab(0);
    let mut images = Images::default();
    cm.close_current_context(&mut images);
    assert_eq!((cm.len(), cm.contexts[0].panel_count()), (1, 2));

    assert_eq!(cm.drag_border_to(x + 120.0, y), VERTICAL);
    assert!((widths(&cm, 0).0 - (lw + 120.0)).abs() <= 1.0);
    assert!(cm.end_border_drag());
}

#[test]
fn a_divider_drag_freezes_when_its_grid_changes_shape() {
    let mut cm = manager();
    cm.split(1, false);
    cm.split(2, true);
    let (x, y, _, _) = separator(&cm, 0);
    let rects = |cm: &ContextManager<VoidListener>| -> Vec<[f32; 4]> {
        let mut r: Vec<[f32; 4]> =
            cm.current_grid().contexts().values().map(|i| i.layout_rect).collect();
        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
        r
    };
    assert_eq!(cm.begin_border_drag(x, y), Some(BorderDirection::Vertical));

    let mut images = Images::default();
    cm.remove_current_grid(&mut images);
    let before = rects(&cm);
    assert_eq!(cm.drag_border_to(x + 80.0, y), VERTICAL);
    assert_eq!(rects(&cm), before);

    cm.split(3, false);
    let before = rects(&cm);
    assert_eq!(cm.drag_border_to(x + 160.0, y), VERTICAL);
    assert_eq!(rects(&cm), before);
    assert!(cm.end_border_drag());
}

#[test]
fn route_ids_are_minted_once_and_never_zero() {
    let first = next_route_id();
    let second = next_route_id();
    assert!(first > 0 && second > first);
    let cm = manager();
    assert!(cm.current().route_id > second);
    assert_eq!(cm.current_grid().id(), GridId(cm.current().route_id));
}
