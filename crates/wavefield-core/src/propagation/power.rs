//! RF power and RMS voltage unit converter across dBm, Watts, dBW, and dBV.

use std::{error::Error, fmt};

/// Validation errors for RF power and voltage unit conversion calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerError {
    /// Power level in dBm is non-finite.
    NonFiniteDbm,
    /// Characteristic system impedance in Ohms is non-finite or not strictly positive.
    InvalidImpedance,
}

impl fmt::Display for PowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteDbm => "power in dBm must be finite",
            Self::InvalidImpedance => "characteristic impedance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for PowerError {}

/// Input parameters for RF power and RMS voltage unit conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerInput {
    /// Power level in dBm (must be finite).
    pub dbm: f64,
    /// Characteristic system impedance in Ohms (must be finite and positive).
    pub z0_ohm: f64,
}

/// Converted linear and logarithmic RF power and RMS voltage quantities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerResult {
    /// Linear power in Watts (`10^((dbm - 30.0) / 10.0)`).
    pub watts: f64,
    /// Power level in dBW (`dbm - 30.0`).
    pub dbw: f64,
    /// RMS voltage across `z0_ohm` in Volts (`sqrt(watts * z0_ohm)`).
    pub vrms: f64,
    /// Voltage level in dBV (`20.0 * log10(vrms)`), or `None` if `vrms` underflows to `0.0`.
    pub dbv: Option<f64>,
}

impl PowerInput {
    /// Validate finite `dbm` and finite strictly positive `z0_ohm`.
    pub fn validate(self) -> Result<(), PowerError> {
        if !self.dbm.is_finite() {
            return Err(PowerError::NonFiniteDbm);
        }
        if !self.z0_ohm.is_finite() || self.z0_ohm <= 0.0 {
            return Err(PowerError::InvalidImpedance);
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

/// Convert RF power in dBm to Watts, dBW, RMS voltage, and dBV for a system impedance `z0_ohm`.
pub fn power_convert(input: PowerInput) -> Result<PowerResult, PowerError> {
    input.validate()?;
    let dbw = clean_zero(input.dbm - 30.0);
    let watts = 10.0_f64.powf(dbw / 10.0);
    let prod = watts * input.z0_ohm;
    let vrms = if prod.is_finite() && prod >= f64::MIN_POSITIVE {
        prod.sqrt()
    } else {
        watts.sqrt() * input.z0_ohm.sqrt()
    };
    let dbv = if vrms == 0.0 {
        None
    } else if vrms.is_finite() {
        Some(clean_zero(20.0 * vrms.log10()))
    } else {
        Some(clean_zero(dbw + 10.0 * input.z0_ohm.log10()))
    };
    Ok(PowerResult {
        watts,
        dbw,
        vrms,
        dbv,
    })
}
