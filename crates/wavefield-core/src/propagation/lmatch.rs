//! Low-pass lumped-element L-section LC impedance matching network solver.

use std::{error::Error, fmt};

/// Validation errors for low-pass L-section matching network calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LMatchError {
    /// Source resistance in Ohms is non-finite or not strictly positive.
    InvalidSourceResistance,
    /// Load resistance in Ohms is non-finite or not strictly positive.
    InvalidLoadResistance,
    /// Design center frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
}

impl fmt::Display for LMatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidSourceResistance => "source resistance must be finite and positive",
            Self::InvalidLoadResistance => "load resistance must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for LMatchError {}
