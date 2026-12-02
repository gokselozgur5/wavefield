//! Antenna polarization mismatch loss factor and dB attenuation solver.

use std::{error::Error, fmt};

/// Validation errors for antenna polarization mismatch loss calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarizationError {
    /// Polarization tilt angle in degrees is non-finite.
    NonFiniteTiltAngle,
}

impl fmt::Display for PolarizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteTiltAngle => "tilt angle must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for PolarizationError {}
