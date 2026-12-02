//! ITU-R P.676 atmospheric oxygen and water-vapor attenuation solver.

use std::{error::Error, fmt};

/// Validation errors for atmospheric gas attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
    /// Water-vapor density is non-finite or negative.
    InvalidWaterVapor,
}

impl fmt::Display for GasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDistance => "distance must be finite and positive",
            Self::InvalidWaterVapor => "water vapor density must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for GasError {}
