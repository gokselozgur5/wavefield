//! Symmetrical Pi and Tee resistive RF attenuator pad resistor solver.

use std::{fmt, str::FromStr};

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
