use super::helpers::{assert_px, grid, rect, split, width, MARGIN};
use crate::layout::GridId;

#[test]
fn removing_a_pane_selects_the_next_in_visual_order_and_fills_the_space() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let d = split(&mut grid, true);
    let route_b = grid.inner[&b].val.route_id;
    let avail = grid.width - grid.scaled_margin.left - grid.scaled_margin.right;

    grid.current = b;
    let removed = grid.remove_current().expect("a pane was removed");
    assert_eq!((removed.route_id, grid.current, grid.panel_count()), (route_b, d, 2));
    assert!(!grid.inner.contains_key(&b));
    assert_px(width(&grid, a) + width(&grid, d), avail - 4.0 * MARGIN);
    assert_eq!(grid.get_panel_borders().len(), 1);

    grid.current = d;
    assert!(grid.remove_current().is_some());
    assert_eq!((grid.current, grid.panel_count()), (a, 1));
    assert_px(width(&grid, a), avail - 2.0 * MARGIN);
    assert!(grid.get_panel_borders().is_empty());
}

#[test]
fn a_grid_is_named_by_the_route_of_its_first_pane_for_good() {
    let mut grid = grid(1.0);
    let first_route = grid.current().route_id;
    assert_eq!(grid.id(), GridId(first_route));
    let other = super::helpers::grid(1.0);
    assert_ne!(other.id(), grid.id());

    split(&mut grid, true);
    assert!(grid.remove_by_route(first_route).is_some());
    assert_eq!(grid.panel_count(), 1);
    assert_ne!(grid.current().route_id, first_route);
    assert_eq!(grid.id(), GridId(first_route));
}

#[test]
fn the_last_pane_cannot_be_removed() {
    let mut grid = grid(1.0);
    let a = grid.current;
    assert!(grid.remove_current().is_none());
    assert_eq!((grid.panel_count(), grid.current), (1, a));
}

#[test]
fn removing_by_route_keeps_the_focus_where_it_was() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let d = split(&mut grid, false);
    let route_d = grid.inner[&d].val.route_id;
    let avail_h = grid.height - grid.scaled_margin.top - grid.scaled_margin.bottom;

    grid.current = a;
    let removed = grid.remove_by_route(route_d).expect("a pane was removed");
    assert_eq!((removed.route_id, grid.current, grid.panel_count()), (route_d, a, 2));
    let [_, by, _, bh] = rect(&grid, b);
    assert_px(by, MARGIN);
    assert_px(bh, avail_h - 2.0 * MARGIN);

    assert!(grid.remove_by_route(usize::MAX).is_none());
    assert_eq!(grid.panel_count(), 2);
}

#[test]
fn a_collapsed_container_leaves_a_working_divider() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let d = split(&mut grid, true);
    grid.current = d;
    assert!(grid.remove_current().is_some());
    assert_eq!(grid.current, b);
    let (aw, bw) = (width(&grid, a), width(&grid, b));
    assert!(grid.move_divider_left(40.0));
    assert_px(width(&grid, a), aw - 40.0);
    assert_px(width(&grid, b), bw + 40.0);
}
