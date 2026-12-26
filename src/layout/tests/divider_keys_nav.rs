use super::helpers::{assert_px, grid, rect, split, width, Grid};
use taffy::NodeId;

const SCALES: [f32; 2] = [1.0, 2.0];
const STEP: f32 = 40.0;

fn height(grid: &Grid, node: NodeId) -> f32 {
    rect(grid, node)[3]
}

fn nudge(grid: &mut Grid, row: bool, toward_start: bool) -> bool {
    match (row, toward_start) {
        (true, true) => grid.move_divider_left(STEP),
        (true, false) => grid.move_divider_right(STEP),
        (false, true) => grid.move_divider_up(STEP),
        (false, false) => grid.move_divider_down(STEP),
    }
}

#[test]
fn neighbour_is_found_with_the_default_panel_margin() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        for toward_start in [true, false] {
            assert_eq!(grid.divider_siblings(right, true, toward_start), Some((left, right)));
            assert_eq!(grid.divider_siblings(left, true, toward_start), Some((left, right)));
            assert_eq!(grid.divider_siblings(right, false, toward_start), None);
        }
    }
}

#[test]
fn a_single_pane_has_no_divider() {
    for scale in SCALES {
        let mut grid = grid(scale);
        assert!(!nudge(&mut grid, true, true));
        assert!(!nudge(&mut grid, false, false));
    }
}

#[test]
fn left_moves_the_divider_left_from_either_side() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        let (lw, rw, s) = (width(&grid, left), width(&grid, right), STEP * grid.scale);

        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, left), lw - s);
        assert_px(width(&grid, right), rw + s);

        grid.current = left;
        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, left), lw - 2.0 * s);
        assert_px(width(&grid, right), rw + 2.0 * s);

        assert!(nudge(&mut grid, true, false));
        assert_px(width(&grid, left), lw - s);
        assert_eq!(height(&grid, left), height(&grid, right));
    }
}

#[test]
fn up_and_down_move_a_horizontal_divider() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let top = grid.current;
        let bottom = split(&mut grid, false);
        let (th, bh, s) = (height(&grid, top), height(&grid, bottom), STEP * grid.scale);

        assert!(nudge(&mut grid, false, true));
        assert_px(height(&grid, top), th - s);
        assert_px(height(&grid, bottom), bh + s);

        assert!(nudge(&mut grid, false, false));
        assert!(nudge(&mut grid, false, false));
        assert_px(height(&grid, top), th + s);
        assert_px(height(&grid, bottom), bh - s);
        assert!(!nudge(&mut grid, true, true));
    }
}

#[test]
fn nested_pane_moves_the_enclosing_divider() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let top_right = split(&mut grid, true);
        let bottom_right = split(&mut grid, false);
        let s = STEP * grid.scale;
        let (lw, trw, brw) = (width(&grid, left), width(&grid, top_right), width(&grid, bottom_right));
        assert_px(trw, brw);

        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, left), lw - s);
        assert_px(width(&grid, top_right), trw + s);
        assert_px(width(&grid, bottom_right), brw + s);

        let (trh, brh) = (height(&grid, top_right), height(&grid, bottom_right));
        assert!(nudge(&mut grid, false, true));
        assert_px(height(&grid, top_right), trh - s);
        assert_px(height(&grid, bottom_right), brh + s);
        assert_px(width(&grid, left), lw - s);
    }
}

#[test]
fn the_key_names_the_side_in_a_row_of_three() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let a = grid.current;
        let (b, d) = (split(&mut grid, true), split(&mut grid, true));
        let (s, aw, bw, dw) = (STEP * grid.scale, width(&grid, a), width(&grid, b), width(&grid, d));
        let gw = bw + dw;

        grid.current = b;
        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, a), aw - s);
        assert_px(width(&grid, b) + width(&grid, d), gw + s);

        assert!(nudge(&mut grid, true, false));
        assert_px(width(&grid, a), aw - s);
        assert!(width(&grid, b) > bw && width(&grid, d) < dw);

        grid.current = a;
        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, a), aw - 2.0 * s);

        grid.current = d;
        let (bw3, dw3) = (width(&grid, b), width(&grid, d));
        assert!(nudge(&mut grid, true, false));
        assert_px(width(&grid, b), bw3 + s);
        assert_px(width(&grid, d), dw3 - s);
    }
}
