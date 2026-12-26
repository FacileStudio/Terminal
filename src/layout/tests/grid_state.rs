use super::helpers::{assert_px, cell_for, grid, rect, split, width, Grid, HEIGHT, MARGIN, WIDTH};
use terminal_backend::crosswords::grid::Dimensions;
use terminal_backend::sugarloaf::layout::TextDimensions;

fn available_w(grid: &Grid) -> f32 {
    grid.width - grid.scaled_margin.left - grid.scaled_margin.right
}

#[test]
fn a_point_inside_a_pane_finds_that_pane() {
    let mut grid = grid(1.0);
    let left = grid.current;
    let right = split(&mut grid, true);
    let bottom_right = split(&mut grid, false);
    for node in [left, right, bottom_right] {
        let [x, y, w, h] = rect(&grid, node);
        for (px, py) in [(x + w / 2.0, y + h / 2.0), (x, y), (x + w - 0.5, y + h - 0.5)] {
            assert_eq!(
                grid.find_context_at_position(
                    px + grid.scaled_margin.left,
                    py + grid.scaled_margin.top
                ),
                Some(node)
            );
        }
    }
    assert_eq!(grid.find_context_at_position(-1.0, 10.0), None);
    assert_eq!(grid.find_context_at_position(WIDTH + 1.0, 10.0), None);
}

#[test]
fn next_and_previous_split_follow_the_visual_order() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let d = split(&mut grid, false);
    grid.current = a;
    let c = split(&mut grid, false);

    grid.current = a;
    for want in [b, c, d] {
        grid.select_next_split();
        assert_eq!(grid.current, want);
    }
    grid.select_next_split();
    assert_eq!(grid.current, a);
    grid.select_prev_split();
    assert_eq!(grid.current, d);

    assert!(!grid.select_next_split_no_loop());
    grid.current = a;
    assert!(!grid.select_prev_split_no_loop());
    assert!(grid.select_next_split_no_loop());
    assert_eq!(grid.current, b);
}

#[test]
fn a_window_resize_keeps_the_proportion_when_growing_and_fills_the_width() {
    for scale in [1.0, 2.0] {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        for _ in 0..4 {
            assert!(grid.move_divider_right(40.0));
        }
        let ratio = width(&grid, left) / width(&grid, right);
        let margins = 4.0 * MARGIN * scale;

        grid.resize(WIDTH + 600.0, HEIGHT);
        let grown = width(&grid, left) / width(&grid, right);
        assert!((grown - ratio).abs() / ratio < 0.01);
        assert_px(width(&grid, left) + width(&grid, right), available_w(&grid) - margins);

        grid.resize(WIDTH / 2.0, HEIGHT);
        assert_px(width(&grid, left) + width(&grid, right), available_w(&grid) - margins);
        assert!(width(&grid, left) > width(&grid, right));

        grid.resize(WIDTH, HEIGHT);
        let back = width(&grid, left) / width(&grid, right);
        assert!((back - ratio).abs() / ratio < 0.01);
    }
}

#[test]
fn a_scale_change_rescales_margins_and_padding() {
    let mut grid = grid(1.0);
    let left = grid.current;
    let right = split(&mut grid, true);
    let avail = available_w(&grid);
    assert_px(width(&grid, left) + width(&grid, right), avail - 4.0 * MARGIN);

    grid.update_scale(2.0);
    assert!(grid.apply_taffy_layout(false));
    assert_px(width(&grid, left) + width(&grid, right), avail - 4.0 * MARGIN * 2.0);
}

#[test]
fn only_moved_panes_are_marked_dirty() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let d = split(&mut grid, true);
    for node in [a, b, d] {
        grid.inner.get_mut(&node).unwrap().val.renderable_content.pending_update.reset();
    }
    grid.current = d;
    assert!(grid.move_divider_left(40.0));
    let dirty = |g: &Grid, n| g.inner[&n].val.renderable_content.pending_update.is_dirty();
    assert!(!dirty(&grid, a));
    assert!(dirty(&grid, b));
    assert!(dirty(&grid, d));
}

#[test]
fn a_reflow_in_place_marks_every_pane_dirty() {
    let mut grid = grid(1.0);
    let a = grid.current;
    let b = split(&mut grid, true);
    let rects = [rect(&grid, a), rect(&grid, b)];
    let lines = grid.inner[&a].val.dimension.lines;
    let taller = TextDimensions { scale: 1.0, width: 18., height: 18. };
    for node in [a, b] {
        let item = grid.inner.get_mut(&node).unwrap();
        item.val.renderable_content.pending_update.reset();
        item.val.dimension.update_dimensions(taller, cell_for(taller));
    }
    assert!(grid.apply_taffy_layout(false));
    assert_eq!([rect(&grid, a), rect(&grid, b)], rects);
    assert!(grid.inner[&a].val.dimension.lines < lines);
    for node in [a, b] {
        assert!(grid.inner[&node].val.renderable_content.pending_update.is_dirty());
        let term = grid.inner[&node].val.terminal.lock();
        assert_eq!(term.grid.screen_lines(), grid.inner[&node].val.dimension.lines);
    }
}
