//! ITU-R P.838-3 rain fade specific attenuation and total path loss solver.

use std::{error::Error, fmt};

/// Input parameters for ITU-R P.838-3 rain attenuation evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Point rainfall rate in mm/hr (must be finite and non-negative).
    pub rain_rate_mm_hr: f64,
    /// Effective rain path distance in km (must be finite and positive).
    pub dist_km: f64,
}

/// Computed ITU-R P.838-3 coefficients, specific attenuation, and total rain fade loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainResult {
    /// Horizontal-polarization frequency-dependent regression coefficient `k(f)`.
    pub k: f64,
    /// Horizontal-polarization frequency-dependent regression exponent `alpha(f)`.
    pub alpha: f64,
    /// Specific rain attenuation in dB/km (`k * R^alpha`).
    pub specific_attenuation_db_per_km: f64,
    /// Total path rain fade attenuation in dB (`specific_attenuation_db_per_km * dist_km`).
    pub total_loss_db: f64,
}

/// Validation errors for ITU-R P.838 rain attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RainError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Rainfall rate is non-finite or negative.
    InvalidRainRate,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
}

impl fmt::Display for RainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidRainRate => "rain rate must be finite and non-negative",
            Self::InvalidDistance => "distance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for RainError {}

fn check_positive(v: f64, err: RainError) -> Result<(), RainError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl RainInput {
    /// Validate finite positive `freq_ghz` and `dist_km`, and finite non-negative `rain_rate_mm_hr`.
    pub fn validate(self) -> Result<(), RainError> {
        check_positive(self.freq_ghz, RainError::InvalidFrequency)?;
        if !self.rain_rate_mm_hr.is_finite() || self.rain_rate_mm_hr < 0.0 {
            return Err(RainError::InvalidRainRate);
        }
        check_positive(self.dist_km, RainError::InvalidDistance)
    }
}

const KH_TERMS: [(f64, f64, f64); 4] = [
    (-5.33980, -0.10008, 1.13098),
    (-0.35351, 1.26970, 0.45400),
    (-0.23789, 0.86036, 0.15354),
    (-0.94158, 0.64552, 0.16817),
];
const AH_TERMS: [(f64, f64, f64); 5] = [
    (-0.14318, 1.82442, -0.55187),
    (0.29591, 0.77564, 0.19822),
    (0.32177, 0.63773, 0.13164),
    (-5.37610, -0.96230, 1.47828),
    (16.1721, -3.29980, 3.43990),
];

fn p838_series(lf: f64, terms: &[(f64, f64, f64)], slope: f64, intercept: f64) -> f64 {
    let base = slope * lf + intercept;
    terms.iter().fold(base, |acc, &(a, b, c)| {
        acc + a * (-((lf - b) / c).powi(2)).exp()
    })
}

fn rain_coefficients(freq_ghz: f64) -> (f64, f64) {
    let lf = freq_ghz.clamp(1.0, 1000.0).log10();
    let k_1g = 10.0_f64.powf(p838_series(lf, &KH_TERMS, -0.18961, 0.71147));
    let k = if freq_ghz < 1.0 {
        k_1g * freq_ghz * freq_ghz
    } else {
        k_1g
    };
    (k, p838_series(lf, &AH_TERMS, 0.67849, -1.95537))
}

/// Compute ITU-R P.838-3 specific rain attenuation and total path fade loss.
pub fn rain_attenuation(input: RainInput) -> Result<RainResult, RainError> {
    input.validate()?;
    let (k, alpha) = rain_coefficients(input.freq_ghz);
    let specific_attenuation_db_per_km = if input.rain_rate_mm_hr == 0.0 {
        0.0
    } else {
        k * input.rain_rate_mm_hr.powf(alpha)
    };
    let total_loss_db = specific_attenuation_db_per_km * input.dist_km;
    Ok(RainResult {
        k,
        alpha,
        specific_attenuation_db_per_km,
        total_loss_db,
    })
}
