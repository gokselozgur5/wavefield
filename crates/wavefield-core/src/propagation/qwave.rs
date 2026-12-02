//! Quarter-wave impedance transformer design and VSWR<=1.5 fractional bandwidth solver.

use std::{error::Error, fmt};

/// Validation errors for quarter-wave impedance transformer calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QwaveError {
    /// Source impedance in Ohms is non-finite or not strictly positive.
    InvalidSourceImpedance,
    /// Load impedance in Ohms is non-finite or not strictly positive.
    InvalidLoadImpedance,
    /// Design center frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Relative dielectric permittivity is non-finite or strictly less than 1.0.
    InvalidDielectric,
}

impl fmt::Display for QwaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidSourceImpedance => "source impedance must be finite and positive",
            Self::InvalidLoadImpedance => "load impedance must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDielectric => "dielectric permittivity must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for QwaveError {}

/// Input parameters for quarter-wave impedance transformer design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QwaveInput {
    /// Source impedance in Ohms (must be finite and positive).
    pub z_source_ohm: f64,
    /// Load impedance in Ohms (must be finite and positive).
    pub z_load_ohm: f64,
    /// Center operating frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Relative dielectric permittivity (dimensionless, must be finite and >= 1.0).
    pub dielectric_er: f64,
}

/// Computed quarter-wave transformer impedance, physical length, and VSWR <= 1.5 bandwidth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QwaveResult {
    /// Required quarter-wave line impedance in Ohms (`sqrt(z_source_ohm * z_load_ohm)`).
    pub z_quarter_ohm: f64,
    /// Physical quarter-wavelength section length in millimeters.
    pub quarter_wavelength_mm: f64,
    /// Fractional bandwidth percentage for VSWR <= 1.5, or `0.0` when `z_source_ohm == z_load_ohm`.
    pub swr_1_5_bandwidth_pct: f64,
}

impl QwaveInput {
    /// Validate finite positive impedances and frequency, and finite `dielectric_er >= 1.0`.
    pub fn validate(self) -> Result<(), QwaveError> {
        if !self.z_source_ohm.is_finite() || self.z_source_ohm <= 0.0 {
            return Err(QwaveError::InvalidSourceImpedance);
        }
        if !self.z_load_ohm.is_finite() || self.z_load_ohm <= 0.0 {
            return Err(QwaveError::InvalidLoadImpedance);
        }
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(QwaveError::InvalidFrequency);
        }
        if !self.dielectric_er.is_finite() || self.dielectric_er < 1.0 {
            return Err(QwaveError::InvalidDielectric);
        }
        Ok(())
    }
}
