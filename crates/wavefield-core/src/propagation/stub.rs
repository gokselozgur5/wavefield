//! Single shunt open-stub transmission line impedance matching solver.

use std::{error::Error, fmt};

/// Validation errors for single shunt open-stub impedance matching calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StubError {
    /// Load resistance in Ohms is non-finite or not strictly positive.
    InvalidLoadResistance,
    /// Load reactance in Ohms is non-finite.
    NonFiniteLoadReactance,
    /// Characteristic line impedance in Ohms is non-finite or not strictly positive.
    InvalidCharacteristicImpedance,
}

impl fmt::Display for StubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidLoadResistance => "load resistance must be finite and positive",
            Self::NonFiniteLoadReactance => "load reactance must be finite",
            Self::InvalidCharacteristicImpedance => {
                "characteristic impedance must be finite and positive"
            }
        };
        f.write_str(msg)
    }
}

impl Error for StubError {}
