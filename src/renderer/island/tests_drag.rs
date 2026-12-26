use super::layout::TabStripLayout;
use super::Island;

fn test_island() -> Island {
    Island::new([0.5, 0.5, 0.5, 1.0], [0.9, 0.9, 0.9, 1.0], false, 240.0)
}

fn test_layout() -> TabStripLayout {
    TabStripLayout {
        left_margin: 0.0,
        tab_width: 100.0,
        tabs_width: 400.0,
    }
}

#[test]
fn remap_rotates_indices_forward_and_backward() {
    assert_eq!(Island::remap_index(1, 1, 3), 3);
    assert_eq!(Island::remap_index(2, 1, 3), 1);
    assert_eq!(Island::remap_index(3, 1, 3), 2);
    assert_eq!(Island::remap_index(0, 1, 3), 0);

    assert_eq!(Island::remap_index(3, 3, 0), 0);
    assert_eq!(Island::remap_index(0, 3, 0), 1);
    assert_eq!(Island::remap_index(1, 3, 0), 2);
    assert_eq!(Island::remap_index(2, 3, 0), 3);
}

#[test]
fn remap_tab_move_carries_picker_and_springs() {
    let mut island = test_island();
    island.color_picker_tab = Some(3);
    island.remap_tab_move(1, 3, 100.0);
    assert_eq!(island.color_picker_tab, Some(2));
    assert_eq!(island.slide_springs.len(), 2);
    assert_eq!(island.slide_springs.get(&1).unwrap().position, 100.0);
    assert_eq!(island.slide_springs.get(&2).unwrap().position, 100.0);
}

#[test]
fn drag_threshold_center_clamp_and_end_spring() {
    let mut island = test_island();
    island.start_drag(0, 10.0, 50.0);
    assert!(island.is_dragging());
    assert_eq!(island.drag_index(), None);
    assert!(!island.update_drag(52.0));
    assert!(island.update_drag(58.0));
    assert_eq!(island.drag_index(), Some(0));

    island.update_drag(200.0);
    assert_eq!(island.drag_center(&test_layout()), Some(240.0));
    island.update_drag(1000.0);
    assert_eq!(island.drag_center(&test_layout()), Some(350.0));
    island.update_drag(-500.0);
    assert_eq!(island.drag_center(&test_layout()), Some(50.0));
    island.cancel_drag();
    assert!(!island.is_dragging());

    island.start_drag(2, 0.0, 200.0);
    island.update_drag(250.0);
    island.end_drag(&test_layout());
    assert!(!island.is_dragging());
    assert_eq!(island.slide_springs.get(&2).unwrap().position, 50.0);
}
