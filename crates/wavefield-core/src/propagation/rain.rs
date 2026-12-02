//! ITU-R P.838-3 rain fade specific attenuation and total path loss solver.

use std::{error::Error, fmt};

/// Validation errors for ITU-R P.838 rain attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RainError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Rainfall rate is non-finite or negative.
    InvalidRainRate,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
}

impl fmt::Display for RainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidRainRate => "rain rate must be finite and non-negative",
            Self::InvalidDistance => "distance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for RainError {}
