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

/// Input parameters for single shunt open-stub transmission line matching.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StubInput {
    /// Load resistance in Ohms (must be finite and positive).
    pub r_load_ohm: f64,
    /// Load reactance in Ohms (must be finite).
    pub x_load_ohm: f64,
    /// Transmission line characteristic impedance in Ohms (must be finite and positive).
    pub z0_ohm: f64,
}

/// Computed electrical distance from load and open-stub length in wavelengths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StubResult {
    /// Shortest electrical distance from load to stub in wavelengths (`[0, 0.5)`).
    pub d_lambda: f64,
    /// Open-circuited shunt stub electrical length in wavelengths (`[0, 0.5)`).
    pub open_stub_lambda: f64,
}

impl StubInput {
    /// Validate finite positive `r_load_ohm` and `z0_ohm`, and finite `x_load_ohm`.
    pub fn validate(self) -> Result<(), StubError> {
        if !self.r_load_ohm.is_finite() || self.r_load_ohm <= 0.0 {
            return Err(StubError::InvalidLoadResistance);
        }
        if !self.x_load_ohm.is_finite() {
            return Err(StubError::NonFiniteLoadReactance);
        }
        if !self.z0_ohm.is_finite() || self.z0_ohm <= 0.0 {
            return Err(StubError::InvalidCharacteristicImpedance);
        }
        Ok(())
    }
}
