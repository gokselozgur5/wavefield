//! Electromagnetic skin depth and conductor surface resistance solver.

use crate::materials::MU_0;
use std::{error::Error, f64::consts::PI, fmt};

/// Input parameters for electromagnetic skin depth evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinDepthInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Electrical conductivity in Siemens per meter (must be finite and positive).
    pub conductivity_s_m: f64,
    /// Relative magnetic permeability (dimensionless, must be finite and positive).
    pub rel_permeability: f64,
}

/// Computed electromagnetic skin depth and conductor surface resistance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinDepthResult {
    /// Electromagnetic skin depth in meters (`1 / sqrt(pi * f_hz * mu_0 * mu_r * sigma)`).
    pub skin_depth_m: f64,
    /// Electromagnetic skin depth in micrometers (`skin_depth_m * 1e6`).
    pub skin_depth_um: f64,
    /// Conductor surface resistance in Ohms per square (`1 / (sigma * skin_depth_m)`).
    pub surface_resistance_ohm: f64,
}

/// Validation errors for electromagnetic skin depth calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinDepthError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Electrical conductivity is non-finite or not strictly positive.
    InvalidConductivity,
    /// Relative magnetic permeability is non-finite or not strictly positive.
    InvalidPermeability,
}

impl fmt::Display for SkinDepthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidConductivity => "conductivity must be finite and positive",
            Self::InvalidPermeability => "relative permeability must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for SkinDepthError {}

fn check_positive(v: f64, err: SkinDepthError) -> Result<(), SkinDepthError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl SkinDepthInput {
    /// Validate finite positive `freq_ghz`, `conductivity_s_m`, and `rel_permeability`.
    pub fn validate(self) -> Result<(), SkinDepthError> {
        check_positive(self.freq_ghz, SkinDepthError::InvalidFrequency)?;
        check_positive(self.conductivity_s_m, SkinDepthError::InvalidConductivity)?;
        check_positive(self.rel_permeability, SkinDepthError::InvalidPermeability)
    }
}

/// Compute electromagnetic skin depth and conductor surface resistance.
pub fn skin_depth(input: SkinDepthInput) -> Result<SkinDepthResult, SkinDepthError> {
    input.validate()?;
    let freq_hz = input.freq_ghz * 1.0e9;
    let skin_depth_m =
        1.0 / (PI * freq_hz * MU_0 * input.rel_permeability * input.conductivity_s_m).sqrt();
    let skin_depth_um = skin_depth_m * 1.0e6;
    let surface_resistance_ohm = 1.0 / (input.conductivity_s_m * skin_depth_m);
    Ok(SkinDepthResult {
        skin_depth_m,
        skin_depth_um,
        surface_resistance_ohm,
    })
}
