use std::time::{Duration, Instant};

use buoyant::{
    app::{App, Harness},
    event::Event,
    primitives::Size,
    render_target::{EmbeddedGraphicsRenderTarget, RenderTarget as _},
};
use embedded_touch::traits::TouchInputDevice;
use unwrap_infallible::UnwrapInfallible;

use crate::{driver::DisplayTouchDriver, view::ui::root_view};

mod color;
mod font;
mod image;
mod spacing;
mod ui;

pub use ui::{AppState, MAX_ITEMS};

/// Target frames per second
///
/// The display can do 60 FPS, but to avoid unnecessary CPU usage, we limit to
/// 30 FPS
const FPS: u32 = 30;

/// Target frames per second during autonomous mode
///
/// We don't want to hog the CPU during auton
const FPS_AUTON: u32 = 10;

const FRAME_DURATION: Duration = Duration::from_micros(1_000_000 / FPS as u64);
const FRAME_DURATION_AUTON: Duration = Duration::from_micros(1_000_000 / FPS_AUTON as u64);

/// Minimum duration in between frames
///
/// To avoid hogging the executor, we ensure at least this much time passes
/// between frames
const MIN_FRAME_GAP: Duration = Duration::from_millis(5);

pub async fn run(display: vexide::display::Display, app_state: AppState) {
    // DISPLAY RENDERING SETUP

    // Initialize display driver, which maps DrawTarget calls to the vexide Display API
    let mut display_driver = vexide_embedded_graphics::DisplayDriver::new(display);
    // Initialize another display to use for refreshing the screen
    let mut display = unsafe {
        // SAFETY: Technically, creating multiple Display instances is not good,
        // but in practice, the VEX SDK doesn't specify what a "display" instance
        // itself is, so creating multiple instances that all refer to the
        // same underlying hardware is okay.
        vexide::display::Display::new()
    };
    display.set_render_mode(vexide::display::RenderMode::DoubleBuffered);
    // Create a new buoyant render target
    let mut target =
        EmbeddedGraphicsRenderTarget::new_hinted(&mut display_driver, color::M3_BACKGROUND);

    // DISPLAY TOUCH SETUP
    let mut touch_display = unsafe { vexide::display::Display::new() };
    let mut touch = DisplayTouchDriver::new(&mut touch_display);

    // APPLICATION STATE SETUP
    let mut app: App<_, _, _> = App::new(
        app_state,
        Size::new(
            vexide::display::Display::HORIZONTAL_RESOLUTION as u32,
            vexide::display::Display::VERTICAL_RESOLUTION as u32,
        ),
        root_view,
    );
    app.focus_forward();

    // Application start time for animations
    let app_start = Instant::now();

    // Store the last external state to detect changes
    let mut last_calibrating = app.state().interface.calibrating_calibrating();
    let mut last_mode = vexide::competition::mode();
    loop {
        let frame_start = Instant::now();

        app.set_time(app_start.elapsed());

        // Handle events
        touch
            .touches()
            .unwrap_infallible()
            .into_iter()
            .map(|e| Event::Touch(e.clone()))
            .for_each(|event| {
                app.send(event);
            });

        if app.should_redraw() || target.clear_animation_status() {
            app.render_animated(&mut target, &color::M3_BACKGROUND);
            display.render();
            target.clear(color::M3_BACKGROUND);
        }

        // Update state
        let current_calibrating = app.state().interface.calibrating_calibrating();
        if current_calibrating != last_calibrating {
            last_calibrating = current_calibrating;
            app.state_mut().gyro_calibrating = current_calibrating;
        }
        let current_mode = vexide::competition::mode();
        if current_mode != last_mode {
            last_mode = current_mode;
            if current_mode == vexide::competition::CompetitionMode::Autonomous {
                // Switch to confirmed screen in autonomous mode, since
                // that means that the match has started
                app.state_mut().screen = crate::view::ui::Screen::Confirmed;
            }
        }

        // Throttle to maintain constant FPS and to avoid a hot loop.
        let elapsed = frame_start.elapsed();
        let sleep_time = Duration::max(
            if current_mode == vexide::competition::CompetitionMode::Autonomous {
                FRAME_DURATION_AUTON
            } else {
                FRAME_DURATION
            }
            .saturating_sub(elapsed),
            MIN_FRAME_GAP,
        );
        vexide::time::sleep(sleep_time).await;
    }
}
