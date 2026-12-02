//! End-to-end RF link-budget calculation types and engine.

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
