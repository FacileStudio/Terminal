use super::helpers::{assert_px, grid, split, Grid, HEIGHT, WIDTH};
use taffy::NodeId;

fn outer_width(grid: &Grid, node: NodeId) -> f32 {
    let m = grid.panel_config.margin;
    grid.inner[&node].layout_rect[2] + (m.left + m.right) * grid.scale
}

fn outer_height(grid: &Grid, node: NodeId) -> f32 {
    let m = grid.panel_config.margin;
    grid.inner[&node].layout_rect[3] + (m.top + m.bottom) * grid.scale
}

#[track_caller]
fn assert_split(first: f32, second: f32, ratio: f32) {
    let expected = (first + second) * ratio / (1.0 + ratio);
    assert!(
        (first - expected).abs() <= 1.5,
        "ratio {ratio:.3} became {:.3}: {first} of {}, expected {expected:.1}",
        first / second,
        first + second
    );
}

#[test]
fn a_moved_divider_keeps_its_ratio_through_window_resizes() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        for _ in 0..4 {
            assert!(grid.move_divider_right(40.0));
        }
        let ratio = outer_width(&grid, left) / outer_width(&grid, right);
        assert!(ratio > 1.5);

        for (w, h) in [
            (WIDTH + 600.0, HEIGHT),
            (WIDTH / 2.0, HEIGHT),
            (WIDTH / 3.0, HEIGHT * 2.0),
            (WIDTH, HEIGHT),
        ] {
            grid.resize(w, h);
            assert_split(outer_width(&grid, left), outer_width(&grid, right), ratio);
            let avail = w
                - grid.scaled_margin.left
                - grid.scaled_margin.right
                - grid.panel_config.column_gap * grid.scale;
            assert_px(outer_width(&grid, left) + outer_width(&grid, right), avail);
        }
    }
}

#[test]
fn a_moved_horizontal_divider_keeps_its_ratio_too() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let top = grid.current;
        let bottom = split(&mut grid, false);
        for _ in 0..4 {
            assert!(grid.move_divider_down(40.0));
        }
        let ratio = outer_height(&grid, top) / outer_height(&grid, bottom);
        for h in [HEIGHT * 2.0, HEIGHT / 2.0, HEIGHT] {
            grid.resize(WIDTH, h);
            assert_split(outer_height(&grid, top), outer_height(&grid, bottom), ratio);
        }
    }
}

#[test]
fn a_split_inside_a_resized_pane_keeps_the_parent_split() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        while grid.move_divider_left(40.0)
            && outer_width(&grid, left) / (outer_width(&grid, left) + outer_width(&grid, right)) >= 0.2
        {}
        let (lw, rw) = (outer_width(&grid, left), outer_width(&grid, right));
        assert!(lw < rw / 3.0);

        grid.current = right;
        let bottom_right = split(&mut grid, false);
        assert_px(outer_width(&grid, left), lw);
        assert_px(outer_width(&grid, right), rw);
        assert_px(outer_width(&grid, bottom_right), rw);
        assert_px(outer_height(&grid, right), outer_height(&grid, bottom_right));

        grid.resize(WIDTH * 2.0, HEIGHT);
        assert_split(outer_width(&grid, left), outer_width(&grid, right), lw / rw);
        grid.resize(WIDTH / 2.0, HEIGHT);
        assert_split(outer_width(&grid, left), outer_width(&grid, right), lw / rw);
    }
}

#[test]
fn a_pane_promoted_by_a_close_shrinks_by_its_own_weight() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        for _ in 0..4 {
            assert!(grid.move_divider_right(40.0));
        }
        let ratio = outer_width(&grid, left) / outer_width(&grid, right);

        grid.current = right;
        let bottom_right = split(&mut grid, false);
        grid.current = bottom_right;
        let removed = grid.remove_current().expect("a pane was removed");
        assert_eq!(removed.rich_text_id, 2);
        assert_eq!(grid.panel_count(), 2);
        assert_split(outer_width(&grid, left), outer_width(&grid, right), ratio);

        grid.resize(WIDTH / 2.0, HEIGHT);
        assert_split(outer_width(&grid, left), outer_width(&grid, right), ratio);
        grid.resize(WIDTH * 2.0, HEIGHT);
        assert_split(outer_width(&grid, left), outer_width(&grid, right), ratio);
    }
}
