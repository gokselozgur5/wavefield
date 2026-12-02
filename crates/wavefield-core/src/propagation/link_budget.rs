//! End-to-end RF link-budget calculation types and engine.

use super::fspl_db;
use std::{error::Error, fmt};

/// Input parameters for an end-to-end RF link-budget calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkBudgetInput {
    /// Carrier frequency in Hertz (must be finite and positive).
    pub freq_hz: f64,
    /// Link distance in meters (must be finite and positive).
    pub distance_m: f64,
    /// Transmitter output power in dBm.
    pub tx_power_dbm: f64,
    /// Transmit antenna gain in dBi.
    pub tx_gain_dbi: f64,
    /// Receive antenna gain in dBi.
    pub rx_gain_dbi: f64,
    /// Combined cable and miscellaneous system losses in dB (must be >= 0).
    pub misc_loss_db: f64,
    /// Receiver sensitivity threshold in dBm for fade-margin evaluation.
    pub rx_sensitivity_dbm: f64,
}

/// Computed RF link-budget metrics from transmitter to receiver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkBudget {
    /// Effective Isotropic Radiated Power in dBm.
    pub eirp_dbm: f64,
    /// Free-Space Path Loss in dB.
    pub fspl_db: f64,
    /// Sum of FSPL and miscellaneous losses in dB.
    pub total_loss_db: f64,
    /// Received signal power at the receiver input in dBm.
    pub rx_power_dbm: f64,
    /// Available fade margin above receiver sensitivity in dB.
    pub fade_margin_db: f64,
    /// Whether the link meets or exceeds receiver sensitivity.
    pub link_viable: bool,
}

/// Validation errors for RF link-budget calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkBudgetError {
    /// Carrier frequency is not finite or not strictly positive.
    InvalidFrequency,
    /// Link distance is not finite or not strictly positive.
    InvalidDistance,
    /// Miscellaneous system loss is negative or non-finite.
    InvalidMiscLoss,
    /// Power, antenna gain, or receiver sensitivity is non-finite.
    NonFiniteLevel,
}

impl fmt::Display for LinkBudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDistance => "distance must be finite and positive",
            Self::InvalidMiscLoss => "miscellaneous loss must be finite and non-negative",
            Self::NonFiniteLevel => "power, gain, and sensitivity values must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for LinkBudgetError {}

/// Compute end-to-end RF link budget including EIRP, FSPL, losses, and fade margin.
pub fn link_budget(input: LinkBudgetInput) -> Result<LinkBudget, LinkBudgetError> {
    if !input.freq_hz.is_finite() || input.freq_hz <= 0.0 {
        return Err(LinkBudgetError::InvalidFrequency);
    }
    if !input.distance_m.is_finite() || input.distance_m <= 0.0 {
        return Err(LinkBudgetError::InvalidDistance);
    }
    if !input.misc_loss_db.is_finite() || input.misc_loss_db < 0.0 {
        return Err(LinkBudgetError::InvalidMiscLoss);
    }
    if ![
        input.tx_power_dbm,
        input.tx_gain_dbi,
        input.rx_gain_dbi,
        input.rx_sensitivity_dbm,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err(LinkBudgetError::NonFiniteLevel);
    }

    let eirp_dbm = input.tx_power_dbm + input.tx_gain_dbi;
    let fspl_db = fspl_db(input.distance_m, input.freq_hz);
    let total_loss_db = fspl_db + input.misc_loss_db;
    let rx_power_dbm = eirp_dbm + input.rx_gain_dbi - total_loss_db;
    let fade_margin_db = rx_power_dbm - input.rx_sensitivity_dbm;

    Ok(LinkBudget {
        eirp_dbm,
        fspl_db,
        total_loss_db,
        rx_power_dbm,
        fade_margin_db,
        link_viable: fade_margin_db >= 0.0,
    })
}
