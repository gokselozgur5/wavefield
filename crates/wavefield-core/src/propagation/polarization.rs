//! Antenna polarization mismatch loss factor and dB attenuation solver.

use std::{error::Error, fmt};

/// Input parameters for antenna polarization mismatch loss evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarizationInput {
    /// Polarization tilt mismatch angle between antennas in degrees (must be finite).
    pub tilt_deg: f64,
}

/// Computed polarization loss factor and mismatch attenuation in decibels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarizationResult {
    /// Polarization loss factor (`cos^2(tilt_rad)`, in `0.0..=1.0`).
    pub plf: f64,
    /// Polarization mismatch loss in dB (`-10.0 * log10(plf)`), or `None` when orthogonal.
    pub loss_db: Option<f64>,
}

/// Validation errors for antenna polarization mismatch loss calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarizationError {
    /// Polarization tilt angle in degrees is non-finite.
    NonFiniteTiltAngle,
}

impl fmt::Display for PolarizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteTiltAngle => "tilt angle must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for PolarizationError {}

impl PolarizationInput {
    /// Validate finite `tilt_deg`.
    pub fn validate(self) -> Result<(), PolarizationError> {
        if !self.tilt_deg.is_finite() {
            return Err(PolarizationError::NonFiniteTiltAngle);
        }
        Ok(())
    }
}

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute polarization loss factor (`cos^2(tilt_rad)`) and mismatch loss in dB.
pub fn polarization_loss(
    input: PolarizationInput,
) -> Result<PolarizationResult, PolarizationError> {
    input.validate()?;
    let tilt_rad = input.tilt_deg.rem_euclid(180.0).to_radians();
    let cos_tilt = tilt_rad.cos();
    let plf = if cos_tilt.abs() < 1e-12 {
        0.0
    } else {
        (cos_tilt * cos_tilt).clamp(0.0, 1.0)
    };
    let loss_db = (plf > 0.0).then(|| clean_zero((-10.0 * plf.log10()).max(0.0)));
    Ok(PolarizationResult { plf, loss_db })
}
