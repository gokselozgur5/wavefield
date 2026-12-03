//! Excitation source waveforms for FDTD grid injection.

/// Excitation source waveform for FDTD grid injection.
#[derive(Debug, Clone)]
pub enum SourceWaveform {
    /// Continuous wave sinusoid: `amplitude * sin(2 * pi * freq * t + phase)`.
    ContinuousWave {
        freq_hz: f64,
        amplitude: f64,
        phase_rad: f64,
    },
    /// Ricker wavelet (second derivative of Gaussian) with peak frequency `freq_hz`.
    RickerWavelet {
        freq_hz: f64,
        amplitude: f64,
        delay_s: f64,
    },
}

impl SourceWaveform {
    /// Return the configured peak amplitude of the waveform.
    #[inline]
    pub const fn amplitude(&self) -> f64 {
        match *self {
            Self::ContinuousWave { amplitude, .. } | Self::RickerWavelet { amplitude, .. } => {
                amplitude
            }
        }
    }

    /// Evaluate waveform amplitude at time `t_s`.
    #[inline]
    pub fn sample(&self, t_s: f64) -> f64 {
        match *self {
            Self::ContinuousWave {
                freq_hz,
                amplitude,
                phase_rad,
            } => amplitude * (2.0 * std::f64::consts::PI * freq_hz * t_s + phase_rad).sin(),
            Self::RickerWavelet {
                freq_hz,
                amplitude,
                delay_s,
            } => {
                let tau = std::f64::consts::PI * freq_hz * (t_s - delay_s);
                let tau_sq = tau * tau;
                amplitude * (1.0 - 2.0 * tau_sq) * (-tau_sq).exp()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SourceWaveform;

    #[test]
    fn test_ricker_wavelet_peak_and_symmetry() {
        let ricker = SourceWaveform::RickerWavelet {
            freq_hz: 1.0e9,
            amplitude: 2.5,
            delay_s: 1.0e-9,
        };
        assert_eq!(ricker.amplitude(), 2.5);
        assert!((ricker.sample(1.0e-9) - 2.5).abs() < 1e-12);
        let dt = 0.25e-9;
        assert!((ricker.sample(1.0e-9 - dt) - ricker.sample(1.0e-9 + dt)).abs() < 1e-12);
    }

    #[test]
    fn test_continuous_wave_periodicity_and_phase_offset() {
        let cw = SourceWaveform::ContinuousWave {
            freq_hz: 1.0e9,
            amplitude: 3.0,
            phase_rad: std::f64::consts::FRAC_PI_2,
        };
        assert_eq!(cw.amplitude(), 3.0);
        assert!((cw.sample(0.0) - 3.0).abs() < 1e-12);
        assert!((cw.sample(1.0e-9) - 3.0).abs() < 1e-12);
        assert!((cw.sample(0.5e-9) + 3.0).abs() < 1e-12);
    }

    #[test]
    fn test_zero_amplitude_and_far_tail_ricker_decay() {
        let zero_cw = SourceWaveform::ContinuousWave {
            freq_hz: 2.4e9,
            amplitude: 0.0,
            phase_rad: 0.5,
        };
        assert_eq!(zero_cw.sample(1.23e-9), 0.0);

        let ricker = SourceWaveform::RickerWavelet {
            freq_hz: 1.0e9,
            amplitude: 1.0,
            delay_s: 1.0e-9,
        };
        assert!(ricker.sample(10.0e-9).abs() < 1e-12);
    }

    #[test]
    fn test_ricker_wavelet_amplitude_scaling_and_symmetry() {
        let unit = SourceWaveform::RickerWavelet {
            freq_hz: 2.0e9,
            amplitude: 1.0,
            delay_s: 1.0e-9,
        };
        let scaled = SourceWaveform::RickerWavelet {
            freq_hz: 2.0e9,
            amplitude: 2.5,
            delay_s: 1.0e-9,
        };
        assert!((scaled.sample(1.2e-9) - 2.5 * unit.sample(1.2e-9)).abs() < 1e-12);
        assert!((unit.sample(0.8e-9) - unit.sample(1.2e-9)).abs() < 1e-12);
    }

    #[test]
    fn test_continuous_wave_zero_phase_quarter_period() {
        let cw = SourceWaveform::ContinuousWave {
            freq_hz: 1.0e9,
            amplitude: 2.0,
            phase_rad: 0.0,
        };
        assert!(cw.sample(0.0).abs() < 1e-12);
        assert!((cw.sample(0.25e-9) - 2.0).abs() < 1e-12);
    }
}
