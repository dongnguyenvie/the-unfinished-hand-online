//! The rules of a performance report: what a client may send, how each field is validated or
//! clamped, the GPU vendor read from the renderer string, and the shape of the staff summary. No IO.

mod report;
mod summary;

pub use report::{
    BROWSERS, FRAME_CAPS, GRAPHICS, OSES, PerfReport, RETENTION_DAYS, ReportInput, gpu_vendor,
    validate,
};
pub use summary::{CauseCount, Summary, SummaryRow};

#[cfg(test)]
pub(crate) use report::sample as sample_input;
