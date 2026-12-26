use super::{ContextDimension, ContextGrid, ContextGridItem, PanelImages};
use crate::context::Context;
use terminal_backend::config::layout::Margin;
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    #[inline]
    pub fn current_item(&self) -> Option<&ContextGridItem<T>> {
        self.inner.get(&self.current)
    }

    pub fn current(&self) -> &Context<T> {
        if let Some(item) = self.inner.get(&self.current) {
            return &item.val;
        }
        self.fallback_context()
    }

    fn fallback_context(&self) -> &Context<T> {
        log::error!("Current key {:?} not found in grid", self.current);
        if let Some(item) = self.root.and_then(|root| self.inner.get(&root)) {
            return &item.val;
        }
        panic!("Grid is in an invalid state - no contexts available");
    }

    #[inline]
    pub fn current_mut(&mut self) -> &mut Context<T> {
        if !self.inner.contains_key(&self.current) {
            log::error!("Current key {:?} not found in grid", self.current);
            if let Some(root) = self.root {
                self.current = root;
            } else if let Some(&first_key) = self.inner.keys().next() {
                self.current = first_key;
                self.root = Some(first_key);
            } else {
                panic!("Grid is in an invalid state - no contexts available");
            }
        }
        let current_key = self.current;
        &mut self
            .inner
            .get_mut(&current_key)
            .expect(
                "Grid is in an invalid state - current key not found after fix attempt",
            )
            .val
    }

    pub fn current_context_with_computed_dimension(&self) -> (&Context<T>, Margin) {
        if self.inner.len() <= 1 {
            return (self.current(), self.scaled_margin);
        }
        let Some(current_item) = self.inner.get(&self.current) else {
            return (self.fallback_context(), self.scaled_margin);
        };
        let [abs_x, abs_y, _, _] = current_item.layout_rect;
        let margin = Margin {
            left: self.scaled_margin.left + abs_x,
            top: self.scaled_margin.top + abs_y,
            right: self.scaled_margin.right,
            bottom: self.scaled_margin.bottom,
        };
        (&current_item.val, margin)
    }

    #[inline]
    pub fn grid_dimension(&self) -> ContextDimension {
        let Some(current_item) = self.inner.get(&self.current) else {
            log::error!("Current key {:?} not found in grid", self.current);
            return ContextDimension::default();
        };
        let dim = current_item.val.dimension;
        let scale = dim.dimension.scale;
        let unscaled_margin = if scale > 0.0 {
            Margin::new(
                self.scaled_margin.top / scale,
                self.scaled_margin.right / scale,
                self.scaled_margin.bottom / scale,
                self.scaled_margin.left / scale,
            )
        } else {
            self.scaled_margin
        };
        ContextDimension::build(
            (self.width, self.height),
            (dim.dimension, dim.cell),
            dim.line_height,
            dim.font_size,
            unscaled_margin,
        )
    }

    #[inline]
    pub fn remove_from_sugarloaf(&self, images: &mut impl PanelImages) {
        for item in self.inner.values() {
            images.clear_image_overlays_for(item.val.rich_text_id);
            images.remove_route_images(item.val.route_id);
        }
    }
}
