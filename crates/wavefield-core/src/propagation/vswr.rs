//! Transmission line VSWR, reflection coefficient, and mismatch loss solver.

use std::{error::Error, fmt};

/// Input parameters for VSWR impedance mismatch evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VswrInput {
    /// Voltage standing wave ratio (dimensionless, must be finite and >= 1.0).
    pub vswr: f64,
}

/// Computed reflection, power split, return loss, and mismatch loss metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VswrResult {
    /// Reflection coefficient magnitude `|Gamma|` (`(vswr - 1) / (vswr + 1)`).
    pub reflection_coeff: f64,
    /// Fraction of incident power reflected (`|Gamma|^2`).
    pub reflected_power_ratio: f64,
    /// Fraction of incident power transmitted (`1 - |Gamma|^2`).
    pub transmitted_power_ratio: f64,
    /// Return loss in dB (`-20 * log10(|Gamma|)`), or `None` for matched `vswr == 1.0`.
    pub return_loss_db: Option<f64>,
    /// Mismatch attenuation in dB (`-10 * log10(1 - |Gamma|^2)`).
    pub mismatch_loss_db: f64,
}

/// Validation errors for VSWR impedance mismatch calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VswrError {
    /// Voltage standing wave ratio is non-finite or strictly less than 1.0.
    InvalidVswr,
}

impl fmt::Display for VswrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidVswr => "vswr must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for VswrError {}

impl VswrInput {
    /// Validate finite `vswr >= 1.0`.
    pub fn validate(self) -> Result<(), VswrError> {
        if self.vswr.is_finite() && self.vswr >= 1.0 {
            Ok(())
        } else {
            Err(VswrError::InvalidVswr)
        }
    }
}

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute VSWR reflection coefficient, power ratios, return loss, and mismatch loss.
pub fn vswr_mismatch(input: VswrInput) -> Result<VswrResult, VswrError> {
    input.validate()?;
    let denom = input.vswr + 1.0;
    let reflection_coeff = (input.vswr - 1.0) / denom;
    let reflected_power_ratio = reflection_coeff * reflection_coeff;
    let transmitted_power_ratio = if reflection_coeff <= 0.5 {
        1.0 - reflected_power_ratio
    } else {
        (4.0 * (input.vswr / denom) / denom).clamp(0.0, 1.0)
    };
    let return_loss_db =
        (reflection_coeff > 0.0).then(|| clean_zero((-20.0 * reflection_coeff.log10()).max(0.0)));
    let mismatch_loss_db = clean_zero((-10.0 * transmitted_power_ratio.log10()).max(0.0));
    Ok(VswrResult {
        reflection_coeff,
        reflected_power_ratio,
        transmitted_power_ratio,
        return_loss_db,
        mismatch_loss_db,
    })
}
