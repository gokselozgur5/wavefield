//! Thermal noise floor and receiver effective noise power solver.

use std::{error::Error, fmt};

/// Input parameters for thermal noise floor and effective noise power calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseInput {
    /// Channel bandwidth in Hertz (must be finite and positive).
    pub bandwidth_hz: f64,
    /// Physical temperature in Kelvin (must be finite and positive).
    pub temp_k: f64,
    /// Receiver noise figure in dB (must be finite and non-negative).
    pub nf_db: f64,
}

/// Computed thermal noise power in Watts and dBm, and effective noise floor in dBm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseResult {
    /// Ideal thermal noise power in Watts (`K_B * temp_k * bandwidth_hz`).
    pub thermal_noise_watts: f64,
    /// Ideal thermal noise floor in dBm (`10 * log10(thermal_noise_watts) + 30.0`).
    pub thermal_noise_dbm: f64,
    /// Effective receiver noise floor in dBm (`thermal_noise_dbm + nf_db`).
    pub effective_noise_dbm: f64,
}

/// Validation errors for thermal noise floor calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseError {
    /// Channel bandwidth in Hertz is non-finite or not strictly positive.
    InvalidBandwidth,
    /// Physical temperature in Kelvin is non-finite or not strictly positive.
    InvalidTemperature,
    /// Receiver noise figure in dB is non-finite or negative.
    InvalidNoiseFigure,
}

impl fmt::Display for NoiseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidBandwidth => "bandwidth must be finite and positive",
            Self::InvalidTemperature => "temperature must be finite and positive",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for NoiseError {}

impl NoiseInput {
    /// Validate finite positive `bandwidth_hz` and `temp_k`, and finite non-negative `nf_db`.
    pub fn validate(self) -> Result<(), NoiseError> {
        if !self.bandwidth_hz.is_finite() || self.bandwidth_hz <= 0.0 {
            return Err(NoiseError::InvalidBandwidth);
        }
        if !self.temp_k.is_finite() || self.temp_k <= 0.0 {
            return Err(NoiseError::InvalidTemperature);
        }
        if !self.nf_db.is_finite() || self.nf_db < 0.0 {
            return Err(NoiseError::InvalidNoiseFigure);
        }
        Ok(())
    }
}

/// Boltzmann constant in Joules per Kelvin (2019 SI exact definition).
const K_B: f64 = 1.380_649e-23;

/// Compute thermal noise power in Watts and dBm, and effective noise floor in dBm.
pub fn thermal_noise(input: NoiseInput) -> Result<NoiseResult, NoiseError> {
    input.validate()?;
    let thermal_noise_watts = K_B * input.temp_k * input.bandwidth_hz;
    let thermal_noise_dbm = if thermal_noise_watts > 0.0 && thermal_noise_watts.is_finite() {
        10.0 * thermal_noise_watts.log10() + 30.0
    } else {
        10.0 * (K_B.log10() + input.temp_k.log10() + input.bandwidth_hz.log10() + 3.0)
    };
    let effective_noise_dbm = thermal_noise_dbm + input.nf_db;

    Ok(NoiseResult {
        thermal_noise_watts,
        thermal_noise_dbm,
        effective_noise_dbm,
    })
}
