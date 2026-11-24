//! Local battery history: one JSON file of timestamped samples, used to
//! derive an average discharge rate, an estimated remaining autonomy, and
//! the last time the device was seen fully charged.
//!
//! Deliberately simple: no database, no background flush thread — this
//! writes a few hundred small structs at most (see `MAX_SAMPLES`), so a
//! synchronous `fs::write` on every recorded sample is cheap enough.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "battery-history.json";

/// Caps file growth. At the sampling cadence below (at most one sample per
/// 10 minutes, barring a state change) this covers roughly 30 days.
const MAX_SAMPLES: usize = 4320;

/// A sample is only recorded if this much time passed since the last one,
/// *unless* the percentage or charging state actually changed — this keeps
/// the file small while still capturing every real transition.
const MIN_SAMPLE_INTERVAL_SECS: i64 = 600;

/// Discharge-rate estimation ignores samples older than this — battery wear
/// and usage patterns drift, so a rate from three weeks ago is misleading.
const AUTONOMY_LOOKBACK_SECS: i64 = 48 * 3600;

/// Require at least this much elapsed time in the discharging run used for
/// the estimate, so two samples a minute apart don't produce a wild
/// extrapolation.
const MIN_DISCHARGE_WINDOW_SECS: i64 = 20 * 60;

