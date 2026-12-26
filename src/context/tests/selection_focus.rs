use super::super::*;
use crate::event::{RioEvent, VoidListener};
use terminal_backend::config::layout::Margin;
use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::event::TerminalDamage;
use terminal_backend::selection::SelectionRange;
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

#[derive(Clone, Default)]
struct FocusRecorder(std::sync::Arc<std::sync::Mutex<Vec<(usize, String)>>>);

impl EventListener for FocusRecorder {
    fn send_event(&self, event: RioEvent, _: WindowId) {
        match event {
            RioEvent::PtyWrite(route, text) => self.0.lock().unwrap().push((route, text)),
            RioEvent::FocusReport(route, focused) => {
                self.0
                    .lock()
                    .unwrap()
                    .push((route, format!("reply:{focused}")));
            }
            _ => {}
        }
    }
}

fn mock_selection_ctx() -> Context<VoidListener> {
    let text = TextDimensions {
        scale: 1.0,
        width: 18.,
        height: 9.,
    };
    let cell = CellMetrics {
        cell_width: 18,
        cell_height: 9,
        cell_baseline: 0,
        face_width: 18.0,
        face_height: 9.0,
        face_y: 0.0,
    };
    let dimension = ContextDimension::build(
        (1200.0, 800.0),
        (text, cell),
        1.0,
        14.0,
        Margin::default(),
    );
    create_mock_context(VoidListener {}, WindowId::from(0), 0, dimension)
}

fn clear_rows(ctx: &mut Context<VoidListener>) {
    let mut terminal = ctx.terminal.lock();
    assert!(terminal.screen_lines() >= 4);
    for line in 0..terminal.screen_lines() as i32 {
        terminal.grid.header_mut(Line(line)).set_dirty(false);
    }
}

fn dirty_rows(ctx: &Context<VoidListener>) -> Vec<i32> {
    let terminal = ctx.terminal.lock();
    (0..terminal.screen_lines() as i32)
        .filter(|&line| terminal.grid.header(Line(line)).dirty())
        .collect()
}

fn drain_inputs(rx: &corcovado::channel::Receiver<Msg>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while let Ok(Msg::Input(bytes)) = rx.try_recv() {
        out.push(bytes.into_owned());
    }
    out
}

#[test]
fn a_selection_change_marks_its_rows_and_is_partial() {
    let mut ctx = mock_selection_ctx();
    let range = |a, b, c, d| {
        SelectionRange::new(
            Pos::new(Line(a), Column(b)),
            Pos::new(Line(c), Column(d)),
            false,
        )
    };
    let (first, second) = (range(1, 0, 2, 3), range(3, 0, 3, 1));
    let step = |c: &mut Context<VoidListener>, sel, reset| {
        if reset {
            clear_rows(c);
            let _ = c.renderable_content.pending_update.take_terminal_damage();
        }
        c.set_selection(sel);
        let dmg = c.renderable_content.pending_update.take_terminal_damage();
        (dmg, dirty_rows(c))
    };
    let partial = Some(TerminalDamage::Partial);
    assert_eq!(step(&mut ctx, Some(first), true), (partial, vec![1, 2]));
    assert_eq!(step(&mut ctx, Some(first), true), (None, vec![]));
    assert_eq!(
        step(&mut ctx, Some(second), false),
        (partial, vec![1, 2, 3])
    );
    assert_eq!(step(&mut ctx, None, true), (partial, vec![3]));
}

fn setup_focus_tabs(
    cm: &mut ContextManager<FocusRecorder>,
) -> (Vec<usize>, Vec<corcovado::channel::Receiver<Msg>>) {
    use terminal_backend::performer::handler::Processor;
    let (mut routes, mut inputs) = (Vec::new(), Vec::new());
    for i in 0..2 {
        let (tx, rx) = corcovado::channel::channel();
        let context = cm.contexts[i].current_mut();
        context.messenger = Messenger::new(tx);
        routes.push(context.route_id);
        inputs.push(rx);
        Processor::default().advance(&mut *context.terminal.lock(), b"\x1b[?1004h");
    }
    (routes, inputs)
}

#[test]
fn focus_reports_follow_tab_switches() {
    let rec = FocusRecorder::default();
    let win = WindowId::from(0);
    let mut cm = ContextManager::start_with_capacity(5, rec.clone(), win).unwrap();
    cm.add_context(true, 0);
    let (routes, inputs) = setup_focus_tabs(&mut cm);
    let (gained, lost, none) =
        (vec![b"\x1b[I".to_vec()], vec![b"\x1b[O".to_vec()], vec![]);
    let pair = || (drain_inputs(&inputs[0]), drain_inputs(&inputs[1]));
    let expected = vec![
        (routes[0], "reply:false".to_string()),
        (routes[1], "reply:false".to_string()),
    ];
    assert_eq!(*rec.0.lock().unwrap(), expected);
    assert_eq!(pair(), (none.clone(), none.clone()));
    cm.set_window_focus(true);
    assert_eq!(pair(), (none.clone(), gained.clone()));
    cm.switch_to_prev();
    assert_eq!(pair(), (gained.clone(), lost.clone()));
    cm.set_window_focus(false);
    cm.set_window_focus(false);
    cm.switch_to_next();
    assert_eq!(pair(), (lost, none.clone()));
    cm.set_window_focus(true);
    assert_eq!(pair(), (none, gained));
    assert_eq!(rec.0.lock().unwrap().len(), 2);
}
