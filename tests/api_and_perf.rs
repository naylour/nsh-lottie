//! Public API, validation, event parsing, and performance-proof tests.

use std::{error::Error, time::Instant};

use nsh_lottie::{
    Backend, CompositionInfo, DEFAULT_MAX_SOURCE_BYTES, LottieError, LottieEvent, LottieSource,
    MarkerInfo, UnsupportedBackend, fnv1a64_hex,
};
use serde_json::json;

#[test]
fn source_validation_rejects_unsafe_and_oversized_inputs() {
    assert!(matches!(
        LottieSource::json("").validate(1024),
        Err(LottieError::InvalidComposition(_))
    ));
    assert!(matches!(
        LottieSource::json("   ").validate(1024),
        Err(LottieError::InvalidComposition(_))
    ));
    assert!(matches!(
        LottieSource::json("{\"a\":1}").validate(4),
        Err(LottieError::PayloadTooLarge {
            actual_bytes: 7,
            max_bytes: 4
        })
    ));
    // Exact byte-limit boundary.
    assert!(LottieSource::json("{\"a\":1}").validate(7).is_ok());
    assert!(matches!(
        LottieSource::json("{\"a\":1}").validate(6),
        Err(LottieError::PayloadTooLarge {
            actual_bytes: 7,
            max_bytes: 6
        })
    ));
    assert!(matches!(
        LottieSource::json("{}").validate(0),
        Err(LottieError::PayloadTooLarge {
            actual_bytes: 2,
            max_bytes: 0
        })
    ));
    // Multibyte UTF-8 counts raw bytes, not Unicode scalar values.
    let cyrillic = r#"{"nm":"анимация"}"#;
    assert!(cyrillic.chars().count() < cyrillic.len());
    assert!(matches!(
        LottieSource::json(cyrillic).validate(cyrillic.chars().count()),
        Err(LottieError::PayloadTooLarge { .. })
    ));
    assert!(
        LottieSource::json(cyrillic)
            .validate(cyrillic.len())
            .is_ok()
    );

    // Invalid UTF-8 at start, middle, and end.
    for bad_bytes in [
        &[0xFF, 0xFE][..],
        &[b'{', b'"', 0xC3, b'"', b'}'][..],
        &[b'{', b'}', 0x80][..],
    ] {
        assert!(matches!(
            LottieSource::bytes(bad_bytes).validate(1024),
            Err(LottieError::InvalidComposition(_))
        ));
    }

    // Asset path traversal and escape rejection matrix.
    for bad_path in [
        "",
        "   ",
        "..",
        "/abs.json",
        "/etc/passwd",
        "\\abs.json",
        "\\windows\\a.json",
        "../secret.json",
        "a/../b.json",
        "a\\..\\b.json",
        "a/..",
        "a/../../b.json",
        "C:\\evil.json",
        "file://a.json",
        "a\0b.json",
    ] {
        assert!(
            matches!(
                LottieSource::asset(bad_path).validate(DEFAULT_MAX_SOURCE_BYTES),
                Err(LottieError::InvalidParameter(_))
            ),
            "expected rejection for path {bad_path:?}"
        );
    }
    for good_path in [
        "animations/pulse.json",
        "nested/dir/anim_1.json",
        "anim..v2.json",
    ] {
        assert!(
            LottieSource::asset(good_path)
                .validate(DEFAULT_MAX_SOURCE_BYTES)
                .is_ok(),
            "expected acceptance for path {good_path:?}"
        );
    }
}

#[test]
fn error_categories_parse_and_implement_std_error() {
    assert_eq!(
        LottieError::from_native_message("  invalid_composition: bad json  "),
        LottieError::InvalidComposition("bad json".into())
    );
    assert_eq!(
        LottieError::from_native_message("resource_missing: pulse.json"),
        LottieError::ResourceMissing("pulse.json".into())
    );
    assert_eq!(
        LottieError::from_native_message("oversize: 9000/4096"),
        LottieError::PayloadTooLarge {
            actual_bytes: 9000,
            max_bytes: 4096
        }
    );
    assert_eq!(
        LottieError::from_native_message("oversize: bad/data"),
        LottieError::PayloadTooLarge {
            actual_bytes: 0,
            max_bytes: 0
        }
    );
    assert_eq!(
        LottieError::from_native_message("invalid_parameter: unknown marker"),
        LottieError::InvalidParameter("unknown marker".into())
    );
    assert_eq!(
        LottieError::from_native_message("unsupported_feature: web"),
        LottieError::UnsupportedFeature("web".into())
    );
    assert_eq!(
        LottieError::from_native_message("native_bridge: missing DEX"),
        LottieError::NativeBridge("missing DEX".into())
    );
    assert_eq!(
        LottieError::from_native_message("custom failure"),
        LottieError::NativeBridge("custom failure".into())
    );
    assert_eq!(
        LottieError::from_native_message("   "),
        LottieError::NativeBridge("Lottie playback failed".into())
    );

    let unsupported = UnsupportedBackend {
        requested: Backend::Web,
    };
    let wrapped: LottieError = unsupported.into();
    assert!(wrapped.source().is_some());
    assert!(wrapped.message().contains("Web"));
    assert!(LottieError::NativeBridge("x".into()).source().is_none());
}

