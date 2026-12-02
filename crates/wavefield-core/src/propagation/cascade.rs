//! Friis cascaded RF stage gain, noise figure, and noise temperature solver.

use std::{error::Error, fmt};

/// Single RF stage parameters for Friis cascaded noise figure analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CascadeStage {
    /// Stage power gain in dB (must be finite; negative values represent loss).
    pub gain_db: f64,
    /// Stage noise figure in dB (must be finite and non-negative).
    pub nf_db: f64,
}

/// Computed Friis cascade gain, linear noise factor, noise figure, and noise temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CascadeResult {
    /// Cumulative cascade power gain in dB (sum of stage gains).
    pub total_gain_db: f64,
    /// Total linear noise factor `F_total` (`>= 1.0`).
    pub total_noise_factor: f64,
    /// Total cascade noise figure in dB (`10 * log10(F_total)`).
    pub total_nf_db: f64,
    /// Equivalent input noise temperature in Kelvin (`290.0 * (F_total - 1.0)`).
    pub equivalent_temp_k: f64,
}

/// Validation errors for Friis cascaded RF chain calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeError {
    /// No RF stages were provided.
    EmptyStages,
    /// A stage power gain in dB is non-finite.
    NonFiniteGain,
    /// A stage noise figure in dB is negative or non-finite.
    InvalidNoiseFigure,
}

impl fmt::Display for CascadeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::EmptyStages => "stages must not be empty",
            Self::NonFiniteGain => "stage gain must be finite",
            Self::InvalidNoiseFigure => "stage noise figure must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for CascadeError {}

impl CascadeStage {
    /// Validate finite `gain_db` and finite non-negative `nf_db`.
    pub fn validate(self) -> Result<(), CascadeError> {
        if !self.gain_db.is_finite() {
            return Err(CascadeError::NonFiniteGain);
        }
        if !self.nf_db.is_finite() || self.nf_db < 0.0 {
            return Err(CascadeError::InvalidNoiseFigure);
        }
        Ok(())
    }
}

/// IEEE standard reference physical temperature in Kelvin.
const REF_TEMP_K: f64 = 290.0;

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute cascaded gain, linear noise factor, noise figure, and equivalent noise temperature.
pub fn friis_cascade(stages: &[CascadeStage]) -> Result<CascadeResult, CascadeError> {
    if stages.is_empty() {
        return Err(CascadeError::EmptyStages);
    }
    for &stage in stages {
        stage.validate()?;
    }

    let mut total_gain_db = 0.0;
    let mut excess_noise_factor = 0.0;
    for &stage in stages {
        if stage.nf_db > 0.0 {
            let stage_excess = (stage.nf_db * std::f64::consts::LN_10 / 10.0).exp_m1();
            excess_noise_factor += stage_excess * 10.0_f64.powf(-total_gain_db / 10.0);
        }
        total_gain_db += stage.gain_db;
    }

    let total_noise_factor = 1.0 + excess_noise_factor;
    let total_nf_db = clean_zero(10.0 * excess_noise_factor.ln_1p() / std::f64::consts::LN_10);
    let equivalent_temp_k = clean_zero(REF_TEMP_K * excess_noise_factor);

    Ok(CascadeResult {
        total_gain_db: clean_zero(total_gain_db),
        total_noise_factor,
        total_nf_db,
        equivalent_temp_k,
    })
}
