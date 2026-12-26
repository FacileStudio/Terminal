use crate::layout::ContextDimension;
use std::sync::Mutex;
use std::time::Instant;
use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

static START_TIME: Mutex<Option<Instant>> = Mutex::new(None);

const LOGO_DEPTH: f32 = 0.1;
const LOGO_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

fn draw_logo(
    sugarloaf: &mut Sugarloaf,
    center: (f32, f32),
    radius: f32,
    mouth_angle: f32,
) {
    let (cx, cy) = center;
    let segments = 60;
    let mut points = Vec::with_capacity(segments + 3);
    let arc_span = 360.0 - 2.0 * mouth_angle;

    points.push((cx, cy));
    for i in 0..=segments {
        let angle = mouth_angle + (arc_span * i as f32 / segments as f32);
        let radians = angle * std::f32::consts::PI / 180.0;
        points.push((cx + radius * radians.cos(), cy + radius * radians.sin()));
    }
    points.push((cx, cy));

    sugarloaf.polygon(&points, LOGO_DEPTH, LOGO_COLOR);
}

fn current_mouth_angle() -> f32 {
    let now = Instant::now();
    let start = {
        let mut guard = START_TIME.lock().unwrap();
        *guard.get_or_insert(now)
    };
    let cycle = now.duration_since(start).as_secs_f32() % 3.0;
    if cycle <= 2.7 {
        return 45.0;
    }
    let blink_t = (cycle - 2.7) / 0.3;
    if blink_t < 0.5 {
        45.0 * (1.0 - blink_t * 2.0)
    } else {
        45.0 * (blink_t - 0.5) * 2.0
    }
}

fn draw_footer(sugarloaf: &mut Sugarloaf, logical_height: f32) {
    let ui = sugarloaf.text_mut();
    ui.draw(
        20.0,
        logical_height - 50.0,
        "press enter",
        &DrawOpts {
            font_size: 14.0,
            color: [255, 255, 255, 255],
            ..DrawOpts::default()
        },
    );
    let path = terminal_backend::config::config_file_path();
    ui.draw(
        20.0,
        logical_height - 30.0,
        &path.display().to_string(),
        &DrawOpts {
            font_size: 14.0,
            color: [128, 128, 128, 255],
            ..DrawOpts::default()
        },
    );
}

#[inline]
pub fn screen(sugarloaf: &mut Sugarloaf, context_dimension: &ContextDimension) {
    let layout = sugarloaf.window_size();
    let scale = context_dimension.dimension.scale;
    let logical_width = layout.width / scale;
    let logical_height = layout.height / scale;

    sugarloaf.rect(
        None,
        0.0,
        0.0,
        logical_width,
        layout.height,
        [0.0, 0.0, 0.0, 1.0],
        0.0,
        0,
    );

    let center_x = logical_width / 2.0;
    let center_y = logical_height / 2.0;
    let mouth_angle = current_mouth_angle();
    let radius = 40.0;
    let gap = 2.0;

    draw_logo(sugarloaf, (center_x - radius - gap, center_y), radius, mouth_angle);
    draw_logo(sugarloaf, (center_x + radius + gap, center_y), radius, mouth_angle);
    draw_footer(sugarloaf, logical_height);
}
