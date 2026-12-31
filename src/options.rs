//! Playback, rendering, accessibility, and dynamic property override options.

use serde_json::{Value, json};

/// How many times playback repeats after its initial run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatCount {
    /// Play once (0 repeats).
    #[default]
    Once,
    /// Play `1 + n` times total (`n` repeats after the initial run).
    Times(u32),
    /// Loop indefinitely.
    Infinite,
}

impl RepeatCount {
    /// Converts to the Android `LottieDrawable` repeat count (`-1` means infinite).
    pub(crate) const fn to_raw(self) -> i32 {
        match self {
            Self::Once => 0,
            Self::Times(n) => {
                if n > i32::MAX as u32 {
                    i32::MAX
                } else {
                    n as i32
                }
            }
            Self::Infinite => -1,
        }
    }
}

/// Direction behavior when repeating an animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatMode {
    /// Jump back to the start of the active segment.
    #[default]
    Restart,
    /// Reverse direction on each repeat (ping-pong).
    Reverse,
}

impl RepeatMode {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Restart => "restart",
            Self::Reverse => "reverse",
        }
    }
}

/// Playback direction multiplier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    /// Play forward from start to end.
    #[default]
    Forward,
    /// Play backward from end to start.
    Reverse,
}

impl Direction {
    pub(crate) const fn sign(self) -> f32 {
        match self {
            Self::Forward => 1.0,
            Self::Reverse => -1.0,
        }
    }
}

/// Bounded playback segment within a composition.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Segment {
    /// Inclusive frame range `[min, max]`.
    Frames {
        /// Starting frame.
        min: i32,
        /// Ending frame.
        max: i32,
    },
    /// Normalized progress range within `0.0..=1.0`.
    Progress {
        /// Starting normalized progress.
        min: f32,
        /// Ending normalized progress.
        max: f32,
    },
    /// Named marker defined inside the composition.
    Marker(String),
    /// Range spanning from `start` marker to `end` marker.
    Markers {
        /// Starting marker name.
        start: String,
        /// Ending marker name.
        end: String,
        /// Whether the end marker's start frame is included in the range.
        end_inclusive: bool,
    },
}

impl Segment {
    pub(crate) fn to_json(&self) -> Value {
        match self {
            Self::Frames { min, max } => json!({
                "kind": "frames",
                "min": min,
                "max": max,
            }),
            Self::Progress { min, max } => {
                let min = clamp_unit(*min);
                let max = clamp_unit(*max);
                json!({
                    "kind": "progress",
                    "min": min.min(max),
                    "max": min.max(max),
                })
            }
            Self::Marker(name) => json!({
                "kind": "marker",
                "name": name,
            }),
            Self::Markers {
                start,
                end,
                end_inclusive,
            } => json!({
                "kind": "markers",
                "start": start,
                "end": end,
                "endInclusive": end_inclusive,
            }),
        }
    }
}

/// How the animation fits inside its NSH layout bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScaleMode {
    /// Scale uniformly to fit inside bounds while preserving aspect ratio (FitCenter).
    #[default]
    Contain,
    /// Scale uniformly to fill bounds, cropping overflow (CenterCrop).
    Cover,
    /// Stretch independently along X and Y to fill bounds (FitXY).
    Stretch,
    /// Center without scaling up; scale down only if larger than bounds (CenterInside).
    Center,
}

impl ScaleMode {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Contain => "contain",
            Self::Cover => "cover",
            Self::Stretch => "stretch",
            Self::Center => "center",
        }
    }
}

/// Rendering backend mode hint for Airbnb Lottie Android.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenderMode {
    /// Let the renderer choose based on composition features and Android API level.
    #[default]
    Automatic,
    /// Prefer GPU hardware layer rendering when possible.
    Hardware,
    /// Force software canvas rendering.
    Software,
}

impl RenderMode {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Hardware => "hardware",
            Self::Software => "software",
        }
    }
}

