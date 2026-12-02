//! Dielectric interface Snell refraction and Fresnel reflection coefficient solver.

use std::{error::Error, fmt};

/// Validation errors for dielectric interface Snell refraction calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnellError {
    /// Incident medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr1,
    /// Transmitted medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr2,
    /// Angle of incidence is non-finite or outside `[0.0, 90.0]` degrees.
    InvalidIncidentDeg,
}

impl fmt::Display for SnellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidEr1 => "er1 must be finite and >= 1.0",
            Self::InvalidEr2 => "er2 must be finite and >= 1.0",
            Self::InvalidIncidentDeg => "incident_deg must be finite and in [0.0, 90.0]",
        };
        f.write_str(msg)
    }
}

impl Error for SnellError {}

/// Input parameters for dielectric interface Snell refraction and Fresnel reflection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnellInput {
    /// Incident medium relative permittivity (dimensionless, must be finite and >= 1.0).
    pub er1: f64,
    /// Transmitted medium relative permittivity (dimensionless, must be finite and >= 1.0).
    pub er2: f64,
    /// Angle of incidence from the surface normal in degrees (finite, `[0.0, 90.0]`).
    pub incident_deg: f64,
}

/// Computed Snell transmission angle, TIR flag, and TE/TM reflection magnitudes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnellResult {
    /// Refracted transmission angle in degrees, or `None` under total internal reflection.
    pub transmitted_deg: Option<f64>,
    /// Whether total internal reflection occurs (`er1 > er2` beyond the critical angle).
    pub total_internal_reflection: bool,
    /// Magnitude of the TE (s-polarized) Fresnel reflection coefficient in `[0.0, 1.0]`.
    pub gamma_te_mag: f64,
    /// Magnitude of the TM (p-polarized) Fresnel reflection coefficient in `[0.0, 1.0]`.
    pub gamma_tm_mag: f64,
}

impl SnellInput {
    /// Validate finite `er1 >= 1.0`, finite `er2 >= 1.0`, and finite `0.0 <= incident_deg <= 90.0`.
    pub fn validate(self) -> Result<(), SnellError> {
        if !self.er1.is_finite() || self.er1 < 1.0 {
            return Err(SnellError::InvalidEr1);
        }
        if !self.er2.is_finite() || self.er2 < 1.0 {
            return Err(SnellError::InvalidEr2);
        }
        if !self.incident_deg.is_finite() || !(0.0..=90.0).contains(&self.incident_deg) {
            return Err(SnellError::InvalidIncidentDeg);
        }
        Ok(())
    }
}
