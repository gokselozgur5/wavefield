//! Antenna effective aperture and equivalent dish diameter solver.

use std::{error::Error, fmt};

/// Validation errors for antenna effective aperture calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApertureError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Antenna gain in dBi is non-finite.
    NonFiniteGain,
}

impl fmt::Display for ApertureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::NonFiniteGain => "antenna gain must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for ApertureError {}
