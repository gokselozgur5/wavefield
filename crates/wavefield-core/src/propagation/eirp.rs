//! Transmitter EIRP and ERP radiated power solver.

use std::{error::Error, fmt};

/// Validation errors for transmitter EIRP and ERP calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EirpError {
    /// Transmitter output power in dBm is non-finite.
    NonFiniteTxPower,
    /// Feedline and miscellaneous loss in dB is non-finite or negative.
    InvalidLoss,
    /// Antenna gain in dBi is non-finite.
    NonFiniteGain,
}

impl fmt::Display for EirpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteTxPower => "tx power must be finite",
            Self::InvalidLoss => "feedline loss must be finite and non-negative",
            Self::NonFiniteGain => "antenna gain must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for EirpError {}
