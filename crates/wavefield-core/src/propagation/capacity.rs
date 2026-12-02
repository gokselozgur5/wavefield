//! Thermal noise floor, SNR, and Shannon-Hartley channel capacity solver.

use std::{error::Error, fmt};

/// Input parameters for thermal noise, SNR, and Shannon channel capacity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityInput {
    /// Channel bandwidth in Hertz (must be finite and positive).
    pub bandwidth_hz: f64,
    /// Received signal power in dBm (must be finite).
    pub rx_power_dbm: f64,
    /// Receiver noise figure in dB (must be finite and non-negative).
    pub noise_figure_db: f64,
    /// Physical system temperature in Kelvin (must be finite and positive).
    pub temp_k: f64,
}

/// Computed thermal noise, signal-to-noise ratio, and Shannon capacity metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityResult {
    /// Thermal noise floor in dBm (`10 * log10(k * T * B * 1000)`).
    pub thermal_noise_dbm: f64,
    /// Total noise floor in dBm (`thermal_noise_dbm + noise_figure_db`).
    pub total_noise_dbm: f64,
    /// Signal-to-noise ratio in dB (`rx_power_dbm - total_noise_dbm`).
    pub snr_db: f64,
    /// Linear signal-to-noise ratio (`10^(snr_db / 10)`).
    pub snr_linear: f64,
    /// Shannon-Hartley channel capacity in bits per second (`B * log2(1 + snr)`).
    pub capacity_bps: f64,
    /// Shannon-Hartley channel capacity in megabits per second (`capacity_bps / 1e6`).
    pub capacity_mbps: f64,
}

/// Validation errors for thermal noise and Shannon capacity calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityError {
    /// Channel bandwidth is not finite or not strictly positive.
    InvalidBandwidth,
    /// Physical temperature in Kelvin is not finite or not strictly positive.
    InvalidTemperature,
    /// Receiver noise figure in dB is negative or non-finite.
    InvalidNoiseFigure,
    /// Received signal power in dBm is non-finite.
    NonFiniteRxPower,
}

impl fmt::Display for CapacityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidBandwidth => "bandwidth must be finite and positive",
            Self::InvalidTemperature => "temperature must be finite and positive",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
            Self::NonFiniteRxPower => "received power must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for CapacityError {}

/// Boltzmann constant in Joules per Kelvin (2019 SI exact definition).
const BOLTZMANN_J_PER_K: f64 = 1.380_649e-23;

fn check_positive(v: f64, err: CapacityError) -> Result<(), CapacityError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

/// Compute thermal noise floor, total noise, SNR, and Shannon channel capacity.
pub fn channel_capacity(input: CapacityInput) -> Result<CapacityResult, CapacityError> {
    check_positive(input.bandwidth_hz, CapacityError::InvalidBandwidth)?;
    check_positive(input.temp_k, CapacityError::InvalidTemperature)?;
    if !input.noise_figure_db.is_finite() || input.noise_figure_db < 0.0 {
        return Err(CapacityError::InvalidNoiseFigure);
    }
    if !input.rx_power_dbm.is_finite() {
        return Err(CapacityError::NonFiniteRxPower);
    }

    let thermal_noise_dbm = 10.0
        * (BOLTZMANN_J_PER_K.log10() + input.temp_k.log10() + input.bandwidth_hz.log10() + 3.0);
    let total_noise_dbm = thermal_noise_dbm + input.noise_figure_db;
    let snr_db = input.rx_power_dbm - total_noise_dbm;
    let snr_linear = 10.0_f64.powf(snr_db / 10.0);
    let capacity_bps = input.bandwidth_hz * snr_linear.ln_1p() / std::f64::consts::LN_2;

    Ok(CapacityResult {
        thermal_noise_dbm,
        total_noise_dbm,
        snr_db,
        snr_linear,
        capacity_bps,
        capacity_mbps: capacity_bps / 1e6,
    })
}
