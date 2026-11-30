//! A performance report (issue #172, `docs/specs/server.md` §5.12): what a client sends once per
//! play session and again on leave, cumulative, so the newest report of a session replaces the
//! older. It holds no account, character, email or IP: the session id is random per page load.
//!
//! A field of the wrong kind or out of its set (`graphics`, `frameCap`, `zone`, the hitch causes)
//! refuses the report; a number out of range is clamped; an unknown browser or OS is `other`.

use std::collections::BTreeMap;

use rb_kernel_core::FieldError;
use uuid::Uuid;

/// Days a report is kept (the `perf.prune` job deletes older rows).
pub const RETENTION_DAYS: i64 = 30;

/// The Graphics setting values of the client (`mmo-settings.ts`).
pub const GRAPHICS: &[&str] = &["auto", "high", "medium", "low"];
/// The Frame rate setting values: the most frames a second, 0 for the display refresh.
pub const FRAME_CAPS: &[u32] = &[0, 30, 60];
/// The browser families stored; anything else is `other`.
pub const BROWSERS: &[&str] = &[
    "chrome", "edge", "firefox", "safari", "samsung", "opera", "other",
];
/// The OS families stored; anything else is `other`.
pub const OSES: &[&str] = &[
    "windows", "macos", "linux", "android", "ios", "chromeos", "other",
];

const MAX_GPU_CHARS: usize = 160;
const MAX_ZONE_CHARS: usize = 32;
const MAX_CAUSES: usize = 16;
const MAX_CAUSE_CHARS: usize = 32;

/// A report as the client sent it (the HTTP layer's JSON, already typed).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportInput {
    pub session_id: String,
    pub play_seconds: u32,
    pub frames: u32,
    pub fps_avg: f64,
    pub fps_p5: f64,
    pub frame_p50_ms: f64,
    pub frame_p95_ms: f64,
    pub frame_p99_ms: f64,
    pub hitch50_per_min: f64,
    pub hitch100_per_min: f64,
    pub hitch_causes: Option<BTreeMap<String, u32>>,
    pub graphics: String,
    pub frame_cap: u32,
    pub auto_scale: f64,
    pub gpu: String,
    pub browser: String,
    pub browser_major: u32,
    pub os: String,
    pub touch: bool,
    pub screen_w: u32,
    pub screen_h: u32,
    pub dpr: f64,
    pub first_load_ms: Option<u32>,
    pub sign_in_ms: Option<u32>,
    pub zone: String,
}

/// A valid report, every number in range, ready to store.
#[derive(Debug, Clone, PartialEq)]
pub struct PerfReport {
    pub session_id: Uuid,
    pub play_seconds: i32,
    pub frames: i32,
    pub fps_avg: f32,
    pub fps_p5: f32,
    pub frame_p50_ms: f32,
    pub frame_p95_ms: f32,
    pub frame_p99_ms: f32,
    pub hitch50_per_min: f32,
    pub hitch100_per_min: f32,
    pub hitch_causes: Option<BTreeMap<String, i32>>,
    pub graphics: String,
    pub frame_cap: i16,
    pub auto_scale: f32,
    pub gpu: String,
    /// Read from `gpu` by [`gpu_vendor`].
    pub gpu_vendor: String,
    pub browser: String,
    pub browser_major: i16,
    pub os: String,
    pub touch: bool,
    pub screen_w: i16,
    pub screen_h: i16,
    pub dpr: f32,
    pub first_load_ms: Option<i32>,
    pub sign_in_ms: Option<i32>,
    pub zone: String,
}

/// `v` within `[lo, hi]`; a non-finite value is `lo`.
fn clamp(v: f64, lo: f64, hi: f64) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi) as f32
    } else {
        lo as f32
    }
}

fn clamp_u(v: u32, hi: u32) -> i32 {
    v.min(hi) as i32
}

/// `s` lowercased when it is one of `set`, else `other`.
fn family(s: &str, set: &[&str]) -> String {
    let l = s.trim().to_ascii_lowercase();
    if set.contains(&l.as_str()) {
        l
    } else {
        "other".to_owned()
    }
}

/// Lowercase letters, digits and `extra`, `1..=max` of them (`min` 0 allows empty).
fn token(s: &str, min: usize, max: usize, extra: &str) -> bool {
    (min..=max).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(c))
}

/// The GPU string without control characters, trimmed to [`MAX_GPU_CHARS`] characters.
fn gpu_text(s: &str) -> String {
    let t: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_GPU_CHARS)
        .collect();
    let t = t.trim();
    if t.is_empty() {
        "unknown".to_owned()
    } else {
        t.to_owned()
    }
}

