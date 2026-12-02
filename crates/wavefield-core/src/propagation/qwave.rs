//! Quarter-wave impedance transformer design and VSWR<=1.5 fractional bandwidth solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, f64::consts::PI, fmt};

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

/// Compute quarter-wave transformer impedance, physical length, and VSWR <= 1.5 bandwidth.
pub fn quarter_wave_match(input: QwaveInput) -> Result<QwaveResult, QwaveError> {
    input.validate()?;
    let prod = input.z_source_ohm * input.z_load_ohm;
    let z_quarter_ohm = if prod.is_finite() && prod > 0.0 {
        prod.sqrt()
    } else {
        input.z_source_ohm.sqrt() * input.z_load_ohm.sqrt()
    };
    let sqrt_er = input.dielectric_er.sqrt();
    let denom = 4.0 * input.freq_ghz * 1.0e9 * sqrt_er;
    let quarter_wavelength_mm = if denom.is_finite() {
        (SPEED_OF_LIGHT / denom) * 1000.0
    } else {
        ((SPEED_OF_LIGHT / 4.0e6) / input.freq_ghz) / sqrt_er
    };
    let diff = (input.z_source_ohm - input.z_load_ohm).abs();
    let swr_1_5_bandwidth_pct = if diff == 0.0 {
        0.0
    } else {
        let gamma_m: f64 = 0.2;
        let gamma_factor = gamma_m / (1.0 - gamma_m * gamma_m).sqrt();
        let arg = (gamma_factor * 2.0 * (z_quarter_ohm / diff)).min(1.0);
        let frac = if arg <= 0.75 {
            (4.0 / PI) * arg.asin()
        } else {
            2.0 - (4.0 / PI) * arg.acos()
        };
        frac * 100.0
    };
    Ok(QwaveResult {
        z_quarter_ohm,
        quarter_wavelength_mm,
        swr_1_5_bandwidth_pct,
    })
}
