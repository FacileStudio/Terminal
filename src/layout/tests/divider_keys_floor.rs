use super::helpers::{assert_px, grid, split, width, Grid};

const SCALES: [f32; 2] = [1.0, 2.0];
const STEP: f32 = 40.0;

fn floor(grid: &Grid) -> f32 {
    50.0 * grid.scale
}

fn nudge(grid: &mut Grid, row: bool, toward_start: bool) -> bool {
    match (row, toward_start) {
        (true, true) => grid.move_divider_left(STEP),
        (true, false) => grid.move_divider_right(STEP),
        (false, true) => grid.move_divider_up(STEP),
        (false, false) => grid.move_divider_down(STEP),
    }
}

fn push_to_the_floor(grid: &mut Grid, row: bool, toward_start: bool) {
    let mut moves = 0;
    while nudge(grid, row, toward_start) {
        moves += 1;
        assert!(moves < 100, "the divider never stopped");
    }
    assert!(moves > 0, "the divider did not move at all");
}

#[test]
fn a_pane_never_shrinks_under_the_minimum() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        let total = width(&grid, left) + width(&grid, right);

        push_to_the_floor(&mut grid, true, true);
        assert_px(width(&grid, left), floor(&grid));
        assert_px(width(&grid, left) + width(&grid, right), total);
        assert!(!nudge(&mut grid, true, true));
        assert!(nudge(&mut grid, true, false));
        assert_px(width(&grid, left), floor(&grid) + STEP * grid.scale);
    }
}

#[test]
fn panes_inside_a_column_keep_the_minimum() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let top_right = split(&mut grid, true);
        let bottom_right = split(&mut grid, false);

        grid.current = left;
        push_to_the_floor(&mut grid, true, false);
        assert_px(width(&grid, top_right), floor(&grid));
        assert_px(width(&grid, bottom_right), floor(&grid));
        assert!(!nudge(&mut grid, true, false));
        assert!(nudge(&mut grid, true, true));
        assert_px(width(&grid, top_right), floor(&grid) + STEP * grid.scale);
    }
}

#[test]
fn panes_inside_a_row_keep_the_minimum() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let a = grid.current;
        let b = split(&mut grid, true);
        let d = split(&mut grid, true);
        grid.current = d;
        assert!(nudge(&mut grid, true, false));
        assert!(width(&grid, d) < width(&grid, b));

        grid.current = a;
        push_to_the_floor(&mut grid, true, false);
        assert_px(width(&grid, d), floor(&grid));
        assert!(width(&grid, b) > floor(&grid));
        assert!(!nudge(&mut grid, true, false));
    }
}

#[test]
fn splitting_a_resized_pane_keeps_the_divider() {
    for scale in SCALES {
        let mut grid = grid(scale);
        let left = grid.current;
        let right = split(&mut grid, true);
        for _ in 0..3 {
            assert!(nudge(&mut grid, true, false));
        }
        let (lw, rw) = (width(&grid, left), width(&grid, right));

        grid.current = right;
        let bottom_right = split(&mut grid, false);
        assert_px(width(&grid, left), lw);
        assert_px(width(&grid, right), rw);
        assert_px(width(&grid, bottom_right), rw);

        grid.current = left;
        let bottom_left = split(&mut grid, false);
        assert_px(width(&grid, left), lw);
        assert_px(width(&grid, bottom_left), lw);
        assert_px(width(&grid, right), rw);
    }
}
