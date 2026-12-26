use super::ContextDimension;
use crate::context::Context;
use terminal_backend::crosswords::grid::Dimensions;
use terminal_backend::event::EventListener;

type GridKey = (usize, usize, u32, u32);

fn grid_key(dimension: &ContextDimension) -> GridKey {
    (
        dimension.columns(),
        dimension.screen_lines(),
        dimension.square_width().to_bits(),
        dimension.square_height().to_bits(),
    )
}

pub struct ContextGridItem<T: EventListener> {
    pub val: Context<T>,
    pub layout_rect: [f32; 4],
    applied_rect: [f32; 4],
    applied_grid: Option<GridKey>,
    winsize_pending: bool,
}

impl<T: EventListener> ContextGridItem<T> {
    pub fn new(context: Context<T>) -> Self {
        let dimension = context.dimension;
        Self {
            applied_rect: [0.0, 0.0, dimension.width, dimension.height],
            applied_grid: Some(grid_key(&dimension)),
            winsize_pending: false,
            val: context,
            layout_rect: [0.0; 4],
        }
    }

    pub(super) fn push_layout(&mut self, mid_drag: bool) {
        let moved = self.applied_rect != self.layout_rect;
        let resized = self.applied_rect[2..] != self.layout_rect[2..];
        self.applied_rect = self.layout_rect;
        let key = grid_key(&self.val.dimension);
        let reflowed = self.applied_grid != Some(key);
        if moved || reflowed {
            self.val.renderable_content.pending_update.set_dirty();
        }

        if reflowed {
            self.applied_grid = Some(key);
            self.val.terminal.lock().resize::<ContextDimension>(self.val.dimension);
            self.send_winsize();
        } else if resized || self.winsize_pending {
            if mid_drag {
                self.winsize_pending = true;
            } else {
                self.send_winsize();
            }
        }
    }

    fn send_winsize(&mut self) {
        let winsize = crate::renderer::utils::terminal_dimensions(&self.val.dimension);
        let _ = self.val.messenger.send_resize(winsize);
        self.winsize_pending = false;
    }

    pub(super) fn flush_winsize(&mut self) {
        if self.winsize_pending {
            self.send_winsize();
        }
    }

    #[inline]
    pub fn context(&self) -> &Context<T> {
        &self.val
    }

    #[inline]
    pub fn context_mut(&mut self) -> &mut Context<T> {
        &mut self.val
    }
}
