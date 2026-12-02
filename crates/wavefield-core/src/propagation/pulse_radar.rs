//! Pulsed radar timing, unambiguous range/Doppler, and average power solver.

use std::{error::Error, fmt};

/// Validation errors for pulsed radar timing and power calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseRadarError {
    /// Carrier frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Pulse repetition frequency in Hz is non-finite or not strictly positive.
    InvalidPrf,
    /// Pulse width in microseconds is non-finite or not strictly positive.
    InvalidPulseWidth,
    /// Peak transmit power in Watts is non-finite or not strictly positive.
    InvalidPeakPower,
    /// Duty cycle exceeds unity (`pulse_width_us * 1e-6 * prf_hz > 1.0`).
    DutyCycleExceedsUnity,
}

impl fmt::Display for PulseRadarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidPrf => "PRF must be finite and positive",
            Self::InvalidPulseWidth => "pulse width must be finite and positive",
            Self::InvalidPeakPower => "peak power must be finite and positive",
            Self::DutyCycleExceedsUnity => "duty cycle must not exceed 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for PulseRadarError {}
