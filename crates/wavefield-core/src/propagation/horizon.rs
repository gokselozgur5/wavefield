//! Terrestrial radio-horizon and line-of-sight range solver.

use std::{error::Error, fmt};

/// Validation errors for terrestrial radio-horizon calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizonError {
    /// Transmitter height is non-finite or negative.
    InvalidTxHeight,
    /// Receiver height is non-finite or negative.
    InvalidRxHeight,
    /// Effective Earth radius k-factor is non-finite or not strictly positive.
    InvalidKFactor,
}

impl fmt::Display for HorizonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidTxHeight => "tx height must be finite and non-negative",
            Self::InvalidRxHeight => "rx height must be finite and non-negative",
            Self::InvalidKFactor => "k-factor must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for HorizonError {}
