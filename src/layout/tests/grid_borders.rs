use super::helpers::{assert_px, grid, rect, split, width, Grid, HEIGHT, MARGIN, WIDTH};
use crate::layout::{BorderDirection, PanelBorder};
use taffy::NodeId;
use terminal_backend::crosswords::grid::Dimensions;

fn available(grid: &Grid) -> (f32, f32) {
    let m = grid.scaled_margin;
    (grid.width - m.left - m.right, grid.height - m.top - m.bottom)
}

fn separator_x(grid: &Grid, left: NodeId, right: NodeId) -> f32 {
    let (l, r) = (rect(grid, left), rect(grid, right));
    ((l[0] + l[2]) + r[0]) / 2.0
}

fn border_between(grid: &Grid, left: NodeId, right: NodeId) -> PanelBorder {
    let x = separator_x(grid, left, right) + grid.scaled_margin.left;
    let y = rect(grid, left)[1] + 1.0 + grid.scaled_margin.top;
    grid.find_border_at_position(x, y).expect("the separator is under the pointer")
}

#[test]
fn a_split_selects_the_new_pane_and_sizes_both() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        assert_ne!(left, right);
        assert_eq!((grid.current, grid.panel_count()), (right, 2));
        assert_px(width(&grid, left), (available(&grid).0 - 4.0 * MARGIN * scale) / 2.0);
        assert_px(width(&grid, right), width(&grid, left));
        let cols = grid.inner[&right].val.terminal.lock().grid.columns();
        assert_eq!(cols, grid.inner[&right].val.dimension.columns);
        assert_eq!(cols, grid.inner[&left].val.dimension.columns);
    }
}

#[test]
fn separators_sit_between_the_panes() {
    let mut grid = grid(1.0);
    let left = grid.current;
    let right = split(&mut grid, true);
    let (_, avail_h) = available(&grid);
    let borders = grid.get_panel_borders();
    assert_eq!(borders.len(), 1);
    assert_px(borders[0].x + borders[0].width / 2.0, separator_x(&grid, left, right));
    assert_px(borders[0].y, MARGIN);
    assert_px(borders[0].height, avail_h - 2.0 * MARGIN);

    let bottom_right = split(&mut grid, false);
    let borders = grid.get_panel_borders();
    assert_eq!(borders.len(), 2);
    let horiz = borders.iter().find(|b| b.width > b.height).expect("a horizontal separator");
    let r = rect(&grid, right);
    assert_px(horiz.x, r[0]);
    assert_px(horiz.width, r[2]);
    assert_px(horiz.y + horiz.height / 2.0, (r[1] + r[3] + rect(&grid, bottom_right)[1]) / 2.0);
}

#[test]
fn a_single_pane_draws_no_border_and_hit_box_scales() {
    let single = grid(1.0);
    assert!(!single.should_draw_borders());
    assert!(single.get_panel_borders().is_empty());
    assert!(single.find_border_at_position(WIDTH / 2.0, HEIGHT / 2.0).is_none());

    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        let x = separator_x(&grid, left, right) + grid.scaled_margin.left;
        let y = available(&grid).1 / 2.0 + grid.scaled_margin.top;
        let hit = grid.find_border_at_position(x, y).expect("the separator is under the pointer");
        assert_eq!(hit.direction, BorderDirection::Vertical);
        assert_eq!((hit.left_or_top, hit.right_or_bottom), (left, right));

        let half = (1.0 + 3.0) * scale;
        assert!(grid.find_border_at_position(x + half - 0.5, y).is_some());
        assert!(grid.find_border_at_position(x + half + 0.5, y).is_none());
        assert!(grid.find_border_at_position(x - half + 0.5, y).is_some());
        assert!(grid.find_border_at_position(x - half - 0.5, y).is_none());
        assert!(grid.find_border_at_position(x, 0.0).is_none());
    }
}

#[test]
fn a_mouse_drag_moves_the_border_by_the_pointer_delta() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        let border = border_between(&grid, left, right);
        let sizes = (
            grid.get_panel_size(left, border.direction),
            grid.get_panel_size(right, border.direction),
        );
        let (lw, rw) = (width(&grid, left), width(&grid, right));
        assert_eq!(sizes, (lw, rw));

        grid.resize_border(&border, sizes, 100.0);
        assert_px(width(&grid, left), lw + 100.0);
        assert_px(width(&grid, right), rw - 100.0);

        grid.resize_border(&border, sizes, 30.0);
        assert_px(width(&grid, left), lw + 30.0);
        assert_px(width(&grid, right), rw - 30.0);

        grid.resize_border(&border, sizes, -30.0);
        assert_px(width(&grid, left), lw - 30.0);
    }
}

#[test]
fn a_mouse_drag_stops_at_the_floor_of_the_nested_panes() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        let bottom_right = split(&mut grid, false);
        let border = border_between(&grid, left, right);
        assert_eq!(border.left_or_top, left);
        assert_ne!(border.right_or_bottom, right);
        let sizes = (
            grid.get_panel_size(border.left_or_top, border.direction),
            grid.get_panel_size(border.right_or_bottom, border.direction),
        );
        let total = width(&grid, left) + width(&grid, right);

        grid.resize_border(&border, sizes, 5000.0);
        assert_px(width(&grid, right), 50.0 * scale);
        assert_px(width(&grid, bottom_right), 50.0 * scale);
        assert_px(width(&grid, left) + width(&grid, right), total);

        grid.resize_border(&border, sizes, -5000.0);
        assert_px(width(&grid, left), 50.0 * scale);
    }
}
