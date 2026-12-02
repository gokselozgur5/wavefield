//! Receiver G/T figure-of-merit and noise temperature solver.

use std::{error::Error, fmt};

/// Validation errors for receiver G/T figure-of-merit calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GOverTError {
    /// Receive antenna gain in dBi is non-finite.
    NonFiniteGain,
    /// Receiver noise figure in dB is non-finite or negative.
    InvalidNoiseFigure,
    /// Antenna noise temperature in Kelvin is non-finite or not strictly positive.
    InvalidAntennaTemp,
}

impl fmt::Display for GOverTError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteGain => "antenna gain must be finite",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
            Self::InvalidAntennaTemp => "antenna temperature must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for GOverTError {}

/// Input parameters for receiver G/T figure-of-merit calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GOverTInput {
    /// Receive antenna isotropic gain in dBi (must be finite).
    pub gain_dbi: f64,
    /// Receiver noise figure in dB (must be finite and non-negative).
    pub nf_db: f64,
    /// Antenna noise temperature in Kelvin (must be finite and positive).
    pub antenna_temp_k: f64,
}

/// Computed receiver noise temperature, system noise temperature, and G/T figure of merit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GOverTResult {
    /// Receiver noise temperature in Kelvin (`290.0 * (10^(nf_db / 10.0) - 1.0)`).
    pub receiver_temp_k: f64,
    /// Total system noise temperature in Kelvin (`antenna_temp_k + receiver_temp_k`).
    pub system_temp_k: f64,
    /// Receiver figure of merit G/T in dB/K (`gain_dbi - 10.0 * log10(system_temp_k)`).
    pub g_over_t_db_per_k: f64,
}

impl GOverTInput {
    /// Validate finite `gain_dbi`, finite non-negative `nf_db`, and finite positive `antenna_temp_k`.
    pub fn validate(self) -> Result<(), GOverTError> {
        if !self.gain_dbi.is_finite() {
            return Err(GOverTError::NonFiniteGain);
        }
        if !self.nf_db.is_finite() || self.nf_db < 0.0 {
            return Err(GOverTError::InvalidNoiseFigure);
        }
        if !self.antenna_temp_k.is_finite() || self.antenna_temp_k <= 0.0 {
            return Err(GOverTError::InvalidAntennaTemp);
        }
        Ok(())
    }
}

const REF_TEMP_K: f64 = 290.0;

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

fn system_temp_db_k(ant_k: f64, nf_db: f64, rx_k: f64, sum_k: f64) -> f64 {
    if sum_k.is_finite() {
        10.0 * sum_k.log10()
    } else if rx_k.is_finite() {
        10.0 * (std::f64::consts::LOG10_2 + (0.5 * ant_k + 0.5 * rx_k).log10())
    } else {
        let a = 10.0 * ant_k.log10();
        let b = 10.0 * REF_TEMP_K.log10() + nf_db;
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        let corr = ((lo - hi) * (std::f64::consts::LN_10 / 10.0)).exp().ln_1p();
        hi + 10.0 * corr / std::f64::consts::LN_10
    }
}

/// Compute receiver noise temperature, system noise temperature, and G/T figure of merit.
pub fn g_over_t(input: GOverTInput) -> Result<GOverTResult, GOverTError> {
    input.validate()?;
    let excess = if input.nf_db < 1.0 {
        (input.nf_db * (std::f64::consts::LN_10 / 10.0)).exp_m1()
    } else {
        10.0_f64.powf(input.nf_db / 10.0) - 1.0
    };
    let receiver_temp_k = clean_zero(REF_TEMP_K * excess);
    let system_temp_k = input.antenna_temp_k + receiver_temp_k;
    let sys_db_k = system_temp_db_k(
        input.antenna_temp_k,
        input.nf_db,
        receiver_temp_k,
        system_temp_k,
    );
    let g_over_t_db_per_k = clean_zero(input.gain_dbi - sys_db_k);

    Ok(GOverTResult {
        receiver_temp_k,
        system_temp_k,
        g_over_t_db_per_k,
    })
}
