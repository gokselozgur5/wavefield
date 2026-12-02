//! Coaxial transmission line impedance, velocity factor, delay, and TE11 cutoff solver.

use std::{error::Error, fmt};

/// Validation errors for coaxial transmission line calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoaxError {
    /// Inner conductor diameter in millimeters is non-finite or not strictly positive.
    InvalidInnerDiameter,
    /// Outer shield inner diameter in millimeters is non-finite or not greater than inner diameter.
    InvalidOuterDiameter,
    /// Relative dielectric permittivity is non-finite or strictly less than 1.0.
    InvalidDielectric,
}

impl fmt::Display for CoaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidInnerDiameter => "inner diameter must be finite and positive",
            Self::InvalidOuterDiameter => {
                "outer diameter must be finite and greater than inner diameter"
            }
            Self::InvalidDielectric => "dielectric permittivity must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for CoaxError {}