pub fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatterySample {
    pub timestamp: i64,
    pub percentage: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedHistory {
    samples: Vec<BatterySample>,
    last_full_charge_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryHistorySummary {
    pub samples: Vec<BatterySample>,
    pub average_discharge_pct_per_hour: Option<f64>,
    pub estimated_autonomy_hours: Option<f64>,
    pub last_full_charge_at: Option<i64>,
}

pub struct BatteryHistoryStore {
    path: Option<PathBuf>,
    data: PersistedHistory,
}

impl BatteryHistoryStore {
    pub fn load(app: &AppHandle) -> Self {
        let path = app.path().app_data_dir().ok().map(|dir| dir.join(FILE_NAME));
        let data = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self { path, data }
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string(&self.data) {
            let _ = std::fs::write(path, raw);
        }
    }

    /// Appends a sample if it's meaningfully new (see `MIN_SAMPLE_INTERVAL_SECS`),
    /// updates `last_full_charge_at` when the battery is observed at or above
    /// 99%, and trims the oldest entries past `MAX_SAMPLES`.
    pub fn record(&mut self, now: i64, percentage: u8, charging: bool) {
        if percentage >= 99 {
            self.data.last_full_charge_at = Some(now);
        }

        let should_append = match self.data.samples.last() {
            None => true,
            Some(last) => last.percentage != percentage || last.charging != charging || now - last.timestamp >= MIN_SAMPLE_INTERVAL_SECS,
        };
        if !should_append {
            return;
        }

        self.data.samples.push(BatterySample { timestamp: now, percentage, charging });
        if self.data.samples.len() > MAX_SAMPLES {
            let overflow = self.data.samples.len() - MAX_SAMPLES;
            self.data.samples.drain(0..overflow);
        }
        self.save();
    }

    /// Average %/hour drop over the most recent unbroken run of
    /// non-charging samples within `AUTONOMY_LOOKBACK_SECS`, or `None` when
    /// there isn't enough recent discharging history to say anything
    /// meaningful — never extrapolated from a single reading.
    fn recent_discharge_rate(&self, now: i64) -> Option<f64> {
        let cutoff = now - AUTONOMY_LOOKBACK_SECS;
        let recent: Vec<&BatterySample> = self.data.samples.iter().filter(|s| s.timestamp >= cutoff).collect();

        let mut run_end = recent.len();
        while run_end > 0 && recent[run_end - 1].charging {
            run_end -= 1;
        }
        let mut run_start = run_end;
        while run_start > 0 && !recent[run_start - 1].charging {
            run_start -= 1;
        }
        let run = &recent[run_start..run_end];
        let (first, last) = (run.first()?, run.last()?);
        if first.timestamp == last.timestamp {
            return None;
        }

        let elapsed_secs = last.timestamp - first.timestamp;
        if elapsed_secs < MIN_DISCHARGE_WINDOW_SECS {
            return None;
        }
        let elapsed_hours = elapsed_secs as f64 / 3600.0;
        let dropped = first.percentage as f64 - last.percentage as f64;
        if dropped <= 0.0 {
            return None;
        }
        Some(dropped / elapsed_hours)
    }

    pub fn summary(&self, now: i64, current_percentage: Option<u8>, currently_charging: bool) -> BatteryHistorySummary {
        let rate = self.recent_discharge_rate(now);
        let estimated_autonomy_hours = match (rate, current_percentage, currently_charging) {
            (Some(r), Some(pct), false) if r > 0.0 => Some(pct as f64 / r),
            _ => None,
        };
        BatteryHistorySummary {
            samples: self.data.samples.clone(),
            average_discharge_pct_per_hour: rate,
            estimated_autonomy_hours,
            last_full_charge_at: self.data.last_full_charge_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store_with(samples: Vec<BatterySample>) -> BatteryHistoryStore {
        BatteryHistoryStore { path: None, data: PersistedHistory { samples, last_full_charge_at: None } }
    }

    #[test]
    fn no_samples_means_no_estimate() {
        let store = store_with(vec![]);
        let summary = store.summary(1_000_000, Some(50), false);
        assert_eq!(summary.estimated_autonomy_hours, None);
        assert_eq!(summary.average_discharge_pct_per_hour, None);
    }

    #[test]
    fn single_sample_is_not_enough_to_estimate() {
        let store = store_with(vec![BatterySample { timestamp: 0, percentage: 80, charging: false }]);
        let summary = store.summary(10_000, Some(80), false);
        assert_eq!(summary.estimated_autonomy_hours, None);
    }

    #[test]
    fn estimates_autonomy_from_a_clean_discharge_run() {
        // Drops 10% over 2 hours while not charging -> 5%/h. At 40% left,
        // that's 8h remaining.
        let store = store_with(vec![
            BatterySample { timestamp: 0, percentage: 50, charging: false },
            BatterySample { timestamp: 7200, percentage: 40, charging: false },
        ]);
        let summary = store.summary(7200, Some(40), false);
        assert_eq!(summary.average_discharge_pct_per_hour, Some(5.0));
        assert_eq!(summary.estimated_autonomy_hours, Some(8.0));
    }

    #[test]
    fn a_charging_sample_breaks_the_run_used_for_the_estimate() {
        let store = store_with(vec![
            BatterySample { timestamp: 0, percentage: 50, charging: false },
            BatterySample { timestamp: 3600, percentage: 45, charging: true },
            BatterySample { timestamp: 7200, percentage: 60, charging: true },
            BatterySample { timestamp: 10800, percentage: 58, charging: false },
            BatterySample { timestamp: 14400, percentage: 56, charging: false },
        ]);
        // Only the trailing non-charging run (58% -> 56% over 1h) should count.
        let summary = store.summary(14400, Some(56), false);
        assert_eq!(summary.average_discharge_pct_per_hour, Some(2.0));
    }

    #[test]
    fn currently_charging_never_reports_an_autonomy_estimate() {
        let store = store_with(vec![
            BatterySample { timestamp: 0, percentage: 50, charging: false },
            BatterySample { timestamp: 7200, percentage: 40, charging: false },
        ]);
        let summary = store.summary(7200, Some(40), true);
        assert_eq!(summary.estimated_autonomy_hours, None);
    }

    #[test]
    fn full_charge_timestamp_updates_on_each_observation_at_or_above_99_percent() {
        let mut store = store_with(vec![]);
        store.record(100, 50, true);
        store.record(200, 99, true);
        assert_eq!(store.data.last_full_charge_at, Some(200));
        store.record(10_000, 95, false);
        assert_eq!(store.data.last_full_charge_at, Some(200));
        store.record(20_000, 100, false);
        assert_eq!(store.data.last_full_charge_at, Some(20_000));
    }

    #[test]
    fn samples_are_deduped_unless_state_changes_or_interval_elapsed() {
        let mut store = store_with(vec![]);
        store.record(0, 50, false);
        store.record(1, 50, false); // same state, too soon -> skipped
        assert_eq!(store.data.samples.len(), 1);
        store.record(2, 49, false); // percentage changed -> recorded
        assert_eq!(store.data.samples.len(), 2);
        store.record(MIN_SAMPLE_INTERVAL_SECS + 2, 49, false); // interval elapsed -> recorded
        assert_eq!(store.data.samples.len(), 3);
    }

    #[test]
    fn caps_sample_count() {
        let mut store = store_with(vec![]);
        for i in 0..(MAX_SAMPLES + 50) {
            // Force every call to append by changing percentage each time.
            store.record(i as i64 * MIN_SAMPLE_INTERVAL_SECS, (i % 100) as u8, false);
        }
        assert_eq!(store.data.samples.len(), MAX_SAMPLES);
    }
}
