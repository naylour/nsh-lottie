//! Pure, host-testable helpers shared with the Android JNI player.

/// Default epsilon below which consecutive progress seeks are skipped.
pub const DEFAULT_SEEK_EPSILON: f32 = 1e-5;

/// Filters normalized seek updates so non-finite or redundant values never cross JNI.
#[derive(Clone, Copy, Debug)]
pub struct SeekFilter {
    epsilon: f32,
    last: Option<f32>,
}

impl Default for SeekFilter {
    fn default() -> Self {
        Self::new(DEFAULT_SEEK_EPSILON)
    }
}

impl SeekFilter {
    /// Creates a new filter with the given minimum progress delta.
    pub const fn new(epsilon: f32) -> Self {
        Self {
            epsilon: if epsilon > 0.0 { epsilon } else { 0.0 },
            last: None,
        }
    }

    /// Returns `Some(clamped)` if `raw` should be forwarded to the native player.
    pub fn accept(&mut self, raw: f64) -> Option<f32> {
        if !raw.is_finite() {
            return None;
        }
        let clamped = (raw as f32).clamp(0.0, 1.0);
        if let Some(prev) = self.last
            && (clamped - prev).abs() < self.epsilon
        {
            return None;
        }
        self.last = Some(clamped);
        Some(clamped)
    }

    /// Clears the remembered progress (e.g. when a new composition is loaded).
    pub fn reset(&mut self) {
        self.last = None;
    }
}

/// Validates and converts a finite non-zero speed value without f32 overflow/underflow.
pub fn normalize_speed(raw: f64) -> Option<f32> {
    let narrowed = raw as f32;
    (narrowed.is_finite() && narrowed != 0.0).then_some(narrowed)
}

/// Extracts `widthDp` and `heightDp` from a native `"ready"` JSON payload.
pub fn parse_intrinsic_size_dp(json: &str) -> Option<(f32, f32)> {
    let width = extract_json_number(json, "\"widthDp\":")?;
    let height = extract_json_number(json, "\"heightDp\":")?;
    if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
        Some((width, height))
    } else {
        None
    }
}

fn extract_json_number(json: &str, key: &str) -> Option<f32> {
    let start = json.find(key)? + key.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(rest.len());
    rest[..end].parse::<f32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_filter_clamps_and_deduplicates() {
        let mut filter = SeekFilter::default();
        assert_eq!(filter.accept(f64::NAN), None);
        assert_eq!(filter.accept(f64::INFINITY), None);
        assert_eq!(filter.accept(-0.5), Some(0.0));
        assert_eq!(filter.accept(-0.1), None);
        assert_eq!(filter.accept(0.000_001), None);
        assert_eq!(filter.accept(0.25), Some(0.25));
        assert_eq!(filter.accept(1.5), Some(1.0));
        assert_eq!(filter.accept(1.0), None);
        filter.reset();
        assert_eq!(filter.accept(1.0), Some(1.0));
    }

    #[test]
    fn normalize_speed_rejects_invalid_and_overflowing_values() {
        assert_eq!(normalize_speed(0.0), None);
        assert_eq!(normalize_speed(-0.0), None);
        assert_eq!(normalize_speed(f64::NAN), None);
        assert_eq!(normalize_speed(f64::INFINITY), None);
        assert_eq!(normalize_speed(f64::NEG_INFINITY), None);
        assert_eq!(normalize_speed(1e-300), None);
        assert_eq!(normalize_speed(-1e-300), None);
        assert_eq!(normalize_speed(1e300), None);
        assert_eq!(normalize_speed(-1e300), None);
        assert_eq!(
            normalize_speed(f64::from(f32::MIN_POSITIVE)),
            Some(f32::MIN_POSITIVE)
        );
        assert_eq!(normalize_speed(-1.5), Some(-1.5));
        assert_eq!(normalize_speed(2.0), Some(2.0));
    }

    #[test]
    fn seek_filter_handles_extremes_signed_zero_and_epsilon_boundaries() {
        let mut exact = SeekFilter::new(0.0);
        assert_eq!(exact.accept(0.0), Some(0.0));
        assert_eq!(exact.accept(0.0), Some(0.0));
        assert_eq!(exact.accept(f64::MAX), Some(1.0));
        assert_eq!(exact.accept(f64::MIN), Some(0.0));

        let mut negative_eps = SeekFilter::new(-1.0);
        assert_eq!(negative_eps.accept(0.2), Some(0.2));
        assert_eq!(negative_eps.accept(0.2), Some(0.2));

        let mut filter = SeekFilter::default();
        assert_eq!(filter.accept(-0.0), Some(0.0));
        assert_eq!(filter.accept(0.0), None);
        assert_eq!(filter.accept(f64::from(DEFAULT_SEEK_EPSILON) * 0.5), None);
        assert_eq!(
            filter.accept(f64::from(DEFAULT_SEEK_EPSILON) * 2.0),
            Some(DEFAULT_SEEK_EPSILON * 2.0)
        );
        filter.reset();
        filter.reset();
        assert_eq!(
            filter.accept(f64::from(DEFAULT_SEEK_EPSILON) * 2.0),
            Some(DEFAULT_SEEK_EPSILON * 2.0)
        );
    }

    #[test]
    fn parses_intrinsic_size_edge_cases_without_panicking() {
        let sci = r#"{"widthDp": 1.5e2, "heightDp": 2.5e1}"#;
        assert_eq!(parse_intrinsic_size_dp(sci), Some((150.0, 25.0)));
        assert_eq!(
            parse_intrinsic_size_dp(r#"{"widthDp":-10,"heightDp":20}"#),
            None
        );
        assert_eq!(
            parse_intrinsic_size_dp(r#"{"widthDp":10,"heightDp":0}"#),
            None
        );
        assert_eq!(
            parse_intrinsic_size_dp(r#"{"widthDp":NaN,"heightDp":20}"#),
            None
        );
        assert_eq!(parse_intrinsic_size_dp(r#"{"widthDp":"#), None);
        assert_eq!(parse_intrinsic_size_dp(""), None);
    }

    #[test]
    fn parses_intrinsic_size_from_ready_json() {
        let payload = r#"{"durationMs":2000,"widthDp":176.5,"heightDp":88.0,"markers":[]}"#;
        assert_eq!(parse_intrinsic_size_dp(payload), Some((176.5, 88.0)));
        assert_eq!(
            parse_intrinsic_size_dp(r#"{"widthDp":0,"heightDp":88}"#),
            None
        );
        assert_eq!(parse_intrinsic_size_dp("{}"), None);
    }

    #[test]
    fn perf_seek_filter_eliminates_redundant_jni_calls() {
        let mut filter = SeekFilter::default();
        let total = 1_000usize;
        let mut forwarded = 0usize;
        for i in 0..total {
            // Simulate clamped lead-in (20%), eased motion (60%), and clamped settle tail (20%).
            let raw = if i < 200 {
                -0.05
            } else if i >= 800 {
                1.02
            } else {
                // Monotonic progress with 2 sub-epsilon held frames out of every 3.
                ((i - 200) / 3 * 3) as f64 / 600.0 + ((i - 200) % 3) as f64 * 1e-6
            };
            if filter.accept(raw).is_some() {
                forwarded += 1;
            }
        }
        let skipped_pct = 100.0 * (1.0 - forwarded as f64 / total as f64);
        eprintln!(
            "[perf] SeekFilter: {forwarded}/{total} JNI calls ({skipped_pct:.1}% eliminated)"
        );
        assert!(
            skipped_pct > 50.0,
            "expected >50% redundant seeks eliminated, got {skipped_pct:.1}%"
        );
    }
}
