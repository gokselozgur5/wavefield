//! Passive S11 return-loss, reflection coefficient, VSWR, and power-transfer solver.

use std::{error::Error, fmt};

/// Validation errors for S11 return-loss and power-transfer calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S11Error {
    /// S11 magnitude in dB is non-finite or strictly greater than 0.0.
    InvalidS11Db,
}

impl fmt::Display for S11Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidS11Db => "s11_db must be finite and <= 0.0",
        };
        f.write_str(msg)
    }
}

impl Error for S11Error {}

/// Input parameters for passive S11 reflection and power-transfer evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct S11Input {
    /// Passive S11 reflection magnitude in dB (must be finite and `<= 0.0`).
    pub s11_db: f64,
}

/// Computed reflection coefficient, VSWR, power transfer percentages, and return loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct S11Result {
    /// Reflection coefficient magnitude `|Gamma|` (`10^(s11_db / 20)`).
    pub reflection_coeff: f64,
    /// Voltage standing wave ratio `(1 + |Gamma|) / (1 - |Gamma|)`, or `None` when `|Gamma| == 1.0`.
    pub vswr: Option<f64>,
    /// Percentage of incident power reflected (`100 * |Gamma|^2`).
    pub reflected_power_pct: f64,
    /// Percentage of incident power transmitted (`100 * (1 - |Gamma|^2)`).
    pub transmitted_power_pct: f64,
    /// Return loss in dB (`-s11_db`).
    pub return_loss_db: f64,
}

impl S11Input {
    /// Validate finite `s11_db <= 0.0`.
    pub fn validate(self) -> Result<(), S11Error> {
        if self.s11_db.is_finite() && self.s11_db <= 0.0 {
            Ok(())
        } else {
            Err(S11Error::InvalidS11Db)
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

/// Compute reflection coefficient, VSWR, power percentages, and return loss from S11 in dB.
pub fn s11_metrics(input: S11Input) -> Result<S11Result, S11Error> {
    input.validate()?;
    let reflection_coeff = 10.0_f64.powf(input.s11_db / 20.0);
    let gamma_sq = reflection_coeff * reflection_coeff;
    let reflected_power_pct = 100.0 * gamma_sq;
    let (vswr, transmitted_power_pct) = if reflection_coeff < 1.0 {
        let one_minus_gamma = -(input.s11_db * (std::f64::consts::LN_10 / 20.0)).exp_m1();
        let vswr = (1.0 + reflection_coeff) / one_minus_gamma;
        let tx = if reflection_coeff <= 0.5 {
            100.0 * (1.0 - gamma_sq)
        } else {
            (100.0 * one_minus_gamma * (1.0 + reflection_coeff)).clamp(0.0, 100.0)
        };
        (Some(vswr), tx)
    } else {
        (None, 0.0)
    };
    Ok(S11Result {
        reflection_coeff,
        vswr,
        reflected_power_pct,
        transmitted_power_pct,
        return_loss_db: clean_zero(-input.s11_db),
    })
}
