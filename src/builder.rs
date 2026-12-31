//! Fluent builder for constructing NSH Lottie native views.

use nsh_core::prelude::{Animated, Element, NativeEvent, NativeView, native};
use serde_json::Value;

use crate::{
    backend::Backend,
    controller::LottieController,
    error::{LottieError, UnsupportedBackend},
    events::{CompositionInfo, LottieEvent},
    options::{
        AsyncUpdates, Direction, PlaybackOptions, PropertyOverride, ReducedMotionPolicy,
        RenderMode, RenderOptions, RepeatCount, RepeatMode, ScaleMode, Segment,
    },
    source::{CachePolicy, DEFAULT_MAX_SOURCE_BYTES, LottieSource},
};

type ErrorHandler = Box<dyn Fn(&str)>;
type TypedErrorHandler = Box<dyn Fn(&LottieError)>;
type ReadyHandler = Box<dyn Fn(&CompositionInfo)>;
type RepeatHandler = Box<dyn Fn(u32)>;
type EventHandler = Box<dyn Fn(&LottieEvent)>;

/// Builds a player from self-contained Lottie JSON text (not a file path or URL).
///
/// Playback starts on mount unless disabled with [`Lottie::autoplay`] or driven
/// externally by `Lottie::view_at` / [`Lottie::try_view_at`].
pub fn lottie(json: &str) -> Lottie<'_> {
    Lottie::from_source(LottieSource::json(json))
}

/// Builds a player from self-contained UTF-8 Lottie JSON bytes.
pub fn lottie_bytes(bytes: &[u8]) -> Lottie<'_> {
    Lottie::from_source(LottieSource::bytes(bytes))
}

/// Builds a player from a bundled platform asset path (e.g. `animations/pulse.json`).
///
/// Paths containing `..`, null bytes, drive colons, or leading slashes are rejected.
pub fn lottie_asset(path: &str) -> Lottie<'_> {
    Lottie::from_source(LottieSource::asset(path))
}

/// Configuration for one mounted Lottie player.
#[must_use]
pub struct Lottie<'a> {
    source: LottieSource<'a>,
    cache: CachePolicy,
    max_source_bytes: usize,
    playback: PlaybackOptions,
    render: RenderOptions,
    controller: Option<LottieController>,
    on_ready: Option<ReadyHandler>,
    on_start: Option<Box<dyn Fn()>>,
    on_pause: Option<Box<dyn Fn()>>,
    on_resume: Option<Box<dyn Fn()>>,
    on_repeat: Option<RepeatHandler>,
    complete: Option<Box<dyn Fn()>>,
    on_cancel: Option<Box<dyn Fn()>>,
    error: Option<ErrorHandler>,
    typed_error: Option<TypedErrorHandler>,
    on_event: Option<EventHandler>,
}

impl<'a> Lottie<'a> {
    /// Creates a builder from an explicit [`LottieSource`].
    pub fn from_source(source: LottieSource<'a>) -> Self {
        Self {
            source,
            cache: CachePolicy::default(),
            max_source_bytes: DEFAULT_MAX_SOURCE_BYTES,
            playback: PlaybackOptions::default(),
            render: RenderOptions::default(),
            controller: None,
            on_ready: None,
            on_start: None,
            on_pause: None,
            on_resume: None,
            on_repeat: None,
            complete: None,
            on_cancel: None,
            error: None,
            typed_error: None,
            on_event: None,
        }
    }

    // -- Source & cache --

    /// Configures composition caching behavior.
    pub fn cache(mut self, policy: CachePolicy) -> Self {
        self.cache = policy;
        self
    }

    /// Sets the maximum allowed inline source payload size in bytes.
    pub fn max_source_bytes(mut self, max_bytes: usize) -> Self {
        self.max_source_bytes = max_bytes;
        self
    }

    // -- Playback --

