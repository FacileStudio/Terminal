use super::{BorderDrag, ContextManager, DragStep};
use crate::layout::{BorderDirection, GridId, ResizeState};
use terminal_backend::config::layout::Margin;
use terminal_backend::event::EventListener;
use terminal_backend::sugarloaf::Rect;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    fn tab_index_for_grid(&self, id: GridId) -> Option<usize> {
        self.contexts.iter().position(|grid| grid.id() == id)
    }

    pub fn begin_border_drag(&mut self, x: f32, y: f32) -> Option<BorderDirection> {
        let grid = &self.contexts[self.current_index];
        let border = grid.find_border_at_position(x, y)?;
        let start_pos = match border.direction {
            BorderDirection::Vertical => x,
            BorderDirection::Horizontal => y,
        };
        let original_sizes = (
            grid.get_panel_size(border.left_or_top, border.direction),
            grid.get_panel_size(border.right_or_bottom, border.direction),
        );
        self.border_drag = Some(BorderDrag {
            grid: grid.id(),
            shape: grid.shape(),
            state: ResizeState { border, start_pos, original_sizes },
        });
        Some(border.direction)
    }

    pub fn drag_border_to(&mut self, x: f32, y: f32) -> Option<DragStep> {
        let drag = *self.border_drag.as_ref()?;
        let state = drag.state;
        let direction = state.border.direction;
        let current_pos = match direction {
            BorderDirection::Vertical => x,
            BorderDirection::Horizontal => y,
        };
        let Some(tab) = self.tab_index_for_grid(drag.grid) else {
            return Some(DragStep { direction, visible: false });
        };
        let visible = tab == self.current_index;
        let grid = &mut self.contexts[tab];
        if grid.shape() == drag.shape {
            grid.resize_border(&state.border, state.original_sizes, current_pos - state.start_pos);
        }
        Some(DragStep { direction, visible })
    }

    pub fn end_border_drag(&mut self) -> bool {
        let Some(drag) = self.border_drag.take() else {
            return false;
        };
        match self.tab_index_for_grid(drag.grid) {
            Some(tab) => self.contexts[tab].end_border_resize(),
            None => {
                for grid in self.contexts.iter_mut() {
                    grid.end_border_resize();
                }
            }
        }
        true
    }

    #[inline]
    pub fn resize_all_grids(&mut self, width: f32, height: f32) {
        for context_grid in self.contexts.iter_mut() {
            context_grid.resize(width, height);
        }
    }

    #[inline]
    pub fn get_panel_borders(&self) -> Vec<Rect> {
        self.contexts[self.current_index].get_panel_borders()
    }

    #[inline]
    pub fn get_current_grid_scaled_margin(&self) -> Margin {
        self.contexts[self.current_index].get_scaled_margin()
    }
}
