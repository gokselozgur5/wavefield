//! Uniform linear phased-array beamforming gain and beamwidth solver.

use std::{error::Error, fmt};

/// Input parameters for uniform linear array beamforming evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamInput {
    /// Number of array elements (must be >= 1).
    pub elements: usize,
    /// Inter-element spacing in wavelengths (must be finite and positive).
    pub spacing_lambda: f64,
    /// Beam steering angle from broadside in degrees (`-90.0..=90.0`).
    pub steer_deg: f64,
    /// Evaluation angle from broadside in degrees (`-90.0..=90.0`).
    pub eval_deg: f64,
}

/// Computed ULA array factor, directional gain, and beamwidth metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamResult {
    /// Progressive inter-element phase shift in radians.
    pub phase_shift_rad: f64,
    /// Normalized ULA array factor magnitude (`0.0..=1.0`).
    pub array_factor: f64,
    /// Normalized array factor power in decibels (`20 * log10(|AF|)`).
    pub array_factor_db: f64,
    /// Peak isotropic-element array directivity in dBi (`10 * log10(elements)`).
    pub directivity_dbi: f64,
    /// Directional array gain at `eval_deg` in dBi (`10 * log10(elements * |AF|^2)`).
    pub gain_dbi: f64,
    /// Approximate half-power beamwidth (HPBW) in degrees.
    pub hpbw_deg: f64,
}

/// Validation errors for uniform linear array beamforming calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeamError {
    /// Element count is zero.
    InvalidElements,
    /// Inter-element spacing in wavelengths is not finite or not strictly positive.
    InvalidSpacing,
    /// Steering angle is non-finite or outside `-90.0..=90.0` degrees.
    InvalidSteerAngle,
    /// Evaluation angle is non-finite or outside `-90.0..=90.0` degrees.
    InvalidEvalAngle,
}

impl fmt::Display for BeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidElements => "elements must be at least 1",
            Self::InvalidSpacing => "element spacing must be finite and positive",
            Self::InvalidSteerAngle => "steering angle must be finite within -90..=90 degrees",
            Self::InvalidEvalAngle => "evaluation angle must be finite within -90..=90 degrees",
        };
        f.write_str(msg)
    }
}

impl Error for BeamError {}

fn check_angle(angle_deg: f64, err: BeamError) -> Result<(), BeamError> {
    if angle_deg.is_finite() && (-90.0..=90.0).contains(&angle_deg) {
        Ok(())
    } else {
        Err(err)
    }
}

impl BeamInput {
    /// Validate element count, positive spacing, and finite `-90..=90` angles.
    pub fn validate(self) -> Result<(), BeamError> {
        if self.elements == 0 {
            return Err(BeamError::InvalidElements);
        }
        if !self.spacing_lambda.is_finite() || self.spacing_lambda <= 0.0 {
            return Err(BeamError::InvalidSpacing);
        }
        check_angle(self.steer_deg, BeamError::InvalidSteerAngle)?;
        check_angle(self.eval_deg, BeamError::InvalidEvalAngle)
    }
}
