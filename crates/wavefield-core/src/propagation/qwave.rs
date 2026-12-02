//! Quarter-wave impedance transformer design and VSWR<=1.5 fractional bandwidth solver.

use std::{error::Error, fmt};

/// Validation errors for quarter-wave impedance transformer calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QwaveError {
    /// Source impedance in Ohms is non-finite or not strictly positive.
    InvalidSourceImpedance,
    /// Load impedance in Ohms is non-finite or not strictly positive.
    InvalidLoadImpedance,
    /// Design center frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Relative dielectric permittivity is non-finite or strictly less than 1.0.
    InvalidDielectric,
}

impl fmt::Display for QwaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidSourceImpedance => "source impedance must be finite and positive",
            Self::InvalidLoadImpedance => "load impedance must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDielectric => "dielectric permittivity must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for QwaveError {}