/// Controls Airbnb Lottie's asynchronous background-thread updates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsyncUpdates {
    /// Use the renderer default.
    #[default]
    Automatic,
    /// Enable asynchronous frame updates off the UI thread.
    Enabled,
    /// Force synchronous UI-thread frame updates.
    Disabled,
}

impl AsyncUpdates {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
        }
    }
}

/// Policy when the host OS requests reduced motion (animator duration scale == 0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ReducedMotionPolicy {
    /// Honor system reduced-motion preferences by pausing at the static frame.
    #[default]
    RespectSystem,
    /// Continue animating even when system animations are disabled.
    IgnoreSystem,
    /// Hold a specific normalized progress frame (`0.0..=1.0`) under reduced motion.
    StaticProgress(f32),
}

impl ReducedMotionPolicy {
    pub(crate) fn to_json(self) -> Value {
        match self {
            Self::RespectSystem => json!({ "mode": "respect" }),
            Self::IgnoreSystem => json!({ "mode": "ignore" }),
            Self::StaticProgress(p) => json!({ "mode": "static", "progress": clamp_unit(p) }),
        }
    }
}

/// Dynamic property override targeted by an Airbnb Lottie `KeyPath`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PropertyOverride {
    /// Override fill/tint color (`0xAARRGGBB`) along `keypath`.
    Color {
        /// KeyPath segments (supports `*` and `**` wildcards).
        keypath: Vec<String>,
        /// ARGB color value (`0xAARRGGBB`).
        argb: u32,
    },
    /// Override stroke color (`0xAARRGGBB`) along `keypath`.
    StrokeColor {
        /// KeyPath segments.
        keypath: Vec<String>,
        /// ARGB color value (`0xAARRGGBB`).
        argb: u32,
    },
    /// Override opacity percentage (`0..=100`) along `keypath`.
    Opacity {
        /// KeyPath segments.
        keypath: Vec<String>,
        /// Opacity percentage clamped to `0..=100`.
        percent: u8,
    },
    /// Override stroke width in composition units along `keypath`.
    StrokeWidth {
        /// KeyPath segments.
        keypath: Vec<String>,
        /// Stroke width (non-negative finite).
        width: f32,
    },
}

impl PropertyOverride {
    pub(crate) fn to_json(&self) -> Value {
        match self {
            Self::Color { keypath, argb } => json!({
                "kind": "color",
                "keypath": keypath,
                "value": *argb as i32,
            }),
            Self::StrokeColor { keypath, argb } => json!({
                "kind": "strokeColor",
                "keypath": keypath,
                "value": *argb as i32,
            }),
            Self::Opacity { keypath, percent } => json!({
                "kind": "opacity",
                "keypath": keypath,
                "value": (*percent).min(100),
            }),
            Self::StrokeWidth { keypath, width } => json!({
                "kind": "strokeWidth",
                "keypath": keypath,
                "value": if width.is_finite() && *width >= 0.0 { *width } else { 0.0 },
            }),
        }
    }
}

/// Playback configuration serialized independently from the source payload.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackOptions {
    /// Whether to start automatically when mounted and loaded.
    pub autoplay: bool,
    /// Positive speed multiplier.
    pub speed: f32,
    /// Playback direction.
    pub direction: Direction,
    /// Repeat count after the initial play.
    pub repeat_count: RepeatCount,
    /// Restart or ping-pong repeat mode.
    pub repeat_mode: RepeatMode,
    /// Optional bounded segment.
    pub segment: Option<Segment>,
    /// Optional initial normalized progress (`0.0..=1.0`).
    pub initial_progress: Option<f32>,
}

impl Default for PlaybackOptions {
    fn default() -> Self {
        Self {
            autoplay: true,
            speed: 1.0,
            direction: Direction::Forward,
            repeat_count: RepeatCount::Once,
            repeat_mode: RepeatMode::Restart,
            segment: None,
            initial_progress: None,
        }
    }
}

