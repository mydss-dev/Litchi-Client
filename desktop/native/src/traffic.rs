use crate::core::RuntimeCounters;
use serde::Serialize;
use std::time::Instant;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct TrafficView {
    pub upload_bps: Option<u64>,
    pub download_bps: Option<u64>,
    pub session_bytes: Option<u64>,
    pub connections: usize,
}

/// Locally observed core totals, not server-billed traffic. A real DNS rebuild
/// creates a new counter epoch; retain the previous observed total without
/// pretending that an unreadable final counter can be reconstructed.
pub struct TrafficMeter {
    last: Option<(Instant, RuntimeCounters)>,
    epoch_last: Option<RuntimeCounters>,
    carried: Option<u64>,
    latest: Option<TrafficView>,
}
impl Default for TrafficMeter {
    fn default() -> Self {
        Self {
            last: None,
            epoch_last: None,
            carried: Some(0),
            latest: None,
        }
    }
}
fn total(c: RuntimeCounters) -> Option<u64> {
    c.upload_total.checked_add(c.download_total)
}
fn rate(delta: u64, micros: u128) -> Option<u64> {
    if micros == 0 {
        return None;
    }
    u64::try_from((u128::from(delta) * 1_000_000) / micros).ok()
}
impl TrafficMeter {
    pub fn unavailable(&mut self) {
        self.latest = None;
        self.last = None;
    }
    pub fn new_epoch(&mut self, final_counters: Option<RuntimeCounters>) {
        let valid = final_counters.filter(|c| {
            self.epoch_last.is_none_or(|last| {
                c.upload_total >= last.upload_total && c.download_total >= last.download_total
            })
        });
        self.carried = self
            .carried
            .and_then(|base| valid.and_then(total).and_then(|v| base.checked_add(v)));
        self.epoch_last = None;
        self.unavailable();
    }
    pub fn observe(&mut self, at: Instant, counters: RuntimeCounters) {
        let mut speeds = (None, None);
        if self.epoch_last.is_some_and(|last| {
            counters.upload_total < last.upload_total
                || counters.download_total < last.download_total
        }) {
            self.carried = None;
        }
        if let Some((last_at, last)) = self.last {
            if let (Some(up), Some(down)) = (
                counters.upload_total.checked_sub(last.upload_total),
                counters.download_total.checked_sub(last.download_total),
            ) {
                let elapsed = at.saturating_duration_since(last_at).as_micros();
                speeds = (rate(up, elapsed), rate(down, elapsed));
            } else {
                // A reset not initiated by our reload has an unknown final total.
                self.carried = None;
            }
        }
        self.latest = Some(TrafficView {
            upload_bps: speeds.0,
            download_bps: speeds.1,
            session_bytes: self
                .carried
                .and_then(|base| total(counters).and_then(|bytes| base.checked_add(bytes))),
            connections: counters.connections,
        });
        self.last = Some((at, counters));
        self.epoch_last = Some(counters);
    }
    pub fn latest(&self) -> Option<TrafficView> {
        self.latest
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn c(up: u64, down: u64, connections: usize) -> RuntimeCounters {
        RuntimeCounters {
            upload_total: up,
            download_total: down,
            connections,
        }
    }
    #[test]
    fn real_counter_math_handles_elapsed_time_epochs_and_unavailable_samples() {
        let t = Instant::now();
        let mut meter = TrafficMeter::default();
        assert_eq!(meter.latest(), None);
        meter.observe(t, c(100, 200, 1));
        assert_eq!(meter.latest().unwrap().upload_bps, None);
        meter.observe(t + Duration::from_millis(500), c(150, 300, 2));
        assert_eq!(
            meter.latest(),
            Some(TrafficView {
                upload_bps: Some(100),
                download_bps: Some(200),
                session_bytes: Some(450),
                connections: 2
            })
        );
        meter.new_epoch(Some(c(160, 320, 0)));
        assert_eq!(meter.latest(), None);
        meter.observe(t + Duration::from_secs(1), c(10, 20, 1));
        assert_eq!(meter.latest().unwrap().session_bytes, Some(510));
        assert_eq!(meter.latest().unwrap().download_bps, None);
        meter.unavailable();
        assert_eq!(meter.latest(), None);
        meter.observe(t + Duration::from_secs(2), c(50, 80, 2));
        assert_eq!(meter.latest().unwrap().session_bytes, Some(610));
        meter.unavailable();
        meter.observe(t + Duration::from_secs(3), c(1, 1, 1));
        assert_eq!(meter.latest().unwrap().session_bytes, None);
        assert_eq!(meter.latest().unwrap().upload_bps, None);
        meter.new_epoch(None);
        meter.observe(t + Duration::from_secs(4), c(10, 20, 1));
        assert_eq!(meter.latest().unwrap().session_bytes, None);
    }
}

#[cfg(test)]
#[test]
fn counters_decode_only_explicit_aggregate_fields() {
    let c: RuntimeCounters =
        serde_json::from_str(r#"{"uploadTotal":0,"downloadTotal":0,"connections":null}"#).unwrap();
    assert_eq!(c.connections, 0);
    let c:RuntimeCounters=serde_json::from_str(r#"{"uploadTotal":12,"downloadTotal":42,"connections":[{"metadata":{"host":"not exported"}},{}]}"#).unwrap();
    assert_eq!(c.connections, 2);
    assert_eq!(c.download_total, 42);
    assert!(
        serde_json::from_str::<RuntimeCounters>(r#"{"uploadTotal":12,"downloadTotal":42}"#)
            .is_err()
    );
    assert!(
        serde_json::from_str::<RuntimeCounters>(
            r#"{"uploadTotal":-1,"downloadTotal":42,"connections":[]}"#
        )
        .is_err()
    );
}
