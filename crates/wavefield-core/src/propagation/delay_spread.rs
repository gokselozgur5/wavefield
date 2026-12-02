//! Multipath RMS delay spread and channel coherence bandwidth solver.

use std::{error::Error, fmt};

/// Input parameters for multipath power-delay-profile evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaySpreadInput<'a> {
    /// Excess arrival delays in nanoseconds (non-empty, finite, non-negative).
    pub delays_ns: &'a [f64],
    /// Relative tap powers in decibels (non-empty, finite, matching length).
    pub powers_db: &'a [f64],
}

/// Computed multipath excess delay, RMS delay spread, and coherence bandwidths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaySpreadResult {
    /// Power-weighted mean excess delay in nanoseconds.
    pub mean_excess_delay_ns: f64,
    /// Power-weighted root-mean-square (RMS) delay spread in nanoseconds.
    pub rms_delay_spread_ns: f64,
    /// 50% frequency-correlation coherence bandwidth in Hertz (`1 / (5 * sigma_tau)`),
    /// or `None` when `rms_delay_spread_ns == 0`.
    pub coherence_bw_50_hz: Option<f64>,
    /// 90% frequency-correlation coherence bandwidth in Hertz (`1 / (50 * sigma_tau)`),
    /// or `None` when `rms_delay_spread_ns == 0`.
    pub coherence_bw_90_hz: Option<f64>,
}

/// Validation errors for multipath delay spread calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelaySpreadError {
    /// No multipath taps were provided.
    EmptyTaps,
    /// Delay and power slices do not have equal lengths.
    LengthMismatch,
    /// A tap excess delay is non-finite or negative (`delay_ns < 0.0`).
    InvalidDelay,
    /// A tap power in dB is non-finite.
    NonFinitePower,
}

impl fmt::Display for DelaySpreadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::EmptyTaps => "multipath taps must not be empty",
            Self::LengthMismatch => "delays and powers must have equal lengths",
            Self::InvalidDelay => "tap delays must be finite and non-negative",
            Self::NonFinitePower => "tap powers must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for DelaySpreadError {}

impl DelaySpreadInput<'_> {
    /// Validate non-empty equal-length slices, finite non-negative delays, and finite powers.
    pub fn validate(self) -> Result<(), DelaySpreadError> {
        if self.delays_ns.len() != self.powers_db.len() {
            return Err(DelaySpreadError::LengthMismatch);
        }
        if self.delays_ns.is_empty() {
            return Err(DelaySpreadError::EmptyTaps);
        }
        if self.delays_ns.iter().any(|&d| !d.is_finite() || d < 0.0) {
            return Err(DelaySpreadError::InvalidDelay);
        }
        if self.powers_db.iter().any(|&p| !p.is_finite()) {
            return Err(DelaySpreadError::NonFinitePower);
        }
        Ok(())
    }
}

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute multipath mean excess delay, RMS delay spread, and 50%/90% coherence bandwidths.
pub fn delay_spread(input: DelaySpreadInput<'_>) -> Result<DelaySpreadResult, DelaySpreadError> {
    input.validate()?;
    let min_delay = input
        .delays_ns
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let max_power_db = input
        .powers_db
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);

    let (mut total_weight, mut weighted_shift) = (0.0, 0.0);
    for (&delay, &power_db) in input.delays_ns.iter().zip(input.powers_db) {
        let w = 10.0_f64.powf((power_db - max_power_db) / 10.0);
        total_weight += w;
        weighted_shift += w * (delay - min_delay);
    }

    let mean_shift = weighted_shift / total_weight;
    let mut weighted_sq = 0.0;
    for (&delay, &power_db) in input.delays_ns.iter().zip(input.powers_db) {
        let w = 10.0_f64.powf((power_db - max_power_db) / 10.0);
        let diff = (delay - min_delay) - mean_shift;
        weighted_sq += w * diff * diff;
    }

    let rms_delay_spread_ns = clean_zero((weighted_sq / total_weight).sqrt());
    let coherence_bw = |factor: f64| {
        (rms_delay_spread_ns > 0.0)
            .then(|| 1.0e9 / (factor * rms_delay_spread_ns))
            .filter(|bw| bw.is_finite())
    };
    Ok(DelaySpreadResult {
        mean_excess_delay_ns: clean_zero(min_delay + mean_shift),
        rms_delay_spread_ns,
        coherence_bw_50_hz: coherence_bw(5.0),
        coherence_bw_90_hz: coherence_bw(50.0),
    })
}
