//! ShowFPS for Horizon: a port of ShowFPS by Minecraft_duda (https://modrinth.com/mod/showfps,
//! MIT), started with Hopper and finished by hand.
//!
//! The frame rate shows in the HUD's top-left corner, coloured by speed and on a dark box;
//! three options turn the counter, its box and its colours on or off. They are on Horizon's
//! settings page, and N opens a small screen with the same switches, as in the original.

use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::{
    self, ClientHost, ClientTickPostEvent, Corner, Flow, Hooks, KeyRegistration, Registrar, RegistrationContext,
    RenderFramePreEvent, RenderGuiPostEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenRenderPostEvent, SettingSpec, Text,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

pub const ID: &str = "showfps";
const OPEN_CONFIG: &str = "open_config";

/// The three options: setting key, lang key of its label, default.
const OPTIONS: [(&str, &str, bool); 3] = [
    ("enabled", "option.showfps.enabled", true),
    ("background", "option.showfps.background", true),
    ("color_by_fps", "option.showfps.color_by_fps", true),
];

/// Font line height, in GUI pixels.
const LINE: f32 = 9.0;

/// The frame counter: frames in the second running now, and the last full second's count.
#[derive(Default)]
struct Fps {
    frames: u32,
    elapsed: f32,
    shown: u32,
}

impl Fps {
    fn frame(&mut self, dt: f32) {
        self.frames += 1;
        self.elapsed += dt;
        if self.elapsed >= 1.0 {
            self.shown = (self.frames as f32 / self.elapsed).round() as u32;
            self.frames = 0;
            self.elapsed = 0.0;
        }
    }
}

/// The colour the original gives a frame rate: red under 60, green to 120, blue above.
fn fps_color(fps: u32) -> u32 {
    match fps {
        0..60 => 0xFFFF_5555,
        60..=120 => 0xFF55_FF55,
        _ => 0xFF55_55FF,
    }
}

/// The settings screen N opens: one button per option, and Done.
struct Screen {
    widgets: Widgets,
    toggles: [WidgetId; 3],
    done: WidgetId,
    /// The screen size the buttons were laid out for.
    size: [f32; 2],
}

#[derive(Default)]
struct State {
    fps: Fps,
    screen: Option<Screen>,
}

fn state() -> MutexGuard<'static, State> {
    static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
    STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Done was pressed: the screen closes on the next tick, which may change screens.
static CLOSE: AtomicBool = AtomicBool::new(false);

fn option_on(host: &dyn ClientHost, key: &str, default: bool) -> bool {
    host.setting_bool(key).unwrap_or(default)
}

/// "Show FPS: ON", as the original's on/off buttons read.
fn toggle_label(host: &dyn ClientHost, label: &str, on: bool) -> Text {
    let name = host.text_string(&Text::translate(label, Vec::new())).unwrap_or_else(|_| label.to_string());
    Text::literal(format!("{name}: {}", if on { "ON" } else { "OFF" }))
}

impl Screen {
    fn new(host: &dyn ClientHost, size: [f32; 2]) -> Self {
        let mut widgets = Widgets::new();
        let (cx, mut y) = ((size[0] / 2.0).floor(), 50.0);
        let toggles = OPTIONS.map(|(key, label, default)| {
            let id = widgets.add_button(Button::new([cx - 75.0, y, 150.0, 20.0], toggle_label(host, label, option_on(host, key, default))));
            y += 25.0;
            id
        });
        let done = widgets.add_button(Button::new([cx - 100.0, y + 10.0, 200.0, 20.0], Text::translate("gui.done", Vec::new())));
        Self { widgets, toggles, done, size }
    }

    /// A button was pressed: flip its option, or close.
    fn pressed(&mut self, host: &dyn ClientHost, outcome: Outcome) {
        let Outcome::Pressed(id) = outcome else { return };
        if id == self.done {
            CLOSE.store(true, Ordering::Relaxed);
            return;
        }
        for (i, (key, label, default)) in OPTIONS.iter().enumerate() {
            if id == self.toggles[i] {
                let on = !option_on(host, key, *default);
                host.set_setting(ID, key, if on { "true" } else { "false" });
                if let Some(b) = self.widgets.button_mut(id) {
                    b.label = toggle_label(host, label, on);
                }
            }
        }
    }
}

fn ours(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(ID)
}

#[derive(Default)]
struct ShowFps;

#[mod_api::horizon_mod]
impl Hooks for ShowFps {
    /// The three options on Horizon's settings page, and the key that opens the small screen.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        for (key, label, default) in OPTIONS {
            let mut spec = SettingSpec::toggle(key, label, default);
            if key == "color_by_fps" {
                spec = spec.tooltip("option.showfps.color_by_fps.tooltip");
            }
            let _ = r.register_setting(spec);
        }
        r.register_key_mapping(KeyRegistration::new(OPEN_CONFIG, "key.keyboard.n").label("key.showfps.open_config"));
    }

    // Converted from src/main/java/com/minecraft_duda/showfps/client/key/ShowFPSKeyBinds.java by
    // Hopper's rules, then the screen opened by hand.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if CLOSE.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
        while host.consume_click(ID, OPEN_CONFIG) {
            if host.mod_screen_open(ID) {
                // Laid out when it is first drawn, for the screen's size.
                state().screen = None;
            }
        }
    }

    /// Each frame counts toward the second running now.
    fn render_frame_pre(&self, _host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        state().fps.frame(event.elapsed.as_secs_f32());
    }

    /// The counter, in the top-left corner; not while F3 takes that corner (F1 hides the HUD).
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !option_on(host, "enabled", true) || !host.native_corner_shown(Corner::TopLeft) {
            return;
        }
        let fps = state().fps.shown;
        let text = format!("{fps} FPS");
        let color = if option_on(host, "color_by_fps", true) { fps_color(fps) } else { 0xFFFF_FFFF };
        let draw = &mut *event.draw;
        let width = draw.text_width(&text);
        let (x, y) = event.corners.place(Corner::TopLeft, width + 4.0, LINE + 4.0);
        if option_on(host, "background", true) {
            draw.fill([x, y, width + 4.0, LINE + 4.0], 0x8000_0000);
        }
        draw.text(&text, [x + 2.0, y + 2.0], color, true);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !ours(host) {
            return;
        }
        let size = [event.screen.rect[2].max(1.0), event.screen.rect[3].max(1.0)];
        let mut s = state();
        if s.screen.as_ref().is_none_or(|sc| sc.size != size) {
            s.screen = Some(Screen::new(host, size));
        }
        let Some(screen) = s.screen.as_mut() else { return };
        let draw = &mut *event.draw;
        let title = host.text_string(&Text::translate("screen.showfps.config", Vec::new())).unwrap_or_default();
        let w = draw.text_width(&title);
        draw.text(&title, [((size[0] - w) / 2.0).floor(), 20.0], 0xFFFF_FFFF, true);
        let _ = screen.widgets.draw(draw, host, event.screen.mouse);
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        let mut s = state();
        let Some(screen) = s.screen.as_mut() else { return Flow::Continue };
        let outcome = screen.widgets.mouse_pressed(host, event.screen.mouse, event.button, event.modifiers);
        screen.pressed(host, outcome);
        if outcome.handled() { Flow::Cancel } else { Flow::Continue }
    }

    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonReleasedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        let handled = state().screen.as_mut().is_some_and(|sc| sc.widgets.mouse_released(event.button).handled());
        if handled { Flow::Cancel } else { Flow::Continue }
    }

    /// Enter or Space on a focused button presses it; Escape closes the screen as usual.
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        let mut s = state();
        let Some(screen) = s.screen.as_mut() else { return Flow::Continue };
        let outcome = screen.widgets.key_pressed(host, event.key, event.modifiers);
        screen.pressed(host, outcome);
        if outcome.handled() { Flow::Cancel } else { Flow::Continue }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_follow_the_original() {
        assert_eq!(fps_color(30), 0xFFFF_5555);
        assert_eq!(fps_color(60), 0xFF55_FF55);
        assert_eq!(fps_color(120), 0xFF55_FF55);
        assert_eq!(fps_color(144), 0xFF55_55FF);
    }

    #[test]
    fn counts_frames_per_second() {
        let mut f = Fps::default();
        for _ in 0..3 {
            f.frame(0.25);
        }
        assert_eq!(f.shown, 0);
        f.frame(0.25);
        assert_eq!(f.shown, 4);
    }
}
