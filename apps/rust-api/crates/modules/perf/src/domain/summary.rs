//! The staff summary of the stored reports (`adminPerfSummary`, `rb_bin_cli perf summary`).

use chrono::{DateTime, Utc};

/// One group of sessions: an OS, a browser and a GPU vendor, or every session (`total`).
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryRow {
    pub os: String,
    pub browser: String,
    pub gpu_vendor: String,
    pub sessions: i64,
    pub play_minutes: f64,
    /// The median over sessions of each session's p50 frame time.
    pub frame_p50_ms: f64,
    /// The median over sessions of each session's p95 frame time.
    pub frame_p95_ms: f64,
    /// The p95 over sessions of each session's p95 frame time: the worst sessions of the group.
    pub frame_p95_worst_ms: f64,
    /// The median over sessions of the average FPS.
    pub fps_avg: f64,
    /// Frames over 50 ms per minute of play, weighted by play time.
    pub hitch50_per_min: f64,
    /// Frames over 100 ms per minute of play, weighted by play time.
    pub hitch100_per_min: f64,
}

/// How often a hitch cause was logged, over every session of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CauseCount {
    pub cause: String,
    pub count: i64,
}

/// The summary of the reports received since `since`.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub days: u32,
    pub since: DateTime<Utc>,
    /// Every session of the window; `None` when there is none.
    pub total: Option<SummaryRow>,
    /// The groups, most sessions first.
    pub groups: Vec<SummaryRow>,
    /// The most logged hitch causes, most first.
    pub causes: Vec<CauseCount>,
}

impl Summary {
    /// The summary as a plain text table (the CLI and the local evidence).
    pub fn to_text(&self) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let _ = writeln!(
            s,
            "perf reports of the last {} days (since {})",
            self.days,
            self.since.format("%Y-%m-%d %H:%M UTC")
        );
        let _ = writeln!(
            s,
            "{:<9} {:<8} {:<11} {:>8} {:>8} {:>8} {:>8} {:>9} {:>6} {:>8} {:>8}",
            "os",
            "browser",
            "gpu",
            "sessions",
            "play_min",
            "p50_ms",
            "p95_ms",
            "p95_worst",
            "fps",
            "h50/min",
            "h100/min"
        );
        let line = |s: &mut String, r: &SummaryRow| {
            let _ = writeln!(
                s,
                "{:<9} {:<8} {:<11} {:>8} {:>8.1} {:>8.1} {:>8.1} {:>9.1} {:>6.1} {:>8.2} {:>8.2}",
                r.os,
                r.browser,
                r.gpu_vendor,
                r.sessions,
                r.play_minutes,
                r.frame_p50_ms,
                r.frame_p95_ms,
                r.frame_p95_worst_ms,
                r.fps_avg,
                r.hitch50_per_min,
                r.hitch100_per_min
            );
        };
        for r in &self.groups {
            line(&mut s, r);
        }
        match &self.total {
            Some(t) => line(&mut s, t),
            None => s.push_str("(no reports)\n"),
        }
        if !self.causes.is_empty() {
            s.push_str("hitch causes:");
            for c in &self.causes {
                let _ = write!(s, " {}={}", c.cause, c.count);
            }
            s.push('\n');
        }
        s
    }
}
