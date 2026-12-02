//! Low-pass lumped-element L-section LC impedance matching network solver.

use std::{error::Error, f64::consts::PI, fmt};

/// Validation errors for low-pass L-section matching network calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LMatchError {
    /// Source resistance in Ohms is non-finite or not strictly positive.
    InvalidSourceResistance,
    /// Load resistance in Ohms is non-finite or not strictly positive.
    InvalidLoadResistance,
    /// Design center frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
}

impl fmt::Display for LMatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidSourceResistance => "source resistance must be finite and positive",
            Self::InvalidLoadResistance => "load resistance must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for LMatchError {}

/// Input parameters for low-pass L-section impedance matching network design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LMatchInput {
    /// Source resistance in Ohms (must be finite and positive).
    pub r_source_ohm: f64,
    /// Load resistance in Ohms (must be finite and positive).
    pub r_load_ohm: f64,
    /// Design center frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
}

/// Computed low-pass L-section Q factor, topology orientation, and LC element values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LMatchResult {
    /// Loaded network quality factor (`sqrt(r_high / r_low - 1)`, `0.0` when matched).
    pub q_factor: f64,
    /// Whether the shunt capacitor sits across the load (`r_load_ohm >= r_source_ohm`).
    pub shunt_across_load: bool,
    /// Series inductor reactance in Ohms (`q_factor * r_low`).
    pub x_series_ohm: f64,
    /// Shunt capacitor susceptance in Siemens (`q_factor / r_high`).
    pub b_shunt_siemens: f64,
    /// Series inductance in nanohenries (`(x_series_ohm / omega) * 1e9`).
    pub series_inductance_nh: f64,
    /// Shunt capacitance in picofarads (`(b_shunt_siemens / omega) * 1e12`).
    pub shunt_capacitance_pf: f64,
}

impl LMatchInput {
    /// Validate finite strictly positive `r_source_ohm`, `r_load_ohm`, and `freq_ghz`.
    pub fn validate(self) -> Result<(), LMatchError> {
        if !self.r_source_ohm.is_finite() || self.r_source_ohm <= 0.0 {
            return Err(LMatchError::InvalidSourceResistance);
        }
        if !self.r_load_ohm.is_finite() || self.r_load_ohm <= 0.0 {
            return Err(LMatchError::InvalidLoadResistance);
        }
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(LMatchError::InvalidFrequency);
        }
        Ok(())
    }
}

/// Compute low-pass L-section LC impedance matching network values for resistive terminations.
pub fn l_match(input: LMatchInput) -> Result<LMatchResult, LMatchError> {
    input.validate()?;
    let r_high = input.r_source_ohm.max(input.r_load_ohm);
    let r_low = input.r_source_ohm.min(input.r_load_ohm);
    let diff = r_high - r_low;
    let (q_factor, x_series_ohm, b_shunt_siemens) = if diff == 0.0 {
        (0.0, 0.0, 0.0)
    } else {
        let ratio_m1 = diff / r_low;
        let q = if ratio_m1.is_finite() {
            ratio_m1.sqrt()
        } else {
            r_high.sqrt() / r_low.sqrt()
        };
        let x = if (q * r_low).is_finite() {
            q * r_low
        } else {
            r_low.sqrt() * diff.sqrt()
        };
        let b = if q.is_finite() {
            q / r_high
        } else {
            (diff / r_high).sqrt() / (r_high.sqrt() * r_low.sqrt())
        };
        (q, x, b)
    };
    let omega = 2.0 * PI * input.freq_ghz;
    let (da, db) = if omega.is_finite() {
        (omega, 1.0)
    } else {
        (2.0 * PI, input.freq_ghz)
    };
    let scale = |v| (v / da) / db;
    let shunt_capacitance_pf = if b_shunt_siemens <= 1.0e300 {
        scale(b_shunt_siemens * 1.0e3)
    } else {
        scale(b_shunt_siemens) * 1.0e3
    };
    Ok(LMatchResult {
        q_factor,
        shunt_across_load: input.r_load_ohm >= input.r_source_ohm,
        x_series_ohm,
        b_shunt_siemens,
        series_inductance_nh: scale(x_series_ohm),
        shunt_capacitance_pf,
    })
}
