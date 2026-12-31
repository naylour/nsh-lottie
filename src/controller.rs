//! Imperative playback controller backed by an NSH [`ElementRef`].

use nsh_core::prelude::{ElementRef, element_ref};
use serde_json::{Value, json};

use crate::options::{RenderMode, RepeatCount, RepeatMode, Segment, clamp_unit};

/// `Copy` handle for sending imperative commands to a mounted Lottie player.
///
/// Create one with [`LottieController::new`] inside an NSH component and attach
/// it via [`Lottie::controller`](crate::Lottie::controller). Commands issued
/// while no element carries the handle are safely ignored.
#[derive(Clone, Copy)]
pub struct LottieController {
    element: ElementRef,
}

impl LottieController {
    /// Allocates a new controller bound to the current NSH reactive owner.
    pub fn new() -> Self {
        Self {
            element: element_ref(),
        }
    }

    /// Wraps an existing NSH [`ElementRef`].
    pub const fn from_ref(element: ElementRef) -> Self {
        Self { element }
    }

    /// Returns the underlying NSH [`ElementRef`].
    pub const fn element_ref(self) -> ElementRef {
        self.element
    }

    /// Starts playback from the current progress.
    pub fn play(&self) {
        self.element.command("play", Value::Null);
    }

    /// Pauses playback at the current frame.
    pub fn pause(&self) {
        self.element.command("pause", Value::Null);
    }

    /// Resumes playback from the paused frame.
    pub fn resume(&self) {
        self.element.command("resume", Value::Null);
    }

    /// Stops playback and resets progress to the start of the active segment.
    pub fn stop(&self) {
        self.element.command("stop", Value::Null);
    }

    /// Restarts playback from the start of the active segment.
    pub fn restart(&self) {
        self.element.command("restart", Value::Null);
    }

    /// Cancels playback and emits a cancel event (not completion).
    pub fn cancel(&self) {
        self.element.command("cancel", Value::Null);
    }

    /// Seeks to normalized progress in `0.0..=1.0`. Non-finite values are ignored.
    pub fn seek_progress(&self, progress: f32) {
        if let Some(payload) = command_payload_seek_progress(progress) {
            self.element.command("seekProgress", payload);
        }
    }

    /// Seeks to an exact frame number.
    pub fn seek_frame(&self, frame: i32) {
        self.element
            .command("seekFrame", command_payload_seek_frame(frame));
    }

    /// Seeks to the start frame of a named marker.
    pub fn seek_to_marker(&self, marker: &str) {
        self.element
            .command("seekToMarker", command_payload_seek_to_marker(marker));
    }

    /// Sets the playback speed multiplier (negative plays in reverse).
    /// Non-finite values and `0.0` are ignored.
    pub fn set_speed(&self, speed: f32) {
        if let Some(payload) = command_payload_set_speed(speed) {
            self.element.command("setSpeed", payload);
        }
    }

    /// Negates the current playback speed direction.
    pub fn reverse_speed(&self) {
        self.element.command("reverseSpeed", Value::Null);
    }

    /// Sets the repeat count after the initial play.
    pub fn set_repeat_count(&self, count: RepeatCount) {
        self.element
            .command("setRepeatCount", command_payload_repeat_count(count));
    }

    /// Convenience helper switching between infinite looping and playing once.
    pub fn set_looping(&self, looping: bool) {
        self.set_repeat_count(if looping {
            RepeatCount::Infinite
        } else {
            RepeatCount::Once
        });
    }

    /// Sets whether repeats restart or reverse (ping-pong).
    pub fn set_repeat_mode(&self, mode: RepeatMode) {
        self.element
            .command("setRepeatMode", command_payload_repeat_mode(mode));
    }

    /// Restricts playback to the provided segment.
    pub fn set_segment(&self, segment: &Segment) {
        self.element
            .command("setSegment", command_payload_segment(segment));
    }

    /// Clears any active segment restriction so the full composition plays.
    pub fn clear_segment(&self) {
        self.element.command("clearSegment", Value::Null);
    }

    /// Updates the renderer mode hint at runtime.
    pub fn set_render_mode(&self, mode: RenderMode) {
        self.element
            .command("setRenderMode", command_payload_render_mode(mode));
    }

    /// Applies or updates a dynamic ARGB color override along `keypath`.
    pub fn set_color_override(&self, keypath: &[&str], argb: u32) {
        self.element.command(
            "setColorOverride",
            command_payload_color_override(keypath, argb),
        );
    }

    /// Removes all dynamic KeyPath overrides installed on the player.
    pub fn clear_overrides(&self) {
        self.element.command("clearOverrides", Value::Null);
    }
}

impl Default for LottieController {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn command_payload_seek_progress(progress: f32) -> Option<Value> {
    progress
        .is_finite()
        .then(|| json!({ "progress": clamp_unit(progress) }))
}

pub(crate) fn command_payload_seek_frame(frame: i32) -> Value {
    json!({ "frame": frame })
}

pub(crate) fn command_payload_seek_to_marker(marker: &str) -> Value {
    json!({ "marker": marker })
}

pub(crate) fn command_payload_set_speed(speed: f32) -> Option<Value> {
    (speed.is_finite() && speed != 0.0).then(|| json!({ "speed": speed }))
}

pub(crate) fn command_payload_repeat_count(count: RepeatCount) -> Value {
    json!({ "count": count.to_raw() })
}

pub(crate) fn command_payload_repeat_mode(mode: RepeatMode) -> Value {
    json!({ "mode": mode.as_str() })
}

pub(crate) fn command_payload_segment(segment: &Segment) -> Value {
    segment.to_json()
}

pub(crate) fn command_payload_render_mode(mode: RenderMode) -> Value {
    json!({ "mode": mode.as_str() })
}

pub(crate) fn command_payload_color_override(keypath: &[&str], argb: u32) -> Value {
    json!({
        "keypath": keypath,
        "argb": argb as i32,
    })
}
