//! RF power and RMS voltage unit converter across dBm, Watts, dBW, and dBV.

use std::{error::Error, fmt};

/// Validation errors for RF power and voltage unit conversion calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerError {
    /// Power level in dBm is non-finite.
    NonFiniteDbm,
    /// Characteristic system impedance in Ohms is non-finite or not strictly positive.
    InvalidImpedance,
}

impl fmt::Display for PowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteDbm => "power in dBm must be finite",
            Self::InvalidImpedance => "characteristic impedance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for PowerError {}
