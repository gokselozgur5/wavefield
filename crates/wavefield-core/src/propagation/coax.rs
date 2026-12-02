//! Coaxial transmission line impedance, velocity factor, delay, and TE11 cutoff solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, f64::consts::PI, fmt};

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

/// Free-space impedance divided by `2 * pi` (`ETA_0 / (2 * pi)` in Ohms).
const COAX_ETA_FACTOR: f64 = 59.958_491_6;

/// Compute coaxial characteristic impedance, velocity factor, delay, and TE11 cutoff frequency.
pub fn coax_line(input: CoaxInput) -> Result<CoaxResult, CoaxError> {
    input.validate()?;
    let sqrt_er = input.dielectric_er.sqrt();
    let velocity_factor = 1.0 / sqrt_er;
    let delay_ns_per_m = 1.0e9 / (SPEED_OF_LIGHT * velocity_factor);
    let ratio = input.outer_mm / input.inner_mm;
    let ln_ratio = if ratio.is_finite() {
        ratio.ln()
    } else {
        input.outer_mm.ln() - input.inner_mm.ln()
    };
    let impedance_ohm = (COAX_ETA_FACTOR / sqrt_er) * ln_ratio;
    let inner_m = input.inner_mm / 1000.0;
    let outer_m = input.outer_mm / 1000.0;
    let mean_d_m = (inner_m + outer_m) / 2.0;
    let raw_cutoff = (SPEED_OF_LIGHT / (PI * mean_d_m * sqrt_er)) / 1.0e9;
    let te11_cutoff_ghz = if raw_cutoff.is_finite() {
        raw_cutoff
    } else {
        let mean_mm = input.inner_mm + 0.5 * (input.outer_mm - input.inner_mm);
        ((SPEED_OF_LIGHT / 1.0e6) / (PI * mean_mm)) / sqrt_er
    };
    Ok(CoaxResult {
        impedance_ohm,
        velocity_factor,
        delay_ns_per_m,
        te11_cutoff_ghz,
    })
}
