//! Dielectric interface Brewster polarization and critical TIR angle solver.

use std::{error::Error, fmt};

/// Validation errors for dielectric interface Brewster angle calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrewsterError {
    /// Incident medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr1,
    /// Transmitted medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr2,
}

impl fmt::Display for BrewsterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidEr1 => "er1 must be finite and >= 1.0",
            Self::InvalidEr2 => "er2 must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for BrewsterError {}

/// Input parameters for dielectric interface Brewster angle evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrewsterInput {
    /// Incident medium relative permittivity (dimensionless, must be finite and >= 1.0).
    pub er1: f64,
    /// Transmitted medium relative permittivity (dimensionless, must be finite and >= 1.0).
    pub er2: f64,
}

/// Computed Brewster polarization angle, refractive indices, and critical TIR angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrewsterResult {
    /// Brewster polarization angle in degrees (`atan(sqrt(er2 / er1)).to_degrees()`).
    pub brewster_deg: f64,
    /// Refractive index of the incident medium (`sqrt(er1)`).
    pub refractive_index_1: f64,
    /// Refractive index of the transmitted medium (`sqrt(er2)`).
    pub refractive_index_2: f64,
    /// Critical total-internal-reflection angle in degrees (`asin(sqrt(er2 / er1)).to_degrees()`) when `er1 > er2`, or `None` otherwise.
    pub critical_deg: Option<f64>,
}

impl BrewsterInput {
    /// Validate finite `er1 >= 1.0` and `er2 >= 1.0`.
    pub fn validate(self) -> Result<(), BrewsterError> {
        if !self.er1.is_finite() || self.er1 < 1.0 {
            return Err(BrewsterError::InvalidEr1);
        }
        if !self.er2.is_finite() || self.er2 < 1.0 {
            return Err(BrewsterError::InvalidEr2);
        }
        Ok(())
    }
}

/// Compute Brewster polarization angle, refractive indices, and critical TIR angle.
pub fn brewster_angle(input: BrewsterInput) -> Result<BrewsterResult, BrewsterError> {
    input.validate()?;
    let refractive_index_1 = input.er1.sqrt();
    let refractive_index_2 = input.er2.sqrt();
    let ratio = input.er2 / input.er1;
    let n_ratio = if ratio >= f64::MIN_POSITIVE {
        ratio.sqrt()
    } else {
        refractive_index_2 / refractive_index_1
    };
    let brewster_deg = n_ratio.atan().to_degrees();
    let critical_deg = (input.er1 > input.er2).then(|| n_ratio.min(1.0).asin().to_degrees());
    Ok(BrewsterResult {
        brewster_deg,
        refractive_index_1,
        refractive_index_2,
        critical_deg,
    })
}
