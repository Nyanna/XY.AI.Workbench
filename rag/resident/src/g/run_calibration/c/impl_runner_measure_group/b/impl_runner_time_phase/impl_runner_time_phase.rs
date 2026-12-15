use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::c::combination::Combination;
use crate::a::counters::Counters;
use crate::a::discard_reason::DiscardReason;
use crate::b::outcome::Outcome;
use crate::a::probe_error::ProbeError;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;
use std::vec::Vec;
use crate::a::calibration_error::CalibrationError::Backend;
use crate::a::discard_reason::DiscardReason::Other;
use crate::a::probe_error::ProbeError::Fatal;
use crate::a::probe_error::ProbeError::Interrupted;
use crate::a::probe_error::ProbeError::Rejected;
use crate::a::probe_error::ProbeError::Unavailable;
use crate::a::skip_reason::SkipReason::DeviceUnavailable;
use crate::b::outcome::Outcome::Discarded;
use crate::b::outcome::Outcome::Skipped;

impl<'a> Runner<'a> {
    pub(crate) fn time_phase(
        &mut self,
        group: &[Combination],
        slots: &mut [SlotCalibration],
    ) -> Result<(), CalibrationError> {
        let n = group.len();
        let backend = self.backend;
        let cfg = self.cfg;
        let mut anchor = slots.iter().position(|s| s.result.is_none());
        let mut round = 0usize;
        loop {
            let active: Vec<usize> = (0..n)
                .filter(|&i| slots[i].result.is_none())
                .collect();
            if active.is_empty() {
                return Ok(());
            }
            if anchor.map_or(true, |a| slots[a].result.is_some()) {
                anchor = active.first().copied();
            }
            let order: Vec<usize> = if round % 2 == 0 {
                active
            } else {
                active.into_iter().rev().collect()
            };
            let mut round_t: Vec<Option<f64>> = vec![None; n];
            for &i in &order {
                if slots[i].result.is_some() {
                    continue;
                }
                if self.out_of_budget() {
                    self.finish_on_budget(slots);
                    return Ok(());
                }
                let slot = &mut slots[i];
                slot.attempts += 1;
                slot.first.get_or_insert_with(Instant::now);
                self.counters.attempts += 1;
                let mut lost = false;
                match backend
                    .time(&group[i], &self.seq, cfg.time_window, cfg.chunk_budget)
                {
                    Ok(d) => {
                        let t = d.as_secs_f64();
                        slot.samples.push(t);
                        round_t[i] = Some(t);
                    }
                    Err(ProbeError::Failed(m)) => {
                        slot.result = Some(Discarded(DiscardReason::Failed(m)));
                        lost = true;
                    }
                    Err(Rejected(m)) => {
                        slot.result = Some(Discarded(Other(m)));
                        lost = true;
                    }
                    Err(Interrupted) => {
                        self.counters.interruptions += 1;
                        self.pause();
                    }
                    Err(Unavailable) => {
                        if slot.samples.is_empty() {
                            slot.result = Some(
                                Skipped(DeviceUnavailable),
                            );
                            lost = true;
                        } else {
                            self.counters.interruptions += 1;
                            self.pause();
                        }
                    }
                    Err(Fatal(m)) => return Err(Backend(m)),
                }
                if lost && anchor == Some(i) {
                    anchor = slots.iter().position(|s| s.result.is_none());
                    for s in slots.iter_mut() {
                        s.ratios.clear();
                    }
                }
            }
            if let Some(a) = anchor {
                if let Some(ta) = round_t[a] {
                    if ta > 0.0 {
                        for i in 0..n {
                            if i != a && slots[i].result.is_none() {
                                if let Some(t) = round_t[i] {
                                    slots[i].ratios.push(t / ta);
                                }
                            }
                        }
                    }
                }
            }
            for i in 0..n {
                if Some(i) == anchor || slots[i].result.is_some() {
                    continue;
                }
                if let Some(o) = self.decide_non_anchor(i, slots) {
                    slots[i].result = Some(o);
                }
            }
            if let Some(a) = anchor {
                if slots[a].result.is_none() {
                    if let Some(o) = self.decide_anchor(a, slots) {
                        slots[a].result = Some(o);
                    }
                }
            }
            round += 1;
        }
    }
}