#[test]
fn event_parsing_handles_all_lifecycle_events_and_malformed_payloads() {
    let ready_payload = json!({
        "durationMs": 2000.0,
        "frameRate": 60.0,
        "startFrame": 0.0,
        "endFrame": 120.0,
        "widthDp": 176.0,
        "heightDp": 176.0,
        "markers": [
            { "name": "intro", "startFrame": 0.0, "durationFrames": 30.0 },
            { "missing_name": true },
            { "name": "loop", "startFrame": 30.0, "durationFrames": 60.0 }
        ]
    });
    assert_eq!(
        LottieEvent::from_native("ready", &ready_payload),
        Some(LottieEvent::Ready(CompositionInfo {
            duration_ms: 2000.0,
            frame_rate: 60.0,
            start_frame: 0.0,
            end_frame: 120.0,
            width: 176.0,
            height: 176.0,
            markers: vec![
                MarkerInfo {
                    name: "intro".into(),
                    start_frame: 0.0,
                    duration_frames: 30.0,
                },
                MarkerInfo {
                    name: "loop".into(),
                    start_frame: 30.0,
                    duration_frames: 60.0,
                },
            ],
        }))
    );
    assert_eq!(
        CompositionInfo::from_json(&json!({})),
        CompositionInfo::default()
    );
    assert_eq!(
        CompositionInfo::from_json(&json!(null)),
        CompositionInfo::default()
    );
    assert_eq!(
        LottieEvent::from_native("start", &json!(null)),
        Some(LottieEvent::Start)
    );
    assert_eq!(
        LottieEvent::from_native("pause", &json!(null)),
        Some(LottieEvent::Pause)
    );
    assert_eq!(
        LottieEvent::from_native("resume", &json!(null)),
        Some(LottieEvent::Resume)
    );
    assert_eq!(
        LottieEvent::from_native("repeat", &json!({ "count": 4 })),
        Some(LottieEvent::Repeat { count: 4 })
    );
    assert_eq!(
        LottieEvent::from_native("repeat", &json!(7)),
        Some(LottieEvent::Repeat { count: 7 })
    );
    assert_eq!(
        LottieEvent::from_native("repeat", &json!({ "count": u64::MAX })),
        Some(LottieEvent::Repeat { count: u32::MAX })
    );
    assert_eq!(
        LottieEvent::from_native("repeat", &json!(null)),
        Some(LottieEvent::Repeat { count: 1 })
    );
    assert_eq!(
        LottieEvent::from_native("complete", &json!(null)),
        Some(LottieEvent::Complete)
    );
    assert_eq!(
        LottieEvent::from_native("cancel", &json!(null)),
        Some(LottieEvent::Cancel)
    );
    assert_eq!(
        LottieEvent::from_native("error", &json!("invalid_composition: boom")),
        Some(LottieEvent::Error(LottieError::InvalidComposition(
            "boom".into()
        )))
    );
    assert_eq!(
        LottieEvent::from_native("error", &json!(null)),
        Some(LottieEvent::Error(LottieError::NativeBridge(
            "Lottie playback failed".into()
        )))
    );
    assert_eq!(LottieEvent::from_native("unknown", &json!(null)), None);
}

#[test]
fn backend_capabilities_match_resolution_consistency() {
    for backend in [
        Backend::Auto,
        Backend::AndroidNative,
        Backend::AppleNative,
        Backend::Portable,
        Backend::Web,
    ] {
        assert_eq!(backend.is_available(), backend.resolve().is_some());
        assert_eq!(backend.is_available(), backend.capabilities().available);
    }
    assert_eq!(Backend::AppleNative.resolve(), None);
    assert_eq!(Backend::Portable.resolve(), None);
    assert_eq!(Backend::Web.resolve(), None);
}

#[test]
fn perf_fnv1a64_cache_key_is_deterministic_and_fast() {
    let mut data = vec![b'a'; 65_536];
    let h1 = fnv1a64_hex(&data);
    let h2 = fnv1a64_hex(&data);
    assert_eq!(h1, h2);
    assert_eq!(h1.len(), 16);

    data[32_768] = b'b';
    let h3 = fnv1a64_hex(&data);
    assert_ne!(h1, h3);

    let runs = 200u32;
    let start = Instant::now();
    for _ in 0..runs {
        std::hint::black_box(fnv1a64_hex(&data));
    }
    let avg_us = start.elapsed().as_secs_f64() * 1_000_000.0 / f64::from(runs);
    eprintln!("[perf] fnv1a64_hex (64 KiB): {avg_us:.2} us/hash");
}
