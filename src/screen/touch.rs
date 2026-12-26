use std::collections::hash_map::RandomState;
use std::time::Instant;
use std::{collections::HashSet, mem};

use terminal_window::dpi::PhysicalPosition;
use terminal_window::event::{ElementState, MouseButton, Touch, TouchPhase};

use crate::bindings::FontSizeAction;
use crate::event::ClickState;
use crate::router::Route;

#[derive(Debug, Default)]
pub enum TouchPurpose {
    #[default]
    None,
    Select(Touch),
    Scroll(Touch),
    Zoom(TouchZoom),
    Tap(Touch),
    Invalid(HashSet<u64, RandomState>),
}

const FONT_SIZE_STEP: f32 = 1.00;
const TOUCH_ZOOM_FACTOR: f32 = 1.0;
pub const MAX_TAP_DISTANCE: f64 = 5.;

#[derive(Debug)]
pub struct TouchZoom {
    slots: (Touch, Touch),
    fractions: f32,
}

impl TouchZoom {
    pub fn new(slots: (Touch, Touch)) -> Self {
        Self {
            slots,
            fractions: Default::default(),
        }
    }

    pub fn font_delta(&mut self, slot: Touch) -> f32 {
        let dist = |s: &(Touch, Touch)| {
            let dx = s.0.location.x - s.1.location.x;
            let dy = s.0.location.y - s.1.location.y;
            dx.hypot(dy) as f32
        };
        let old_distance = dist(&self.slots);

        if slot.id == self.slots.0.id {
            self.slots.0 = slot;
        } else {
            self.slots.1 = slot;
        }

        let delta = (dist(&self.slots) - old_distance) * TOUCH_ZOOM_FACTOR + self.fractions;
        let font_delta =
            (delta.abs() / FONT_SIZE_STEP).floor() * FONT_SIZE_STEP * delta.signum();
        self.fractions = delta - font_delta;

        font_delta
    }

    pub fn slots(&self) -> HashSet<u64, RandomState> {
        let mut set = HashSet::default();
        set.insert(self.slots.0.id);
        set.insert(self.slots.1.id);
        set
    }
}

#[inline]
pub fn on_touch(
    route: &mut Route,
    touch: Touch,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
) {
    match touch.phase {
        TouchPhase::Started => on_touch_start(route, touch),
        TouchPhase::Moved => on_touch_motion(route, touch, clipboard),
        TouchPhase::Ended | TouchPhase::Cancelled => {
            on_touch_end(route, touch, clipboard)
        }
    }
}

#[inline]
fn on_touch_start(route: &mut Route, touch: Touch) {
    let touch_purpose = route.window.screen.touch_purpose();
    *touch_purpose = match mem::take(touch_purpose) {
        TouchPurpose::None => TouchPurpose::Tap(touch),
        TouchPurpose::Tap(start) => TouchPurpose::Zoom(TouchZoom::new((start, touch))),
        TouchPurpose::Zoom(zoom) => TouchPurpose::Invalid(zoom.slots()),
        TouchPurpose::Scroll(event) | TouchPurpose::Select(event) => {
            let mut set = HashSet::default();
            set.insert(event.id);
            TouchPurpose::Invalid(set)
        }
        TouchPurpose::Invalid(mut slots) => {
            slots.insert(touch.id);
            TouchPurpose::Invalid(slots)
        }
    };
}

fn simulate_tap_click(
    route: &mut Route,
    location: PhysicalPosition<f64>,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
    release: bool,
) {
    let layout = route.window.screen.sugarloaf.window_size();
    let screen = &mut route.window.screen;
    screen.mouse.x = location.x.clamp(0.0, layout.width.into());
    screen.mouse.y = location.y.clamp(0.0, layout.height.into());
    screen.mouse.last_click_timestamp = Instant::now();
    screen.mouse.last_click_button = MouseButton::Left;
    screen.mouse.click_state = ClickState::Click;
    screen.mouse.left_button_state = ElementState::Pressed;
    let pos = screen.mouse_position(0);
    screen.on_left_click(pos, clipboard);
    if release {
        screen.mouse.click_state = ClickState::None;
        screen.mouse.left_button_state = ElementState::Released;
    }
}

#[inline]
fn on_touch_motion(
    route: &mut Route,
    touch: Touch,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
) {
    match route.window.screen.touch_purpose() {
        TouchPurpose::Tap(start) => {
            let start = *start;
            if (touch.location.x - start.location.x).abs() > MAX_TAP_DISTANCE {
                *route.window.screen.touch_purpose() = TouchPurpose::Select(start);
                simulate_tap_click(route, start.location, clipboard, false);
                on_touch_motion(route, touch, clipboard);
            } else if (touch.location.y - start.location.y).abs() > MAX_TAP_DISTANCE {
                *route.window.screen.touch_purpose() = TouchPurpose::Scroll(start);
                on_touch_motion(route, touch, clipboard);
            }
        }
        TouchPurpose::Zoom(zoom) => {
            let delta = zoom.font_delta(touch);
            let action = if delta >= 0. { FontSizeAction::Increase } else { FontSizeAction::Decrease };
            route.window.screen.change_font_size(action);
        }
        TouchPurpose::Scroll(last_touch) => {
            let delta_y = touch.location.y - last_touch.location.y;
            *route.window.screen.touch_purpose() = TouchPurpose::Scroll(touch);
            route.window.screen.scroll(0., delta_y);
        }
        TouchPurpose::Select(_) => {
            let layout = route.window.screen.sugarloaf.window_size();
            route.window.screen.mouse.x = touch.location.x.clamp(0.0, layout.width.into());
            route.window.screen.mouse.y = touch.location.y.clamp(0.0, layout.height.into());
        }
        TouchPurpose::None | TouchPurpose::Invalid(_) => (),
    }
}

#[inline]
fn on_touch_end(
    route: &mut Route,
    touch: Touch,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
) {
    on_touch_motion(route, touch, clipboard);

    let touch_purpose = route.window.screen.touch_purpose();
    match touch_purpose {
        TouchPurpose::Tap(start) => {
            let location = start.location;
            *touch_purpose = Default::default();
            simulate_tap_click(route, location, clipboard, true);
        }
        TouchPurpose::Zoom(zoom) => {
            let mut slots = zoom.slots();
            slots.remove(&touch.id);
            *touch_purpose = TouchPurpose::Invalid(slots);
        }
        TouchPurpose::Invalid(slots) => {
            slots.remove(&touch.id);
            if slots.is_empty() {
                *touch_purpose = Default::default();
            }
        }
        TouchPurpose::Select(_) => {
            *touch_purpose = Default::default();
            route.window.screen.mouse.click_state = ClickState::None;
            route.window.screen.mouse.left_button_state = ElementState::Released;
        }
        TouchPurpose::Scroll(_) => *touch_purpose = Default::default(),
        TouchPurpose::None => (),
    }
}
