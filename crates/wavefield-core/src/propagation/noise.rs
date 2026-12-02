//! Thermal noise floor and receiver effective noise power solver.

use std::{error::Error, fmt};

/// Validation errors for thermal noise floor calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseError {
    /// Channel bandwidth in Hertz is non-finite or not strictly positive.
    InvalidBandwidth,
    /// Physical temperature in Kelvin is non-finite or not strictly positive.
    InvalidTemperature,
    /// Receiver noise figure in dB is non-finite or negative.
    InvalidNoiseFigure,
}

impl fmt::Display for NoiseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidBandwidth => "bandwidth must be finite and positive",
            Self::InvalidTemperature => "temperature must be finite and positive",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for NoiseError {}
