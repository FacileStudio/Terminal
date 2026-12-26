use super::super::*;
use crate::layout::PanelImages;
use terminal_backend::event::{VoidListener, WindowId};

#[derive(Default)]
pub(super) struct Images {
    pub(super) cleared: Vec<usize>,
    pub(super) removed_routes: Vec<usize>,
}

impl PanelImages for Images {
    fn clear_image_overlays_for(&mut self, rich_text_id: usize) {
        self.cleared.push(rich_text_id);
    }

    fn remove_route_images(&mut self, route_id: usize) {
        self.removed_routes.push(route_id);
    }
}

pub(super) fn manager() -> ContextManager<VoidListener> {
    let mut cm = ContextManager::start_with_capacity(5, VoidListener {}, WindowId::from(0)).unwrap();
    cm.resize_all_grids(1200.0, 800.0);
    cm
}

fn sorted(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v
}

#[test]
fn closing_a_split_releases_only_that_pane() {
    let mut cm = manager();
    cm.split(7, false);
    assert_eq!(cm.current_grid_len(), 2);
    let route = cm.current().route_id;
    let kept = cm
        .current_grid()
        .contexts()
        .values()
        .find(|item| item.val.rich_text_id != 7)
        .map(|item| item.val.route_id)
        .unwrap();

    let mut images = Images::default();
    cm.remove_current_grid(&mut images);
    assert_eq!((images.cleared, images.removed_routes), (vec![7], vec![route]));
    assert_eq!((cm.current_grid_len(), cm.current().route_id), (1, kept));
}

#[test]
fn closing_a_tab_releases_every_pane_in_it() {
    let mut cm = manager();
    cm.add_context(true, 1);
    cm.split(2, true);
    assert_eq!(cm.len(), 2);
    let routes: Vec<usize> =
        cm.current_grid().contexts().values().map(|i| i.val.route_id).collect();

    let mut images = Images::default();
    cm.close_current_context(&mut images);
    assert_eq!(sorted(images.cleared), vec![1, 2]);
    assert_eq!(sorted(images.removed_routes), sorted(routes));
    assert_eq!((cm.len(), cm.current().rich_text_id), (1, 0));
}

#[test]
fn switching_tabs_clears_overlays_of_the_tabs_not_shown() {
    let mut cm = manager();
    cm.add_context(true, 1);
    cm.add_context(true, 2);
    cm.select_tab(1);
    let mut images = Images::default();
    cm.keep_only_active_context_visible(&mut images);
    assert_eq!(sorted(images.cleared), vec![0, 2]);
    assert!(images.removed_routes.is_empty());
}

#[test]
fn closing_unfocused_tabs_releases_their_panes_and_keeps_the_current() {
    let mut cm = manager();
    cm.add_context(true, 1);
    cm.add_context(true, 2);
    cm.select_tab(1);
    let routes: Vec<usize> =
        [0, 2].iter().map(|&tab| cm.contexts[tab].current().route_id).collect();
    let mut images = Images::default();
    cm.close_unfocused_tabs(&mut images);
    assert_eq!(sorted(images.cleared), vec![0, 2]);
    assert_eq!(sorted(images.removed_routes), sorted(routes));
    assert_eq!((cm.len(), cm.current().rich_text_id), (1, 1));
}
