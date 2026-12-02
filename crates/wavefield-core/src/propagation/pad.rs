//! Symmetrical Pi and Tee resistive RF attenuator pad resistor solver.

use std::{error::Error, fmt, str::FromStr};

/// Symmetrical resistive RF attenuator pad topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadTopology {
    /// Symmetrical Pi (shunt-series-shunt) resistive pad.
    Pi,
    /// Symmetrical Tee (series-shunt-series) resistive pad.
    Tee,
}

impl fmt::Display for PadTopology {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pi => f.write_str("pi"),
            Self::Tee => f.write_str("tee"),
        }
    }
}

impl FromStr for PadTopology {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("pi") {
            Ok(Self::Pi)
        } else if s.eq_ignore_ascii_case("tee") {
            Ok(Self::Tee)
        } else {
            Err("topology must be pi or tee")
        }
    }
}

/// Validation errors for resistive RF attenuator pad calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadError {
    /// Attenuation in decibels is non-finite or not strictly positive.
    InvalidAttenuation,
    /// Characteristic system impedance in Ohms is non-finite or not strictly positive.
    InvalidImpedance,
}

impl fmt::Display for PadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidAttenuation => "attenuation must be finite and positive",
            Self::InvalidImpedance => "characteristic impedance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for PadError {}

/// Input parameters for symmetrical resistive RF attenuator pad design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PadInput {
    /// Pad topology (`Pi` or `Tee`).
    pub topology: PadTopology,
    /// Target attenuation in decibels (must be finite and positive).
    pub attenuation_db: f64,
    /// Characteristic system impedance in Ohms (must be finite and positive).
    pub z0_ohm: f64,
}

/// Computed series and shunt resistor values in Ohms for a symmetrical attenuator pad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PadResult {
    /// Series resistor value in Ohms.
    pub r_series_ohm: f64,
    /// Shunt resistor value in Ohms (each outer leg for `Pi`, center leg for `Tee`).
    pub r_shunt_ohm: f64,
}

impl PadInput {
    /// Validate finite strictly positive `attenuation_db` and `z0_ohm`.
    pub fn validate(self) -> Result<(), PadError> {
        if !self.attenuation_db.is_finite() || self.attenuation_db <= 0.0 {
            return Err(PadError::InvalidAttenuation);
        }
        if !self.z0_ohm.is_finite() || self.z0_ohm <= 0.0 {
            return Err(PadError::InvalidImpedance);
        }
        Ok(())
    }
}

fn solve_small_pad(topology: PadTopology, attenuation_db: f64, z0_ohm: f64) -> (f64, f64) {
    let m = (attenuation_db * (std::f64::consts::LN_10 / 20.0)).exp_m1();
    match topology {
        PadTopology::Pi => (
            z0_ohm * ((m * (2.0 + m)) / (2.0 * (1.0 + m))),
            (z0_ohm / m) * (2.0 + m),
        ),
        PadTopology::Tee => (
            z0_ohm * (m / (2.0 + m)),
            (z0_ohm / m) * ((2.0 * (1.0 + m)) / (2.0 + m)),
        ),
    }
}

/// Compute series and shunt resistor values in Ohms for a symmetrical Pi or Tee attenuator pad.
pub fn attenuator_pad(input: PadInput) -> Result<PadResult, PadError> {
    input.validate()?;
    let (r_series_ohm, r_shunt_ohm) = if input.attenuation_db < 2.0 {
        solve_small_pad(input.topology, input.attenuation_db, input.z0_ohm)
    } else if input.attenuation_db <= 6000.0 {
        let k = 10.0_f64.powf(input.attenuation_db / 20.0);
        let s = 0.5 * (k - 1.0 / k);
        let c = (k + 1.0) / (k - 1.0);
        match input.topology {
            PadTopology::Pi => (input.z0_ohm * s, input.z0_ohm * c),
            PadTopology::Tee => (input.z0_ohm / c, input.z0_ohm / s),
        }
    } else {
        let u = (input.attenuation_db / 20.0) * std::f64::consts::LN_10;
        let ln_z0 = input.z0_ohm.ln();
        match input.topology {
            PadTopology::Pi => ((ln_z0 - std::f64::consts::LN_2 + u).exp(), input.z0_ohm),
            PadTopology::Tee => (input.z0_ohm, (ln_z0 + std::f64::consts::LN_2 - u).exp()),
        }
    };
    Ok(PadResult {
        r_series_ohm,
        r_shunt_ohm,
    })
}