impl PlaybackOptions {
    pub(crate) fn to_prop_json(&self, controlled: bool) -> Value {
        let mut obj = json!({
            "autoplay": if controlled { false } else { self.autoplay },
            "speed": self.speed * self.direction.sign(),
            "repeatCount": self.repeat_count.to_raw(),
            "repeatMode": self.repeat_mode.as_str(),
            "controlled": controlled,
        });
        if let Some(segment) = &self.segment {
            obj["segment"] = segment.to_json();
        }
        if let Some(progress) = self.initial_progress {
            obj["initialProgress"] = json!(clamp_unit(progress));
        }
        obj
    }
}

/// Visual and performance configuration serialized independently from source & playback.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOptions {
    /// ImageView scale mode mapping.
    pub scale_mode: ScaleMode,
    /// Hardware/software/automatic rendering mode hint.
    pub render_mode: RenderMode,
    /// Async frame update policy.
    pub async_updates: AsyncUpdates,
    /// System reduced-motion behavior.
    pub reduced_motion: ReducedMotionPolicy,
    /// Clip drawing to the composition bounds.
    pub clip_to_bounds: bool,
    /// Lock updates to the composition's authored frame rate.
    pub use_composition_frame_rate: bool,
    /// Enable merge paths (requires KitKat+, enabled safely on Android API 26+).
    pub enable_merge_paths: bool,
    /// Debug outline masks and mattes.
    pub outline_masks_and_mattes: bool,
    /// Apply opacity to layers via offscreen buffer when supported.
    pub apply_opacity_to_layers: bool,
    /// Maintain original image asset bounds when scaling.
    pub maintain_original_image_bounds: bool,
    /// Optional Android assets folder containing image resources.
    pub image_assets_folder: Option<String>,
    /// Safe mode catches unexpected drawing exceptions inside Airbnb Lottie.
    pub safe_mode: bool,
    /// Dynamic KeyPath overrides.
    pub overrides: Vec<PropertyOverride>,
    /// Optional accessibility content description.
    pub accessibility_label: Option<String>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            scale_mode: ScaleMode::Contain,
            render_mode: RenderMode::Automatic,
            async_updates: AsyncUpdates::Automatic,
            reduced_motion: ReducedMotionPolicy::RespectSystem,
            clip_to_bounds: true,
            use_composition_frame_rate: false,
            enable_merge_paths: false,
            outline_masks_and_mattes: false,
            apply_opacity_to_layers: false,
            maintain_original_image_bounds: false,
            image_assets_folder: None,
            safe_mode: true,
            overrides: Vec::new(),
            accessibility_label: None,
        }
    }
}

impl RenderOptions {
    pub(crate) fn to_prop_json(&self) -> Value {
        let mut obj = json!({
            "scaleMode": self.scale_mode.as_str(),
            "renderMode": self.render_mode.as_str(),
            "asyncUpdates": self.async_updates.as_str(),
            "reducedMotion": self.reduced_motion.to_json(),
            "clipToBounds": self.clip_to_bounds,
            "useCompositionFrameRate": self.use_composition_frame_rate,
            "enableMergePaths": self.enable_merge_paths,
            "outlineMasksAndMattes": self.outline_masks_and_mattes,
            "applyOpacityToLayers": self.apply_opacity_to_layers,
            "maintainOriginalImageBounds": self.maintain_original_image_bounds,
            "safeMode": self.safe_mode,
        });
        if let Some(folder) = &self.image_assets_folder {
            obj["imageAssetsFolder"] = json!(folder);
        }
        if !self.overrides.is_empty() {
            obj["overrides"] = Value::Array(
                self.overrides
                    .iter()
                    .map(PropertyOverride::to_json)
                    .collect(),
            );
        }
        if let Some(label) = &self.accessibility_label {
            obj["accessibilityLabel"] = json!(label);
        }
        obj
    }
}

#[inline]
pub(crate) fn clamp_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
