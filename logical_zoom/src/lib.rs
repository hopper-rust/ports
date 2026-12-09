//! Logical Zoom for Horizon: a port of Logical Zoom (https://modrinth.com/mod/logical-zoom), started with Hopper.
//!
//! Hold the zoom key (C by default) to zoom in. While zoomed, the camera turns smoothly
//! (the cinematic camera) and, in first person, the hands are hidden. Letting go of the key
//! puts everything back: the options themselves are never changed.

use mod_api::client::camera::CameraType;
use mod_api::{
    self, CalculatePlayerTurnEvent, ClientHost, Flow, Hooks, KeyRegistration, Registrar,
    RegistrationContext, RenderHandEvent, Zoom, ZoomEvent,
};

pub const ID: &str = "logical_zoom";

/// The original's zoom level: the view is scaled by 1 / 0.23, about 4.3 times.
const ZOOM_LEVEL: f32 = 0.23;

#[derive(Default)]
struct LogicalZoom;

fn zooming(host: &dyn ClientHost) -> bool {
    host.is_down(ID, "zoom")
}

#[mod_api::horizon_mod]
impl Hooks for LogicalZoom {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new("zoom", "key.keyboard.c").label("key.logical_zoom.zoom"),
        );
    }

    fn zoom(&self, host: &dyn ClientHost, _event: &mut ZoomEvent) -> Option<Zoom> {
        zooming(host).then_some(Zoom {
            factor: 1.0 / ZOOM_LEVEL,
            smooth: false,
            turn: 1.0,
        })
    }

    fn calculate_player_turn(&self, host: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        if zooming(host) {
            event.cinematic_camera_enabled = true;
        }
    }

    fn render_hand(&self, host: &dyn ClientHost, _event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if zooming(host) && host.camera_type() == CameraType::FirstPerson {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
