//! Composition metadata, playback states, and lifecycle events.

use serde_json::Value;

use crate::error::LottieError;

/// Named marker metadata reported by a loaded composition.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkerInfo {
    /// Marker name as authored in the Lottie file.
    pub name: String,
    /// Starting frame number.
    pub start_frame: f32,
    /// Duration in frames.
    pub duration_frames: f32,
}

/// Intrinsic metadata of a parsed Lottie composition.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompositionInfo {
    /// Total duration in milliseconds.
    pub duration_ms: f64,
    /// Authored frame rate (frames per second).
    pub frame_rate: f32,
    /// Start frame of the composition.
    pub start_frame: f32,
    /// End frame of the composition.
    pub end_frame: f32,
    /// Intrinsic width in dp.
    pub width: f32,
    /// Intrinsic height in dp.
    pub height: f32,
    /// Markers declared inside the composition.
    pub markers: Vec<MarkerInfo>,
}

impl CompositionInfo {
    /// Parses composition metadata from a native `"ready"` event payload.
    pub fn from_json(value: &Value) -> Self {
        let markers = value["markers"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        let name = item["name"].as_str()?.to_owned();
                        Some(MarkerInfo {
                            name,
                            start_frame: item["startFrame"].as_f64().unwrap_or(0.0) as f32,
                            duration_frames: item["durationFrames"].as_f64().unwrap_or(0.0) as f32,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Self {
            duration_ms: value["durationMs"].as_f64().unwrap_or(0.0),
            frame_rate: value["frameRate"].as_f64().unwrap_or(0.0) as f32,
            start_frame: value["startFrame"].as_f64().unwrap_or(0.0) as f32,
            end_frame: value["endFrame"].as_f64().unwrap_or(0.0) as f32,
            width: value["widthDp"].as_f64().unwrap_or(0.0) as f32,
            height: value["heightDp"].as_f64().unwrap_or(0.0) as f32,
            markers,
        }
    }
}

/// High-level lifecycle state of a Lottie player instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackState {
    /// No composition has been requested yet.
    #[default]
    Idle,
    /// Parsing/loading a composition asynchronously.
    Loading,
    /// Composition is ready and waiting to play or be driven externally.
    Ready,
    /// Actively playing frames.
    Playing,
    /// Paused at the current frame.
    Paused,
    /// Finished all configured iterations naturally.
    Completed,
    /// Explicitly cancelled or detached before completion.
    Cancelled,
    /// Failed to load or play.
    Failed,
}

/// Lifecycle event emitted by a mounted Lottie player.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LottieEvent {
    /// Composition finished parsing and is ready for playback/inspection.
    Ready(CompositionInfo),
    /// Playback started.
    Start,
    /// Playback paused.
    Pause,
    /// Playback resumed from a paused state.
    Resume,
    /// Playback repeated. `count` is the 1-based repeat index reported by the renderer.
    Repeat {
        /// Repeat occurrence number.
        count: u32,
    },
    /// Playback reached its natural end (not emitted on cancellation or unmount).
    Complete,
    /// Playback was cancelled before completing naturally.
    Cancel,
    /// A categorized error occurred during load or playback.
    Error(LottieError),
}

impl LottieEvent {
    /// Converts a raw NSH native event into a typed [`LottieEvent`].
    pub fn from_native(name: &str, data: &Value) -> Option<Self> {
        match name {
            "ready" => Some(Self::Ready(CompositionInfo::from_json(data))),
            "start" => Some(Self::Start),
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            "repeat" => {
                let count = data["count"]
                    .as_u64()
                    .or_else(|| data.as_u64())
                    .unwrap_or(1)
                    .min(u32::MAX as u64) as u32;
                Some(Self::Repeat { count })
            }
            "complete" => Some(Self::Complete),
            "cancel" => Some(Self::Cancel),
            "error" => {
                let message = data.as_str().unwrap_or("Lottie playback failed");
                Some(Self::Error(LottieError::from_native_message(message)))
            }
            _ => None,
        }
    }
}
