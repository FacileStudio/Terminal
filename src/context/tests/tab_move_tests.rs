use super::super::*;
use crate::event::VoidListener;

fn five_tabs() -> ContextManager<VoidListener> {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    for _ in 0..4 {
        cm.add_context(false, 0);
    }
    cm
}

#[test]
fn test_switch_to_next() {
    let mut cm = five_tabs();
    assert_eq!((cm.len(), cm.current_index), (5, 0));
    for expected in [1, 2, 3, 4, 0, 1] {
        cm.switch_to_next();
        assert_eq!(cm.current_index, expected);
    }
}

#[test]
fn test_move_current_to_next() {
    let mut cm = five_tabs();
    cm.current_mut().rich_text_id = 1;
    assert_eq!((cm.len(), cm.current_index, cm.current().rich_text_id), (5, 0, 1));
    for expected in [1, 2, 3, 4, 0, 1] {
        cm.move_current_to_next();
        assert_eq!((cm.current_index, cm.current().rich_text_id), (expected, 1));
    }
}

#[test]
fn test_move_current_to_prev() {
    let mut cm = five_tabs();
    cm.current_mut().rich_text_id = 1;
    assert_eq!((cm.len(), cm.current_index, cm.current().rich_text_id), (5, 0, 1));
    for expected in [4, 3, 2, 1, 0, 4] {
        cm.move_current_to_prev();
        assert_eq!((cm.current_index, cm.current().rich_text_id), (expected, 1));
    }
}

#[test]
fn test_move_current_tab_to() {
    let mut cm = five_tabs();
    for i in 0..5 {
        cm.set_current(i);
        cm.current_mut().rich_text_id = i;
    }
    let order = |cm: &mut ContextManager<VoidListener>| -> Vec<usize> {
        (0..5)
            .map(|i| {
                cm.set_current(i);
                cm.current().rich_text_id
            })
            .collect()
    };
    cm.set_current(1);
    cm.move_current_tab_to(3);
    assert_eq!((cm.current_index, cm.current().rich_text_id), (3, 1));
    assert_eq!(order(&mut cm), vec![0, 2, 3, 1, 4]);

    cm.set_current(3);
    cm.move_current_tab_to(0);
    assert_eq!((cm.current_index, cm.current().rich_text_id), (0, 1));
    assert_eq!(order(&mut cm), vec![1, 0, 2, 3, 4]);

    cm.set_current(2);
    cm.move_current_tab_to(2);
    cm.move_current_tab_to(5);
    assert_eq!(cm.current_index, 2);
    assert_eq!(order(&mut cm), vec![1, 0, 2, 3, 4]);
}
