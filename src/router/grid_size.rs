use crate::router::window::{DEFAULT_MINIMUM_WINDOW_HEIGHT, DEFAULT_MINIMUM_WINDOW_WIDTH};
use terminal_window::dpi::{PhysicalPosition, PhysicalSize};
use terminal_window::event_loop::ActiveEventLoop;

pub fn centered_position(
    event_loop: &ActiveEventLoop,
    width: u32,
    height: u32,
) -> Option<PhysicalPosition<i32>> {
    let monitor = event_loop.primary_monitor()?;
    let monitor_size = monitor.size();
    let monitor_pos = monitor.position();
    let x = monitor_pos.x + (monitor_size.width as i32 - width as i32) / 2;
    let y = monitor_pos.y + (monitor_size.height as i32 - height as i32) / 2;
    Some(PhysicalPosition::new(x, y))
}

fn axis_physical_size(
    count: Option<u16>,
    cell_stride: u32,
    extra_logical: f32,
    scale: f32,
    fallback: u32,
) -> u32 {
    let scale_u32 = scale.round().max(1.0) as u32;
    match count {
        Some(n) if n > 0 => {
            let raw = n as u32 * cell_stride + (extra_logical * scale) as u32;
            raw.next_multiple_of(scale_u32)
        }
        _ => fallback,
    }
}

pub fn compute_window_size_from_grid(
    columns: Option<u16>,
    rows: Option<u16>,
    panel: &terminal_backend::config::layout::Panel,
    dim: &crate::layout::ContextDimension,
    window_size: PhysicalSize<u32>,
) -> (u32, u32) {
    let scale = dim.dimension.scale;
    let extra_w = dim.margin.left
        + dim.margin.right
        + panel.padding.left
        + panel.padding.right
        + panel.margin.left
        + panel.margin.right;
    let extra_h = dim.margin.top
        + dim.margin.bottom
        + panel.padding.top
        + panel.padding.bottom
        + panel.margin.top
        + panel.margin.bottom;

    let physical_width =
        axis_physical_size(columns, dim.cell.cell_width, extra_w, scale, window_size.width);
    let physical_height =
        axis_physical_size(rows, dim.cell.cell_height, extra_h, scale, window_size.height);

    let min_w = (DEFAULT_MINIMUM_WINDOW_WIDTH as f32 * scale).ceil() as u32;
    let min_h = (DEFAULT_MINIMUM_WINDOW_HEIGHT as f32 * scale).ceil() as u32;

    (physical_width.max(min_w), physical_height.max(min_h))
}

#[cfg(test)]
#[path = "grid_size_tests.rs"]
mod tests;
