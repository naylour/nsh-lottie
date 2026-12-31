//! Native Shell Lottie playback library backed by platform-native renderers.
//!
//! Currently implemented backend: **Android** (Airbnb Lottie Android 6.7.1).
//! Enable the `android` Cargo feature and register the Android component with
//! `register` in your app's `#[native_components(android)]` hook.
//!
//! Apple (`apple`) and portable (`portable`) crates are reserved scaffolds and
//! report unavailable via [`Backend::is_available`] and [`Lottie::try_view`].

mod backend;
mod builder;
mod controller;
mod error;
mod events;
mod options;
mod source;

pub use backend::{Backend, BackendCapabilities};
pub use builder::{Lottie, lottie, lottie_asset, lottie_bytes};
pub use controller::LottieController;
pub use error::{LottieError, UnsupportedBackend};
pub use events::{CompositionInfo, LottieEvent, MarkerInfo, PlaybackState};
pub use options::{
    AsyncUpdates, Direction, PlaybackOptions, PropertyOverride, ReducedMotionPolicy, RenderMode,
    RenderOptions, RepeatCount, RepeatMode, ScaleMode, Segment,
};
pub use source::{CachePolicy, DEFAULT_MAX_SOURCE_BYTES, LottieSource, fnv1a64_hex};

#[cfg(all(feature = "android", target_os = "android"))]
pub use nsh_lottie_android::register;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn sends_one_atomic_playback_request() {
        let source = r#"{"fr":60}"#;
        assert_eq!(
            lottie(source).legacy_props(false),
            json!({"json": source, "loop": false, "speed": 1.0, "controlled": false})
        );
        assert_eq!(
            lottie(source).speed(1.5).looping(true).legacy_props(true),
            json!({"json": source, "loop": true, "speed": 1.5, "controlled": true})
        );
    }

    #[test]
    fn invalid_speed_uses_normal_speed() {
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                lottie("{}").speed(invalid).legacy_props(false)["speed"],
                1.0
            );
        }
    }

    #[test]
    fn try_speed_rejects_invalid_values() {
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(matches!(
                lottie("{}").try_speed(invalid),
                Err(LottieError::InvalidParameter(_))
            ));
        }
        assert!(lottie("{}").try_speed(2.0).is_ok());
    }

    #[cfg(not(all(feature = "android", target_os = "android")))]
    #[test]
    fn unavailable_backend_is_not_a_blank_view() {
        for requested in [
            Backend::Auto,
            Backend::AndroidNative,
            Backend::AppleNative,
            Backend::Portable,
            Backend::Web,
        ] {
            assert!(!requested.is_available());
            assert!(!requested.capabilities().available);
            assert!(matches!(
                lottie("{}").try_view(requested),
                Err(UnsupportedBackend { requested: actual }) if actual == requested
            ));
        }
    }

    #[test]
    fn split_props_serialize_full_configuration_cleanly() {
        let builder = lottie_asset("animations/pulse.json")
            .cache(CachePolicy::Key("pulse-v1".into()))
            .autoplay(false)
            .direction(Direction::Reverse)
            .speed(1.5)
            .repeat_count(RepeatCount::Times(3))
            .repeat_mode(RepeatMode::Reverse)
            .segment(Segment::Markers {
                start: "intro".into(),
                end: "outro".into(),
                end_inclusive: true,
            })
            .initial_progress(1.8)
            .scale_mode(ScaleMode::Cover)
            .render_mode(RenderMode::Hardware)
            .async_updates(AsyncUpdates::Enabled)
            .reduced_motion(ReducedMotionPolicy::StaticProgress(0.5))
            .clip_to_bounds(false)
            .use_composition_frame_rate(true)
            .enable_merge_paths(true)
            .outline_masks_and_mattes(true)
            .apply_opacity_to_layers(true)
            .maintain_original_image_bounds(true)
            .image_assets_folder("images/")
            .safe_mode(false)
            .color_override(&["**", "Fill 1"], 0xFF_11_22_33)
            .stroke_color_override(&["Layer", "Stroke 1"], 0xFF_AA_BB_CC)
            .opacity_override(&["Layer"], 150)
            .accessibility_label("Pulse");

        let (source, playback, render) = builder.split_props(false);
        let source = source.expect("valid asset source");
        assert_eq!(source["kind"], "asset");
        assert_eq!(source["data"], "animations/pulse.json");
        assert_eq!(source["cacheKey"], "pulse-v1");

        assert_eq!(playback["autoplay"], false);
        assert_eq!(playback["speed"], -1.5);
        assert_eq!(playback["repeatCount"], 3);
        assert_eq!(playback["repeatMode"], "reverse");
        assert_eq!(playback["initialProgress"], 1.0);
        assert_eq!(playback["segment"]["kind"], "markers");
        assert_eq!(playback["segment"]["endInclusive"], true);

        assert_eq!(render["scaleMode"], "cover");
        assert_eq!(render["renderMode"], "hardware");
        assert_eq!(render["asyncUpdates"], "enabled");
        assert_eq!(render["reducedMotion"]["mode"], "static");
        assert_eq!(render["reducedMotion"]["progress"], 0.5);
        assert_eq!(render["clipToBounds"], false);
        assert_eq!(render["useCompositionFrameRate"], true);
        assert_eq!(render["enableMergePaths"], true);
        assert_eq!(render["outlineMasksAndMattes"], true);
        assert_eq!(render["applyOpacityToLayers"], true);
        assert_eq!(render["maintainOriginalImageBounds"], true);
        assert_eq!(render["imageAssetsFolder"], "images/");
        assert_eq!(render["safeMode"], false);
        assert_eq!(render["accessibilityLabel"], "Pulse");
        assert_eq!(render["overrides"].as_array().map(Vec::len), Some(3));
        assert_eq!(render["overrides"][2]["value"], 100);
    }

    #[test]
    fn controller_command_payloads_match_contract() {
        assert_eq!(controller::command_payload_seek_progress(f32::NAN), None);
        assert_eq!(
            controller::command_payload_seek_progress(f32::INFINITY),
            None
        );
        assert_eq!(
            controller::command_payload_seek_progress(-0.2),
            Some(json!({ "progress": 0.0 }))
        );
        assert_eq!(
            controller::command_payload_seek_progress(2.0),
            Some(json!({ "progress": 1.0 }))
        );
        assert_eq!(
            controller::command_payload_seek_frame(42),
            json!({ "frame": 42 })
        );
        assert_eq!(
            controller::command_payload_seek_to_marker("loop"),
            json!({ "marker": "loop" })
        );
        assert_eq!(controller::command_payload_set_speed(0.0), None);
        assert_eq!(controller::command_payload_set_speed(f32::NAN), None);
        assert_eq!(
            controller::command_payload_set_speed(-2.0),
            Some(json!({ "speed": -2.0 }))
        );
        assert_eq!(
            controller::command_payload_repeat_count(RepeatCount::Infinite),
            json!({ "count": -1 })
        );
        assert_eq!(
            controller::command_payload_repeat_mode(RepeatMode::Reverse),
            json!({ "mode": "reverse" })
        );
        assert_eq!(
            controller::command_payload_render_mode(RenderMode::Software),
            json!({ "mode": "software" })
        );
        assert_eq!(
            controller::command_payload_color_override(&["**", "Fill 1"], 0xFF00_FF00),
            json!({ "keypath": ["**", "Fill 1"], "argb": 0xFF00_FF00u32 as i32 })
        );
    }

    #[test]
    fn perf_split_props_reduce_serialized_bytes_over_99_percent() {
        // Synthetic 64 KiB Lottie JSON fixture.
        let mut payload = String::with_capacity(66_000);
        payload.push_str(r#"{"v":"5.7.0","fr":60,"ip":0,"op":120,"w":200,"h":200,"layers":["#);
        while payload.len() < 65_536 {
            payload.push_str(r#"{"ty":4,"nm":"shape"},"#);
        }
        payload.push_str(r#"{"ty":4,"nm":"end"}]}"#);
        assert!(payload.len() >= 65_536);

        let iterations = 1_000usize;
        let t_mono = std::time::Instant::now();
        let mut mono_bytes = 0usize;
        for i in 0..iterations {
            let speed = 1.0 + (i % 5) as f32 * 0.25;
            let bytes = lottie(&payload)
                .speed(speed)
                .looping(i % 2 == 0)
                .legacy_props(false)
                .to_string()
                .len();
            mono_bytes += bytes;
        }
        let mono_elapsed = t_mono.elapsed();

        let t_split = std::time::Instant::now();
        let mut split_bytes = 0usize;
        for i in 0..iterations {
            let speed = 1.0 + (i % 5) as f32 * 0.25;
            let playback = PlaybackOptions {
                speed,
                repeat_count: if i % 2 == 0 {
                    RepeatCount::Infinite
                } else {
                    RepeatCount::Once
                },
                ..PlaybackOptions::default()
            };
            split_bytes += playback.to_prop_json(false).to_string().len();
        }
        let split_elapsed = t_split.elapsed();

        let reduction = 1.0 - (split_bytes as f64 / mono_bytes as f64);
        assert!(
            reduction > 0.99,
            "expected >99% byte reduction, got {:.2}% ({split_bytes} vs {mono_bytes})",
            reduction * 100.0
        );
        assert!(
            split_elapsed < mono_elapsed,
            "expected split props ({split_elapsed:?}) faster than monolithic ({mono_elapsed:?})"
        );
        eprintln!(
            "[perf] split props: {split_bytes} B ({split_elapsed:?}) vs monolithic: {mono_bytes} B ({mono_elapsed:?}) — {:.2}% reduction",
            reduction * 100.0
        );
    }

    #[test]
    fn controlled_mode_disables_autoplay_and_reverse_direction_applies_sign() {
        let builder = lottie("{}")
            .autoplay(true)
            .speed(-5.0)
            .direction(Direction::Reverse);
        let (_, playback_controlled, _) = builder.split_props(true);
        assert_eq!(playback_controlled["autoplay"], false);
        assert_eq!(playback_controlled["controlled"], true);
        // Invalid negative speed falls back to 1.0 before applying Direction::Reverse.
        assert_eq!(playback_controlled["speed"], -1.0);

        let (_, playback_auto, _) = lottie("{}")
            .speed(2.5)
            .direction(Direction::Reverse)
            .split_props(false);
        assert_eq!(playback_auto["autoplay"], true);
        assert_eq!(playback_auto["speed"], -2.5);
    }

    #[test]
    fn repeat_count_clamps_without_wrapping_to_infinite() {
        let (_, once, _) = lottie("{}")
            .repeat_count(RepeatCount::Times(0))
            .split_props(false);
        assert_eq!(once["repeatCount"], 0);

        let (_, huge, _) = lottie("{}")
            .repeat_count(RepeatCount::Times(u32::MAX))
            .split_props(false);
        assert_eq!(huge["repeatCount"], i32::MAX);

        let (_, inf, _) = lottie("{}")
            .repeat_count(RepeatCount::Infinite)
            .split_props(false);
        assert_eq!(inf["repeatCount"], -1);
    }

    #[test]
    fn segments_reduced_motion_and_overrides_sanitize_extremes() {
        let (_, playback_rev, render_nan) = lottie("{}")
            .segment(Segment::Progress { min: 0.8, max: 0.2 })
            .reduced_motion(ReducedMotionPolicy::StaticProgress(f32::NAN))
            .property_override(PropertyOverride::Opacity {
                keypath: vec!["Layer".into()],
                percent: 255,
            })
            .property_override(PropertyOverride::StrokeWidth {
                keypath: vec!["Layer".into()],
                width: -3.0,
            })
            .property_override(PropertyOverride::StrokeWidth {
                keypath: vec!["Layer".into()],
                width: f32::INFINITY,
            })
            .property_override(PropertyOverride::Color {
                keypath: vec!["**".into()],
                argb: 0xFF00_0000,
            })
            .split_props(false);
        assert_eq!(playback_rev["segment"]["min"], 0.20000000298023224);
        assert_eq!(playback_rev["segment"]["max"], 0.800000011920929);
        assert_eq!(render_nan["reducedMotion"]["progress"], 0.0);
        assert_eq!(render_nan["overrides"][0]["value"], 100);
        assert_eq!(render_nan["overrides"][1]["value"], 0.0);
        assert_eq!(render_nan["overrides"][2]["value"], 0.0);
        assert_eq!(render_nan["overrides"][3]["value"], 0xFF00_0000u32 as i32);

        let (_, playback_clamped, render_hi) = lottie("{}")
            .segment(Segment::Progress {
                min: -2.0,
                max: 5.0,
            })
            .reduced_motion(ReducedMotionPolicy::StaticProgress(2.5))
            .split_props(false);
        assert_eq!(playback_clamped["segment"]["min"], 0.0);
        assert_eq!(playback_clamped["segment"]["max"], 1.0);
        assert_eq!(render_hi["reducedMotion"]["progress"], 1.0);

        let (_, playback_frames, _) = lottie("{}")
            .segment(Segment::Frames { min: 10, max: 10 })
            .split_props(false);
        assert_eq!(
            playback_frames["segment"],
            json!({ "kind": "frames", "min": 10, "max": 10 })
        );

        let (_, playback_marker, _) = lottie("{}")
            .segment(Segment::Marker("intro".into()))
            .split_props(false);
        assert_eq!(
            playback_marker["segment"],
            json!({ "kind": "marker", "name": "intro" })
        );
    }

    #[test]
    fn cache_policy_separates_source_kinds_and_omits_blank_keys() {
        let (json_src, _, _) = lottie("animations/pulse.json").split_props(false);
        let (asset_src, _, _) = lottie_asset("animations/pulse.json").split_props(false);
        let json_key = json_src.unwrap()["cacheKey"].as_str().unwrap().to_owned();
        let asset_key = asset_src.unwrap()["cacheKey"].as_str().unwrap().to_owned();
        assert!(json_key.starts_with("json:"));
        assert!(asset_key.starts_with("asset:"));
        assert_ne!(json_key, asset_key);

        let (blank_key, _, _) = lottie("{}")
            .cache(CachePolicy::Key("   ".into()))
            .split_props(false);
        assert!(blank_key.unwrap().get("cacheKey").is_none());

        let (disabled, _, _) = lottie("{}").cache(CachePolicy::Disabled).split_props(false);
        assert!(disabled.unwrap().get("cacheKey").is_none());
    }

    #[test]
    fn controller_payloads_handle_extreme_values() {
        assert_eq!(
            controller::command_payload_seek_progress(-0.0),
            Some(json!({ "progress": 0.0 }))
        );
        assert_eq!(
            controller::command_payload_seek_progress(-1e10),
            Some(json!({ "progress": 0.0 }))
        );
        assert_eq!(
            controller::command_payload_seek_progress(1e10),
            Some(json!({ "progress": 1.0 }))
        );
        assert_eq!(
            controller::command_payload_seek_progress(f32::NEG_INFINITY),
            None
        );
        assert_eq!(controller::command_payload_set_speed(f32::INFINITY), None);
        assert_eq!(
            controller::command_payload_set_speed(f32::NEG_INFINITY),
            None
        );
        assert_eq!(
            controller::command_payload_set_speed(f32::MIN_POSITIVE),
            Some(json!({ "speed": f32::MIN_POSITIVE }))
        );
        assert_eq!(
            controller::command_payload_repeat_count(RepeatCount::Times(u32::MAX)),
            json!({ "count": i32::MAX })
        );
        assert_eq!(
            controller::command_payload_color_override(&[], 0x1234_5678),
            json!({ "keypath": [], "argb": 0x1234_5678i32 })
        );
    }
}
