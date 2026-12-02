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


