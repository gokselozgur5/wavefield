//! PCB microstrip transmission line impedance, effective permittivity, velocity factor, and delay solver.

use std::{error::Error, fmt};

/// Validation errors for PCB microstrip transmission line calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicrostripError {
    /// Trace width in millimeters is non-finite or not strictly positive.
    InvalidWidth,
    /// Substrate height in millimeters is non-finite or not strictly positive.
    InvalidHeight,
    /// Relative dielectric permittivity is non-finite or strictly less than 1.0.
    InvalidDielectric,
}

impl fmt::Display for MicrostripError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidWidth => "trace width must be finite and positive",
            Self::InvalidHeight => "substrate height must be finite and positive",
            Self::InvalidDielectric => "dielectric permittivity must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for MicrostripError {}