/// The GPU vendor of a WebGL renderer string (`WEBGL_debug_renderer_info` unmasked, or the masked
/// `RENDERER`): software renderers first, since an ANGLE string names its backend too.
pub fn gpu_vendor(gpu: &str) -> &'static str {
    let g = gpu.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| g.contains(w));
    if has(&[
        "swiftshader",
        "llvmpipe",
        "softpipe",
        "basic render",
        "software",
    ]) {
        "software"
    } else if has(&["nvidia", "geforce", "quadro", "tesla"]) {
        "nvidia"
    } else if has(&["amd", "radeon", "ati technologies"]) {
        "amd"
    } else if has(&["intel"]) {
        "intel"
    } else if has(&["apple"]) {
        "apple"
    } else if has(&["adreno", "qualcomm"]) {
        "qualcomm"
    } else if has(&["mali", "immortalis"]) {
        "arm"
    } else if has(&["powervr", "imagination"]) {
        "imagination"
    } else if has(&["microsoft", "d3d12", "direct3d"]) {
        "microsoft"
    } else {
        "other"
    }
}

/// Checks and clamps a report; the errors name the body fields at fault.
pub fn validate(r: &ReportInput) -> Result<PerfReport, Vec<FieldError>> {
    let mut errs = Vec::new();
    let session_id = match Uuid::parse_str(r.session_id.trim()) {
        Ok(id) => Some(id),
        Err(_) => {
            errs.push(FieldError::new("body.sessionId", "a UUID"));
            None
        }
    };
    if r.frames == 0 {
        errs.push(FieldError::new("body.frames", "at least one frame"));
    }
    if !GRAPHICS.contains(&r.graphics.as_str()) {
        errs.push(FieldError::new(
            "body.graphics",
            "auto, high, medium or low",
        ));
    }
    if !FRAME_CAPS.contains(&r.frame_cap) {
        errs.push(FieldError::new("body.frameCap", "0, 30 or 60"));
    }
    if !token(&r.zone, 0, MAX_ZONE_CHARS, ":_-") {
        errs.push(FieldError::new(
            "body.zone",
            "up to 32 of a-z, 0-9, ':', '_', '-'",
        ));
    }
    let hitch_causes = match &r.hitch_causes {
        None => None,
        Some(m) if m.len() > MAX_CAUSES => {
            errs.push(FieldError::new("body.hitchCauses", "at most 16 causes"));
            None
        }
        Some(m) => {
            if m.keys().all(|k| token(k, 1, MAX_CAUSE_CHARS, "_.-")) {
                Some(
                    m.iter()
                        .map(|(k, v)| (k.clone(), clamp_u(*v, 1_000_000)))
                        .collect(),
                )
            } else {
                errs.push(FieldError::new(
                    "body.hitchCauses",
                    "cause names are 1 to 32 of a-z, 0-9, '_', '.', '-'",
                ));
                None
            }
        }
    };
    let (Some(session_id), true) = (session_id, errs.is_empty()) else {
        return Err(errs);
    };
    let gpu = gpu_text(&r.gpu);
    Ok(PerfReport {
        session_id,
        play_seconds: clamp_u(r.play_seconds, 86_400),
        frames: clamp_u(r.frames, 10_000_000),
        fps_avg: clamp(r.fps_avg, 0.0, 1_000.0),
        fps_p5: clamp(r.fps_p5, 0.0, 1_000.0),
        frame_p50_ms: clamp(r.frame_p50_ms, 0.0, 10_000.0),
        frame_p95_ms: clamp(r.frame_p95_ms, 0.0, 10_000.0),
        frame_p99_ms: clamp(r.frame_p99_ms, 0.0, 10_000.0),
        hitch50_per_min: clamp(r.hitch50_per_min, 0.0, 1_200.0),
        hitch100_per_min: clamp(r.hitch100_per_min, 0.0, 600.0),
        hitch_causes,
        graphics: r.graphics.clone(),
        frame_cap: r.frame_cap as i16,
        auto_scale: clamp(r.auto_scale, 0.0, 4.0),
        gpu_vendor: gpu_vendor(&gpu).to_owned(),
        gpu,
        browser: family(&r.browser, BROWSERS),
        browser_major: r.browser_major.min(999) as i16,
        os: family(&r.os, OSES),
        touch: r.touch,
        screen_w: r.screen_w.min(16_384) as i16,
        screen_h: r.screen_h.min(16_384) as i16,
        dpr: clamp(r.dpr, 0.25, 8.0),
        first_load_ms: r.first_load_ms.map(|v| clamp_u(v, 600_000)),
        sign_in_ms: r.sign_in_ms.map(|v| clamp_u(v, 3_600_000)),
        zone: r.zone.clone(),
    })
}

