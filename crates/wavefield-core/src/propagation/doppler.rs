//! RF Doppler frequency shift and channel coherence time solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, fmt};

/// Input parameters for RF Doppler frequency shift evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DopplerInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Relative radial platform speed in m/s (`|v| < c`; positive when closing).
    pub velocity_mps: f64,
    /// Angle between velocity vector and line-of-sight in degrees (must be finite).
    pub angle_deg: f64,
}

/// Computed wavelength, Doppler shift, observed frequency, and coherence time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DopplerResult {
    /// Free-space carrier wavelength in meters (`c / f_c`).
    pub wavelength_m: f64,
    /// Signed Doppler frequency shift in Hertz (`(v * f_c / c) * cos(angle)`).
    pub doppler_shift_hz: f64,
    /// Observed carrier frequency in GHz (`freq_ghz + doppler_shift_hz / 1e9`).
    pub observed_freq_ghz: f64,
    /// Approximate channel coherence time in seconds (`0.423 / |f_d|`), or `None` when `f_d == 0`.
    pub coherence_time_s: Option<f64>,
}

/// Validation errors for RF Doppler shift calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DopplerError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Relative velocity is non-finite or not strictly below the speed of light.
    InvalidVelocity,
    /// Angle between velocity vector and line-of-sight is non-finite.
    NonFiniteAngle,
}

impl fmt::Display for DopplerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidVelocity => "velocity must be finite and strictly below speed of light",
            Self::NonFiniteAngle => "angle must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for DopplerError {}

impl DopplerInput {
    /// Validate positive frequency, subluminal velocity (`|v| < c`), and finite angle.
    pub fn validate(self) -> Result<(), DopplerError> {
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(DopplerError::InvalidFrequency);
        }
        if !self.velocity_mps.is_finite() || self.velocity_mps.abs() >= SPEED_OF_LIGHT {
            return Err(DopplerError::InvalidVelocity);
        }
        if !self.angle_deg.is_finite() {
            return Err(DopplerError::NonFiniteAngle);
        }
        Ok(())
    }
}

/// Clarke/Jakes 50% time-correlation coherence time constant (`9 / (16 * pi) ~ 0.179`,
/// or `sqrt(9 / (16 * pi)) = 0.423` geometric-mean rule of thumb).
const COHERENCE_TIME_CONST: f64 = 0.423;

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

fn cos_projection(angle_deg: f64) -> f64 {
    let cos_theta = angle_deg.to_radians().cos();
    if cos_theta.abs() < 1e-12 {
        0.0
    } else {
        cos_theta
    }
}

/// Compute RF Doppler shift, observed frequency, and approximate channel coherence time.
pub fn doppler_shift(input: DopplerInput) -> Result<DopplerResult, DopplerError> {
    input.validate()?;
    let freq_hz = input.freq_ghz * 1e9;
    let wavelength_m = SPEED_OF_LIGHT / freq_hz;
    let doppler_shift_hz = clean_zero(
        (input.velocity_mps * freq_hz / SPEED_OF_LIGHT) * cos_projection(input.angle_deg),
    );
    let observed_freq_ghz = input.freq_ghz + doppler_shift_hz / 1e9;
    let coherence_time_s = (doppler_shift_hz != 0.0)
        .then(|| COHERENCE_TIME_CONST / doppler_shift_hz.abs())
        .filter(|t| t.is_finite());

    Ok(DopplerResult {
        wavelength_m,
        doppler_shift_hz,
        observed_freq_ghz,
        coherence_time_s,
    })
}
