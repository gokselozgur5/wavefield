//! Receiver G/T figure-of-merit and noise temperature solver.

use std::{error::Error, fmt};

/// Validation errors for receiver G/T figure-of-merit calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GOverTError {
    /// Receive antenna gain in dBi is non-finite.
    NonFiniteGain,
    /// Receiver noise figure in dB is non-finite or negative.
    InvalidNoiseFigure,
    /// Antenna noise temperature in Kelvin is non-finite or not strictly positive.
    InvalidAntennaTemp,
}

impl fmt::Display for GOverTError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteGain => "antenna gain must be finite",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
            Self::InvalidAntennaTemp => "antenna temperature must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for GOverTError {}
