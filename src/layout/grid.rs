use super::grid_taffy::{panel_style_for, root_style_for};
use super::{BorderConfig, ContextGridItem, GridId};
use crate::context::Context;
use rustc_hash::FxHashMap;
use taffy::{NodeId, TaffyTree};
use terminal_backend::config::layout::{Margin, Panel};
use terminal_backend::event::EventListener;

pub struct ContextGrid<T: EventListener> {
    pub width: f32,
    pub height: f32,
    pub current: NodeId,
    pub scaled_margin: Margin,
    pub custom_title: Option<String>,
    pub custom_color: Option<[f32; 4]>,
    pub bell: bool,
    pub(super) scale: f32,
    pub(super) inner: FxHashMap<NodeId, ContextGridItem<T>>,
    pub root: Option<NodeId>,
    pub(super) panel_config: Panel,
    pub(super) tree: TaffyTree<()>,
    pub(super) root_node: NodeId,
    pub(super) border_config: BorderConfig,
    id: GridId,
    pub(super) shape: u64,
}

impl<T: EventListener> ContextGrid<T> {
    pub fn new(
        context: Context<T>,
        scaled_margin: Margin,
        border_color: [f32; 4],
        _border_active_color: [f32; 4],
        panel_config: Panel,
    ) -> Self {
        let (id, dim) = (context.route_id, context.dimension);
        let (width, height, scale) = (dim.width, dim.height, dim.dimension.scale);
        let avail_w = width - scaled_margin.left - scaled_margin.right;
        let avail_h = height - scaled_margin.top - scaled_margin.bottom;

        let mut tree: TaffyTree<()> = TaffyTree::new();
        let root_node = tree
            .new_leaf(root_style_for(&panel_config, scale, avail_w, avail_h))
            .expect("Failed to create root node");
        let panel_node = tree
            .new_leaf(panel_style_for(&panel_config, scale))
            .expect("Failed to create panel node");
        tree.add_child(root_node, panel_node).expect("Failed to add child");

        let mut inner = FxHashMap::default();
        inner.insert(panel_node, ContextGridItem::new(context));
        let border_config = BorderConfig { width: panel_config.border_width, color: border_color };
        let mut grid = Self {
            inner, current: panel_node, scaled_margin, custom_title: None, custom_color: None,
            bell: false, scale, width, height, root: Some(panel_node), panel_config, tree,
            root_node, border_config, id: GridId(id), shape: 0,
        };
        grid.calculate_positions();
        grid
    }

    #[inline]
    pub fn id(&self) -> GridId {
        self.id
    }

    #[inline]
    pub fn shape(&self) -> u64 {
        self.shape
    }

    #[inline]
    pub fn get_by_route_id(&mut self, route_id: usize) -> Option<&mut ContextGridItem<T>> {
        self.inner.values_mut().find(|item| item.val.route_id == route_id)
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn panel_count(&self) -> usize {
        self.inner.len()
    }

    pub fn should_draw_borders(&self) -> bool {
        self.panel_count() > 1
    }

    #[inline]
    pub fn get_scaled_margin(&self) -> Margin {
        self.scaled_margin
    }
}
