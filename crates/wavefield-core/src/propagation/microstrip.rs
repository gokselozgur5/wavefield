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

/// Input parameters for PCB microstrip transmission line evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicrostripInput {
    /// Trace width in millimeters (must be finite and positive).
    pub width_mm: f64,
    /// Dielectric substrate height in millimeters (must be finite and positive).
    pub height_mm: f64,
    /// Relative dielectric permittivity (dimensionless, must be finite and >= 1.0).
    pub dielectric_er: f64,
}

/// Computed microstrip effective permittivity, impedance, velocity factor, and propagation delay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicrostripResult {
    /// Effective relative dielectric permittivity (`e_eff`).
    pub effective_permittivity: f64,
    /// Characteristic impedance in Ohms (`Z0`).
    pub impedance_ohm: f64,
    /// Velocity factor relative to vacuum speed of light (`1 / sqrt(e_eff)`).
    pub velocity_factor: f64,
    /// Propagation delay in nanoseconds per meter (`1e9 / (c * velocity_factor)`).
    pub delay_ns_per_m: f64,
}

impl MicrostripInput {
    /// Validate finite positive `width_mm`, finite positive `height_mm`, and finite `dielectric_er >= 1.0`.
    pub fn validate(self) -> Result<(), MicrostripError> {
        if !self.width_mm.is_finite() || self.width_mm <= 0.0 {
            return Err(MicrostripError::InvalidWidth);
        }
        if !self.height_mm.is_finite() || self.height_mm <= 0.0 {
            return Err(MicrostripError::InvalidHeight);
        }
        if !self.dielectric_er.is_finite() || self.dielectric_er < 1.0 {
            return Err(MicrostripError::InvalidDielectric);
        }
        Ok(())
    }
}
