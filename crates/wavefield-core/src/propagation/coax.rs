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

/// Input parameters for coaxial transmission line evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoaxInput {
    /// Inner conductor diameter in millimeters (must be finite and positive).
    pub inner_mm: f64,
    /// Outer shield inner diameter in millimeters (must be finite and > `inner_mm`).
    pub outer_mm: f64,
    /// Relative dielectric permittivity (dimensionless, must be finite and >= 1.0).
    pub dielectric_er: f64,
}

/// Computed coaxial impedance, velocity factor, propagation delay, and TE11 cutoff.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoaxResult {
    /// Characteristic impedance in Ohms (`(59.9584916 / sqrt(er)) * ln(outer_mm / inner_mm)`).
    pub impedance_ohm: f64,
    /// Velocity factor relative to vacuum speed of light (`1 / sqrt(er)`).
    pub velocity_factor: f64,
    /// Propagation delay in nanoseconds per meter (`1e9 / (c * velocity_factor)`).
    pub delay_ns_per_m: f64,
    /// Higher-order TE11 mode cutoff frequency in GHz.
    pub te11_cutoff_ghz: f64,
}

impl CoaxInput {
    /// Validate finite positive `inner_mm`, finite `outer_mm > inner_mm`, and finite `dielectric_er >= 1.0`.
    pub fn validate(self) -> Result<(), CoaxError> {
        if !self.inner_mm.is_finite() || self.inner_mm <= 0.0 {
            return Err(CoaxError::InvalidInnerDiameter);
        }
        if !self.outer_mm.is_finite() || self.outer_mm <= self.inner_mm {
            return Err(CoaxError::InvalidOuterDiameter);
        }
        if !self.dielectric_er.is_finite() || self.dielectric_er < 1.0 {
            return Err(CoaxError::InvalidDielectric);
        }
        Ok(())
    }
}