    /// Enables or disables automatic playback once loaded (default: `true`).
    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.playback.autoplay = autoplay;
        self
    }

    /// Sets a positive playback multiplier; invalid values use normal speed (`1.0`).
    ///
    /// Preserves legacy Enso compatibility. Use [`Self::try_speed`] to reject
    /// invalid numbers with a typed error.
    pub fn speed(mut self, speed: f32) -> Self {
        self.playback.speed = if speed.is_finite() && speed > 0.0 {
            speed
        } else {
            1.0
        };
        self
    }

    /// Sets a strictly positive, finite playback speed or returns [`LottieError::InvalidParameter`].
    pub fn try_speed(mut self, speed: f32) -> Result<Self, LottieError> {
        if !speed.is_finite() || speed <= 0.0 {
            return Err(LottieError::InvalidParameter(format!(
                "speed must be finite and > 0.0, got {speed}"
            )));
        }
        self.playback.speed = speed;
        Ok(self)
    }

    /// Sets forward or reverse playback direction.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.playback.direction = direction;
        self
    }

    /// Repeats indefinitely when enabled (legacy shorthand for [`Self::repeat_count`]).
    pub fn looping(mut self, looping: bool) -> Self {
        self.playback.repeat_count = if looping {
            RepeatCount::Infinite
        } else {
            RepeatCount::Once
        };
        self
    }

    /// Sets the number of repeats after the initial playback.
    pub fn repeat_count(mut self, count: RepeatCount) -> Self {
        self.playback.repeat_count = count;
        self
    }

    /// Sets whether repeats restart or reverse (ping-pong).
    pub fn repeat_mode(mut self, mode: RepeatMode) -> Self {
        self.playback.repeat_mode = mode;
        self
    }

    /// Restricts playback to a frame, progress, or marker segment.
    pub fn segment(mut self, segment: Segment) -> Self {
        self.playback.segment = Some(segment);
        self
    }

    /// Sets an initial normalized progress (`0.0..=1.0`) applied once loaded.
    pub fn initial_progress(mut self, progress: f32) -> Self {
        self.playback.initial_progress = Some(progress);
        self
    }

    // -- Rendering & accessibility --

    /// Sets how the animation scales inside its NSH layout bounds.
    pub fn scale_mode(mut self, mode: ScaleMode) -> Self {
        self.render.scale_mode = mode;
        self
    }

    /// Sets the hardware/software/automatic rendering mode hint.
    pub fn render_mode(mut self, mode: RenderMode) -> Self {
        self.render.render_mode = mode;
        self
    }

    /// Configures asynchronous off-UI-thread rendering updates.
    pub fn async_updates(mut self, mode: AsyncUpdates) -> Self {
        self.render.async_updates = mode;
        self
    }

    /// Configures behavior when system reduced motion is enabled.
    pub fn reduced_motion(mut self, policy: ReducedMotionPolicy) -> Self {
        self.render.reduced_motion = policy;
        self
    }

    /// Enables or disables clipping to the composition bounds (default: `true`).
    pub fn clip_to_bounds(mut self, clip: bool) -> Self {
        self.render.clip_to_bounds = clip;
        self
    }

    /// Locks animation frames to the composition's authored frame rate.
    pub fn use_composition_frame_rate(mut self, enabled: bool) -> Self {
        self.render.use_composition_frame_rate = enabled;
        self
    }

    /// Enables merge paths support on Android.
    pub fn enable_merge_paths(mut self, enabled: bool) -> Self {
        self.render.enable_merge_paths = enabled;
        self
    }

    /// Draws diagnostic outlines around masks and mattes.
    pub fn outline_masks_and_mattes(mut self, enabled: bool) -> Self {
        self.render.outline_masks_and_mattes = enabled;
        self
    }

    /// Enables offscreen alpha composition for layer opacity.
    pub fn apply_opacity_to_layers(mut self, enabled: bool) -> Self {
        self.render.apply_opacity_to_layers = enabled;
        self
    }

    /// Preserves original image asset bounds when scaling.
    pub fn maintain_original_image_bounds(mut self, enabled: bool) -> Self {
        self.render.maintain_original_image_bounds = enabled;
        self
    }

    /// Sets the bundled platform folder containing referenced image assets.
    pub fn image_assets_folder(mut self, folder: impl Into<String>) -> Self {
        self.render.image_assets_folder = Some(folder.into());
        self
    }

    /// Enables or disables Airbnb Lottie safe mode (default: `true`).
    pub fn safe_mode(mut self, enabled: bool) -> Self {
        self.render.safe_mode = enabled;
        self
    }

    /// Adds a dynamic KeyPath property override.
    pub fn property_override(mut self, prop_override: PropertyOverride) -> Self {
        self.render.overrides.push(prop_override);
        self
    }

    /// Convenience helper adding a dynamic ARGB fill color override.
    pub fn color_override(self, keypath: &[&str], argb: u32) -> Self {
        self.property_override(PropertyOverride::Color {
            keypath: keypath.iter().map(|s| (*s).to_owned()).collect(),
            argb,
        })
    }

    /// Convenience helper adding a dynamic ARGB stroke color override.
    pub fn stroke_color_override(self, keypath: &[&str], argb: u32) -> Self {
        self.property_override(PropertyOverride::StrokeColor {
            keypath: keypath.iter().map(|s| (*s).to_owned()).collect(),
            argb,
        })
    }

    /// Convenience helper adding a dynamic opacity override (`0..=100`).
    pub fn opacity_override(self, keypath: &[&str], percent: u8) -> Self {
        self.property_override(PropertyOverride::Opacity {
            keypath: keypath.iter().map(|s| (*s).to_owned()).collect(),
            percent,
        })
    }

    /// Sets an accessibility content description for the native view.
    pub fn accessibility_label(mut self, label: impl Into<String>) -> Self {
        self.render.accessibility_label = Some(label.into());
        self
    }

    // -- Controller --

    /// Attaches an imperative [`LottieController`] to drive the mounted view.
    pub fn controller(mut self, controller: LottieController) -> Self {
        self.controller = Some(controller);
        self
    }

    // -- Events --

    /// Runs once the composition finishes parsing and metadata is available.
    pub fn on_ready(mut self, callback: impl Fn(&CompositionInfo) + 'static) -> Self {
        self.on_ready = Some(Box::new(callback));
        self
    }

    /// Runs when playback starts.
    pub fn on_start(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_start = Some(Box::new(callback));
        self
    }

    /// Runs when playback pauses.
    pub fn on_pause(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_pause = Some(Box::new(callback));
        self
    }

    /// Runs when playback resumes.
    pub fn on_resume(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_resume = Some(Box::new(callback));
        self
    }

    /// Runs on each repeat with the 1-based repeat count.
    pub fn on_repeat(mut self, callback: impl Fn(u32) + 'static) -> Self {
        self.on_repeat = Some(Box::new(callback));
        self
    }

    /// Runs on natural playback completion, not on cancellation or unmount.
    pub fn on_complete(mut self, callback: impl Fn() + 'static) -> Self {
        self.complete = Some(Box::new(callback));
        self
    }

    /// Runs when playback is cancelled before completing naturally.
    pub fn on_cancel(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_cancel = Some(Box::new(callback));
        self
    }

    /// Receives an asynchronous composition or native player error message.
    pub fn on_error(mut self, callback: impl Fn(&str) + 'static) -> Self {
        self.error = Some(Box::new(callback));
        self
    }

    /// Receives a categorized [`LottieError`] for validation or native failures.
    pub fn on_typed_error(mut self, callback: impl Fn(&LottieError) + 'static) -> Self {
        self.typed_error = Some(Box::new(callback));
        self
    }

    /// Receives every lifecycle event as a typed [`LottieEvent`].
    pub fn on_event(mut self, callback: impl Fn(&LottieEvent) + 'static) -> Self {
        self.on_event = Some(Box::new(callback));
        self
    }

    // -- Build --

    /// Creates a stylable Android view that plays on mount.
    #[cfg(all(feature = "android", target_os = "android"))]
    pub fn view(self) -> NativeView {
        self.build(nsh_lottie_android::COMPONENT, false)
    }

    /// Creates an Android view driven by normalized NSH animation progress.
    #[cfg(all(feature = "android", target_os = "android"))]
    pub fn view_at(self, progress: &impl Animated) -> NativeView {
        self.build(nsh_lottie_android::COMPONENT, true)
            .bind_animated_prop("progress", progress)
    }

    /// Creates a stylable native view, or returns an unsupported renderer error.
    pub fn try_view(self, backend: Backend) -> Result<NativeView, UnsupportedBackend> {
        let component = backend
            .component()
            .ok_or(UnsupportedBackend { requested: backend })?;
        Ok(self.build(component, false))
    }

    /// Creates a native view driven by normalized progress without autoplay.
    pub fn try_view_at(
        self,
        progress: &impl Animated,
        backend: Backend,
    ) -> Result<NativeView, UnsupportedBackend> {
        let component = backend
            .component()
            .ok_or(UnsupportedBackend { requested: backend })?;
        Ok(self
            .build(component, true)
            .bind_animated_prop("progress", progress))
    }

    /// Builds the split prop payloads (`source`, `playback`, `render`).
    pub(crate) fn split_props(
        &self,
        controlled: bool,
    ) -> (Result<Value, LottieError>, Value, Value) {
        let source_prop = self.source.to_prop_json(&self.cache, self.max_source_bytes);
        let playback_prop = self.playback.to_prop_json(controlled);
        let render_prop = self.render.to_prop_json();
        (source_prop, playback_prop, render_prop)
    }

    /// Returns the legacy monolithic playback payload used by regression tests.
    #[cfg(test)]
    pub(crate) fn legacy_props(&self, controlled: bool) -> Value {
        let json_str = match &self.source {
            LottieSource::Json(text) => text.as_ref(),
            LottieSource::JsonBytes(bytes) => std::str::from_utf8(bytes).unwrap_or_default(),
            LottieSource::Asset(path) => path.as_ref(),
        };
        serde_json::json!({
            "json": json_str,
            "speed": self.playback.speed,
            "loop": self.playback.repeat_count == RepeatCount::Infinite,
            "controlled": controlled,
        })
    }

    fn build(self, component: &str, controlled: bool) -> NativeView {
        let (source_result, playback_prop, render_prop) = self.split_props(controlled);
        let mut view = native(component);

        if let Some(controller) = self.controller {
            view = view.element_ref(&controller.element_ref());
        }

        let initial_error = match source_result {
            Ok(source_prop) => {
                view = view.prop("source", source_prop);
                None
            }
            Err(err) => {
                let message = format_validation_error(&err);
                view = view.prop("source", serde_json::json!({ "error": message }));
                Some(err)
            }
        };

        if let Some(err) = &initial_error {
            let text = err.to_string();
            if let Some(cb) = &self.error {
                cb(&text);
            }
            if let Some(cb) = &self.typed_error {
                cb(err);
            }
            if let Some(cb) = &self.on_event {
                cb(&LottieEvent::Error(err.clone()));
            }
        }

        let on_ready = self.on_ready;
        let on_start = self.on_start;
        let on_pause = self.on_pause;
        let on_resume = self.on_resume;
        let on_repeat = self.on_repeat;
        let complete = self.complete;
        let on_cancel = self.on_cancel;
        let error = self.error;
        let typed_error = self.typed_error;
        let on_event = self.on_event;

        view.prop("playback", playback_prop)
            .prop("render", render_prop)
            .on_native_event(move |event: &NativeEvent| {
                let Some(parsed) = LottieEvent::from_native(event.name.as_ref(), &event.data)
                else {
                    return;
                };
                match &parsed {
                    LottieEvent::Ready(info) => {
                        if let Some(cb) = &on_ready {
                            cb(info);
                        }
                    }
                    LottieEvent::Start => {
                        if let Some(cb) = &on_start {
                            cb();
                        }
                    }
                    LottieEvent::Pause => {
                        if let Some(cb) = &on_pause {
                            cb();
                        }
                    }
                    LottieEvent::Resume => {
                        if let Some(cb) = &on_resume {
                            cb();
                        }
                    }
                    LottieEvent::Repeat { count } => {
                        if let Some(cb) = &on_repeat {
                            cb(*count);
                        }
                    }
                    LottieEvent::Complete => {
                        if let Some(cb) = &complete {
                            cb();
                        }
                    }
                    LottieEvent::Cancel => {
                        if let Some(cb) = &on_cancel {
                            cb();
                        }
                    }
                    LottieEvent::Error(err) => {
                        if let Some(cb) = &error {
                            let msg = event.data.as_str().unwrap_or("Lottie playback failed");
                            cb(msg);
                        }
                        if let Some(cb) = &typed_error {
                            cb(err);
                        }
                    }
                }
                if let Some(cb) = &on_event {
                    cb(&parsed);
                }
            })
    }
}

fn format_validation_error(err: &LottieError) -> String {
    match err {
        LottieError::InvalidComposition(msg) => format!("invalid_composition: {msg}"),
        LottieError::InvalidParameter(msg) => format!("invalid_parameter: {msg}"),
        LottieError::PayloadTooLarge {
            actual_bytes,
            max_bytes,
        } => format!("oversize: {actual_bytes}/{max_bytes}"),
        LottieError::ResourceMissing(msg) => format!("resource_missing: {msg}"),
        LottieError::UnsupportedFeature(msg) => format!("unsupported_feature: {msg}"),
        LottieError::NativeBridge(msg) => format!("native_bridge: {msg}"),
        LottieError::UnsupportedBackend(backend) => format!("unsupported_feature: {backend}"),
    }
}
