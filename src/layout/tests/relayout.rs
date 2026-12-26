use super::helpers::{dimension, Grid};
use crate::context::{create_mock_context, Context};
use crate::event::Msg;
use crate::layout::ContextGrid;
use crate::messenger::Messenger;
use corcovado::channel::Receiver;
use taffy::NodeId;
use terminal_backend::config::layout::{Margin, Panel};
use terminal_backend::crosswords::grid::Dimensions;
use terminal_backend::event::{VoidListener, WindowId, WindowSize};

const SMALL: f32 = 4.0;
const LARGE: f32 = 40.0;

fn tapped_context(id: usize) -> (Context<VoidListener>, Receiver<Msg>) {
    let mut ctx = create_mock_context(VoidListener {}, WindowId::from(0), id, dimension(1.0));
    let (tx, rx) = corcovado::channel::channel();
    ctx.messenger = Messenger::new(tx);
    (ctx, rx)
}

fn winsizes(rx: &Receiver<Msg>) -> Vec<WindowSize> {
    let mut out = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if let Msg::Resize(size) = msg {
            out.push(size);
        }
    }
    out
}

fn row_of_three() -> (Grid, [NodeId; 3], [Receiver<Msg>; 3]) {
    let (ctx, rx_a) = tapped_context(0);
    let mut grid =
        ContextGrid::new(ctx, Margin::default(), [0.; 4], [0.; 4], Panel::default());
    let a = grid.current;
    let (ctx_b, rx_b) = tapped_context(1);
    grid.split_right(ctx_b);
    let b = grid.current;
    let (ctx_d, rx_d) = tapped_context(2);
    grid.split_right(ctx_d);
    let d = grid.current;
    for rx in [&rx_a, &rx_b, &rx_d] {
        winsizes(rx);
    }
    (grid, [a, b, d], [rx_a, rx_b, rx_d])
}

#[test]
fn a_relayout_that_moves_nothing_sends_nothing() {
    let (mut grid, nodes, rxs) = row_of_three();
    let before: Vec<usize> = nodes.iter().map(|&n| grid.inner[&n].val.dimension.columns).collect();
    assert!(grid.apply_taffy_layout(false));
    assert!(grid.apply_taffy_layout(true));
    for rx in &rxs {
        assert!(winsizes(rx).is_empty());
    }
    let after: Vec<usize> = nodes.iter().map(|&n| grid.inner[&n].val.dimension.columns).collect();
    assert_eq!(before, after);
}

#[test]
fn a_drag_step_that_keeps_the_columns_sends_no_winsize() {
    let (mut grid, [_a, b, d], [rx_a, rx_b, rx_d]) = row_of_three();
    let pw = |g: &Grid, n| crate::renderer::utils::terminal_dimensions(&g.inner[&n].val.dimension).width;
    let (bw, dw) = (pw(&grid, b), pw(&grid, d));
    let (bc, dc) = (grid.inner[&b].val.dimension.columns, grid.inner[&d].val.dimension.columns);

    grid.current = d;
    assert!(grid.resize_divider(true, true, SMALL) && grid.apply_taffy_layout(true));
    assert_eq!((grid.inner[&b].val.dimension.columns, grid.inner[&d].val.dimension.columns), (bc, dc));
    assert!([&rx_a, &rx_b, &rx_d].iter().all(|rx| winsizes(rx).is_empty()));
    assert_ne!(pw(&grid, b), bw);

    grid.end_border_resize();
    assert!(winsizes(&rx_a).is_empty());
    let (sent_b, sent_d) = (winsizes(&rx_b), winsizes(&rx_d));
    assert_eq!((sent_b.len(), sent_d.len()), (1, 1));
    assert_eq!((sent_b[0].width, sent_d[0].width), (pw(&grid, b), pw(&grid, d)));
    assert_ne!(sent_d[0].width, dw);
    assert_eq!(sent_b[0].cols as usize, grid.inner[&b].val.dimension.columns);

    grid.end_border_resize();
    assert!([&rx_a, &rx_b, &rx_d].iter().all(|rx| winsizes(rx).is_empty()));
}

#[test]
fn a_drag_step_that_changes_the_columns_sends_one_winsize_per_pane() {
    let (mut grid, [_a, b, d], [rx_a, rx_b, rx_d]) = row_of_three();
    let (bc, dc) = (grid.inner[&b].val.dimension.columns, grid.inner[&d].val.dimension.columns);

    grid.current = d;
    assert!(grid.resize_divider(true, true, LARGE) && grid.apply_taffy_layout(true));
    assert!(grid.inner[&b].val.dimension.columns < bc && grid.inner[&d].val.dimension.columns > dc);
    assert!(winsizes(&rx_a).is_empty());
    let (sent_b, sent_d) = (winsizes(&rx_b), winsizes(&rx_d));
    assert_eq!((sent_b.len(), sent_d.len()), (1, 1));
    assert_eq!(sent_b[0].cols as usize, grid.inner[&b].val.dimension.columns);
    assert_eq!(sent_d[0].cols as usize, grid.inner[&d].val.dimension.columns);

    grid.end_border_resize();
    assert!([&rx_a, &rx_b, &rx_d].iter().all(|rx| winsizes(rx).is_empty()));
}

#[test]
fn a_key_move_sends_the_pixel_size_at_once() {
    let (mut grid, [_a, _b, d], [rx_a, rx_b, rx_d]) = row_of_three();
    grid.current = d;
    assert!(grid.move_divider_left(SMALL));
    assert!(winsizes(&rx_a).is_empty());
    assert_eq!((winsizes(&rx_b).len(), winsizes(&rx_d).len()), (1, 1));
}

#[test]
fn an_untouched_pane_and_pixel_only_step_preserve_terminal_state() {
    use terminal_backend::performer::handler::Processor;
    let (mut grid, [a, b, d], [rx_a, rx_b, rx_d]) = row_of_three();
    let cols_a = grid.inner[&a].val.terminal.lock().grid.columns();
    let mut parser = Processor::default();
    parser.advance(&mut *grid.inner[&b].val.terminal.lock(), b"\x1b[?2026h");
    assert!(grid.inner[&b].val.terminal.lock().synchronized_output());

    grid.current = d;
    assert!(grid.resize_divider(true, true, SMALL) && grid.apply_taffy_layout(true));
    assert!(grid.inner[&b].val.terminal.lock().synchronized_output());
    assert!(grid.apply_taffy_layout(false));
    assert!(winsizes(&rx_a).is_empty());
    assert_eq!((winsizes(&rx_b).len(), winsizes(&rx_d).len()), (1, 1));

    assert!(grid.resize_divider(true, true, LARGE) && grid.apply_taffy_layout(true));
    assert!(!grid.inner[&b].val.terminal.lock().synchronized_output());
    assert_eq!(grid.inner[&a].val.terminal.lock().grid.columns(), cols_a);
}
