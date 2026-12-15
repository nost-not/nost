use serde::{Deserialize, Serialize};

/// Share of a work day that counts in the stats, e.g. 0.5 for a half day.
/// A worked day without a DayFraction counts as a full day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayFraction {
    pub day: String,
    pub fraction: f32,
}
