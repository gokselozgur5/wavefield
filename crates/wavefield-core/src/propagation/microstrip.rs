//! PCB microstrip transmission line impedance, effective permittivity, velocity factor, and delay solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, f64::consts::PI, fmt};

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

/// Compute PCB microstrip effective permittivity, impedance, velocity factor, and delay.
pub fn microstrip_line(input: MicrostripInput) -> Result<MicrostripResult, MicrostripError> {
    input.validate()?;
    let u = input.width_mm / input.height_mm;
    let inv_sqrt_shape = 1.0 / (1.0 + 12.0 / u).sqrt();
    let shape_factor = if u <= 1.0 {
        inv_sqrt_shape + 0.04 * (1.0 - u).powi(2)
    } else {
        inv_sqrt_shape
    };
    let effective_permittivity =
        (0.5 * input.dielectric_er + 0.5) + (0.5 * input.dielectric_er - 0.5) * shape_factor;
    let sqrt_eff = effective_permittivity.sqrt();
    let impedance_ohm = if u <= 1.0 {
        let arg = 8.0 / u + 0.25 * u;
        let ln_term = if arg.is_finite() {
            arg.ln()
        } else {
            8.0_f64.ln() + input.height_mm.ln() - input.width_mm.ln()
        };
        (60.0 / sqrt_eff) * ln_term
    } else {
        let denom = u + 1.393 + 0.667 * (u + 1.444).ln();
        ((120.0 * PI) / sqrt_eff) / denom
    };
    let velocity_factor = 1.0 / sqrt_eff;
    let delay_ns_per_m = 1.0e9 / (SPEED_OF_LIGHT * velocity_factor);
    Ok(MicrostripResult {
        effective_permittivity,
        impedance_ohm,
        velocity_factor,
        delay_ns_per_m,
    })
}