/// A valid report of a desktop session (the tests).
#[cfg(test)]
pub(crate) fn sample() -> ReportInput {
    ReportInput {
        session_id: "3f2b8c1e-6a2d-4f5b-9c1a-0d9e8f7a6b5c".into(),
        play_seconds: 240,
        frames: 14_000,
        fps_avg: 58.3,
        fps_p5: 41.2,
        frame_p50_ms: 16.6,
        frame_p95_ms: 24.3,
        frame_p99_ms: 38.0,
        hitch50_per_min: 0.5,
        hitch100_per_min: 0.25,
        hitch_causes: None,
        graphics: "auto".into(),
        frame_cap: 60,
        auto_scale: 0.85,
        gpu: "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)"
            .into(),
        browser: "chrome".into(),
        browser_major: 131,
        os: "windows".into(),
        touch: false,
        screen_w: 1920,
        screen_h: 1080,
        dpr: 1.25,
        first_load_ms: Some(3_200),
        sign_in_ms: Some(4_100),
        zone: "ow:0:0".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_report_is_kept_as_sent() {
        let r = validate(&sample()).unwrap();
        assert_eq!(r.gpu_vendor, "nvidia");
        assert_eq!(r.browser, "chrome");
        assert_eq!(r.frame_cap, 60);
        assert_eq!(r.zone, "ow:0:0");
        assert!((r.frame_p95_ms - 24.3).abs() < 1e-4);
    }

    #[test]
    fn numbers_are_clamped_and_families_folded() {
        let r = validate(&ReportInput {
            play_seconds: 999_999,
            fps_avg: 1e9,
            frame_p99_ms: -5.0,
            dpr: 100.0,
            screen_w: 99_999,
            browser: "NetscapeNavigator".into(),
            os: "MacOS".into(),
            gpu: format!("Apple M2\u{0}\n{}", "x".repeat(500)),
            first_load_ms: Some(u32::MAX),
            ..sample()
        })
        .unwrap();
        assert_eq!(r.play_seconds, 86_400);
        assert_eq!(r.fps_avg, 1_000.0);
        assert_eq!(r.frame_p99_ms, 0.0);
        assert_eq!(r.dpr, 8.0);
        assert_eq!(r.screen_w, 16_384);
        assert_eq!(r.browser, "other");
        assert_eq!(r.os, "macos");
        assert_eq!(r.gpu.chars().count(), MAX_GPU_CHARS);
        assert!(r.gpu.starts_with("Apple M2x"), "{}", r.gpu);
        assert_eq!(r.gpu_vendor, "apple");
        assert_eq!(r.first_load_ms, Some(600_000));
    }

    #[test]
    fn a_malformed_report_names_its_fields() {
        let mut causes = BTreeMap::new();
        causes.insert("Shader Compile!".to_owned(), 3);
        let errs = validate(&ReportInput {
            session_id: "user-42".into(),
            frames: 0,
            graphics: "ultra".into(),
            frame_cap: 144,
            zone: "../../etc".into(),
            hitch_causes: Some(causes),
            ..sample()
        })
        .unwrap_err();
        let at: Vec<_> = errs.iter().filter_map(|e| e.location.clone()).collect();
        assert_eq!(
            at,
            [
                "body.sessionId",
                "body.frames",
                "body.graphics",
                "body.frameCap",
                "body.zone",
                "body.hitchCauses"
            ]
        );
    }

    #[test]
    fn vendors_of_common_renderer_strings() {
        for (gpu, want) in [
            (
                "ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)",
                "intel",
            ),
            (
                "ANGLE (AMD, AMD Radeon RX 6600 Direct3D11 vs_5_0 ps_5_0, D3D11)",
                "amd",
            ),
            ("Apple GPU", "apple"),
            ("Adreno (TM) 650", "qualcomm"),
            ("Mali-G78 MC14", "arm"),
            ("PowerVR Rogue GE8320", "imagination"),
            (
                "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)), SwiftShader driver)",
                "software",
            ),
            ("Microsoft Basic Render Driver", "software"),
            ("WebKit WebGL", "other"),
        ] {
            assert_eq!(gpu_vendor(gpu), want, "{gpu}");
        }
    }
}
