//! Pure RF link-budget, two-ray, and Fresnel zone calculations.

use wavefield_core::{
    materials::SPEED_OF_LIGHT,
    propagation::{self, LinkBudgetInput},
};

pub use propagation::{
    ApertureInput, ApertureResult, BandInput, BandResult, BeamInput, BeamResult, BrewsterInput,
    BrewsterResult, CapacityInput, CapacityResult, CascadeResult, CascadeStage, CoaxInput,
    CoaxResult, DelaySpreadInput, DelaySpreadResult, DiffractionInput, DiffractionResult,
    DishInput, DishResult, DopplerInput, DopplerResult, EirpInput, EirpResult, FresnelZoneInput,
    FresnelZoneResult, GOverTInput, GOverTResult, GasInput, GasResult, HorizonInput, HorizonResult,
    LMatchInput, LMatchResult, MicrostripInput, MicrostripResult, NoiseInput, NoiseResult,
    PadInput, PadResult, PadTopology, PolarizationInput, PolarizationResult, PowerInput,
    PowerResult, PulseRadarInput, PulseRadarResult, QwaveInput, QwaveResult, RadarInput,
    RadarResult, RainInput, RainResult, S11Input, S11Result, SkinDepthInput, SkinDepthResult,
    SlantInput, SlantResult, SnellInput, SnellResult, StubInput, StubResult, TwoRayInput,
    TwoRayResult, VswrInput, VswrResult, WaveguideInput, WaveguideResult,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkBudgetParams {
    pub freq_ghz: f64,
    pub dist_km: f64,
    pub tx_dbm: f64,
    pub tx_gain_dbi: f64,
    pub rx_gain_dbi: f64,
    pub loss_db: f64,
    pub rx_sens_dbm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkBudget {
    pub eirp_dbm: f64,
    pub fspl_db: f64,
    pub total_loss_db: f64,
    pub rx_power_dbm: f64,
    pub fade_margin_db: f64,
    pub link_viable: bool,
    pub fresnel_r1_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FresnelClearance {
    pub r1_m: f64,
    pub clearance_m: f64,
    pub clear_60pct: bool,
}

pub fn fresnel_r1_m(freq_ghz: f64, dist_km: f64) -> f64 {
    0.5 * ((SPEED_OF_LIGHT / (freq_ghz * 1e9)) * dist_km * 1000.0).sqrt()
}

pub fn link_budget(p: LinkBudgetParams) -> Result<LinkBudget, String> {
    let r = propagation::link_budget(LinkBudgetInput {
        freq_hz: p.freq_ghz * 1e9,
        distance_m: p.dist_km * 1000.0,
        tx_power_dbm: p.tx_dbm,
        tx_gain_dbi: p.tx_gain_dbi,
        rx_gain_dbi: p.rx_gain_dbi,
        misc_loss_db: p.loss_db,
        rx_sensitivity_dbm: p.rx_sens_dbm,
    })
    .map_err(|e| e.to_string())?;
    Ok(LinkBudget {
        eirp_dbm: r.eirp_dbm,
        fspl_db: r.fspl_db,
        total_loss_db: r.total_loss_db,
        rx_power_dbm: r.rx_power_dbm,
        fade_margin_db: r.fade_margin_db,
        link_viable: r.link_viable,
        fresnel_r1_m: fresnel_r1_m(p.freq_ghz, p.dist_km),
    })
}

pub fn fresnel_clearance(
    freq_ghz: f64,
    dist_km: f64,
    obstacle_dist_km: f64,
    obstacle_height_m: f64,
) -> Result<FresnelClearance, &'static str> {
    if !(freq_ghz.is_finite() && freq_ghz > 0.0 && dist_km.is_finite() && dist_km > 0.0) {
        return Err("frequency and distance must be positive");
    }
    if !(obstacle_dist_km.is_finite() && obstacle_dist_km > 0.0 && obstacle_dist_km < dist_km) {
        return Err("obstacle distance must be between 0 and total distance");
    }
    if !(obstacle_height_m.is_finite() && obstacle_height_m >= 0.0) {
        return Err("obstacle height must be non-negative");
    }
    let lambda = SPEED_OF_LIGHT / (freq_ghz * 1e9);
    let d1 = obstacle_dist_km * 1000.0;
    let d2 = (dist_km - obstacle_dist_km) * 1000.0;
    let r1_m = (lambda * d1 * d2 / (d1 + d2)).sqrt();
    let clearance_m = r1_m - obstacle_height_m;
    Ok(FresnelClearance {
        r1_m,
        clearance_m,
        clear_60pct: clearance_m >= 0.6 * r1_m,
    })
}

pub fn two_ray(input: TwoRayInput) -> Result<TwoRayResult, String> {
    propagation::two_ray_path_loss(input).map_err(|e| e.to_string())
}

pub fn channel_capacity(input: CapacityInput) -> Result<CapacityResult, String> {
    propagation::channel_capacity(input).map_err(|e| e.to_string())
}

pub fn radar_range(input: RadarInput) -> Result<RadarResult, String> {
    propagation::radar_range(input).map_err(|e| e.to_string())
}

pub fn array_beam(input: BeamInput) -> Result<BeamResult, String> {
    propagation::array_beam(input).map_err(|e| e.to_string())
}

pub fn doppler_shift(input: DopplerInput) -> Result<DopplerResult, String> {
    propagation::doppler_shift(input).map_err(|e| e.to_string())
}

pub fn delay_spread(input: DelaySpreadInput<'_>) -> Result<DelaySpreadResult, String> {
    propagation::delay_spread(input).map_err(|e| e.to_string())
}

pub fn diffraction_loss(input: DiffractionInput) -> Result<DiffractionResult, String> {
    propagation::diffraction_loss(input).map_err(|e| e.to_string())
}

pub fn friis_cascade(stages: &[CascadeStage]) -> Result<CascadeResult, String> {
    propagation::friis_cascade(stages).map_err(|e| e.to_string())
}

pub fn polarization_loss(input: PolarizationInput) -> Result<PolarizationResult, String> {
    propagation::polarization_loss(input).map_err(|e| e.to_string())
}

pub fn skin_depth(input: SkinDepthInput) -> Result<SkinDepthResult, String> {
    propagation::skin_depth(input).map_err(|e| e.to_string())
}

pub fn vswr_mismatch(input: VswrInput) -> Result<VswrResult, String> {
    propagation::vswr_mismatch(input).map_err(|e| e.to_string())
}

pub fn rain_attenuation(input: RainInput) -> Result<RainResult, String> {
    propagation::rain_attenuation(input).map_err(|e| e.to_string())
}

pub fn gas_attenuation(input: GasInput) -> Result<GasResult, String> {
    propagation::gas_attenuation(input).map_err(|e| e.to_string())
}

pub fn slant_range(input: SlantInput) -> Result<SlantResult, String> {
    propagation::slant_range(input).map_err(|e| e.to_string())
}

pub fn effective_aperture(input: ApertureInput) -> Result<ApertureResult, String> {
    propagation::effective_aperture(input).map_err(|e| e.to_string())
}

pub fn dish_gain(input: DishInput) -> Result<DishResult, String> {
    propagation::dish_gain(input).map_err(|e| e.to_string())
}

pub fn radio_horizon(input: HorizonInput) -> Result<HorizonResult, String> {
    propagation::radio_horizon(input).map_err(|e| e.to_string())
}

pub fn eirp_power(input: EirpInput) -> Result<EirpResult, String> {
    propagation::eirp_power(input).map_err(|e| e.to_string())
}

pub fn band_info(input: BandInput) -> Result<BandResult, String> {
    propagation::band_info(input).map_err(|e| e.to_string())
}

pub fn thermal_noise(input: NoiseInput) -> Result<NoiseResult, String> {
    propagation::thermal_noise(input).map_err(|e| e.to_string())
}

pub fn waveguide_te10(input: WaveguideInput) -> Result<WaveguideResult, String> {
    propagation::waveguide_te10(input).map_err(|e| e.to_string())
}

pub fn coax_line(input: CoaxInput) -> Result<CoaxResult, String> {
    propagation::coax_line(input).map_err(|e| e.to_string())
}

pub fn microstrip_line(input: MicrostripInput) -> Result<MicrostripResult, String> {
    propagation::microstrip_line(input).map_err(|e| e.to_string())
}

pub fn quarter_wave_match(input: QwaveInput) -> Result<QwaveResult, String> {
    propagation::quarter_wave_match(input).map_err(|e| e.to_string())
}

pub fn brewster_angle(input: BrewsterInput) -> Result<BrewsterResult, String> {
    propagation::brewster_angle(input).map_err(|e| e.to_string())
}

pub fn snell_refraction(input: SnellInput) -> Result<SnellResult, String> {
    propagation::snell_refraction(input).map_err(|e| e.to_string())
}

pub fn attenuator_pad(input: PadInput) -> Result<PadResult, String> {
    propagation::attenuator_pad(input).map_err(|e| e.to_string())
}

pub fn l_match(input: LMatchInput) -> Result<LMatchResult, String> {
    propagation::l_match(input).map_err(|e| e.to_string())
}

pub fn g_over_t(input: GOverTInput) -> Result<GOverTResult, String> {
    propagation::g_over_t(input).map_err(|e| e.to_string())
}

pub fn shunt_stub_match(input: StubInput) -> Result<StubResult, String> {
    propagation::shunt_stub_match(input).map_err(|e| e.to_string())
}

pub fn s11_metrics(input: S11Input) -> Result<S11Result, String> {
    propagation::s11_metrics(input).map_err(|e| e.to_string())
}

pub fn power_convert(input: PowerInput) -> Result<PowerResult, String> {
    propagation::power_convert(input).map_err(|e| e.to_string())
}

pub fn fresnel_zone(input: FresnelZoneInput) -> Result<FresnelZoneResult, String> {
    propagation::fresnel_zone(input).map_err(|e| e.to_string())
}

pub fn pulse_radar(input: PulseRadarInput) -> Result<PulseRadarResult, String> {
    propagation::pulse_radar(input).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(freq_ghz: f64, dist_km: f64, tx_dbm: f64) -> Result<LinkBudget, String> {
        link_budget(LinkBudgetParams {
            freq_ghz,
            dist_km,
            tx_dbm,
            tx_gain_dbi: 0.0,
            rx_gain_dbi: 0.0,
            loss_db: 0.0,
            rx_sens_dbm: -90.0,
        })
    }

    #[test]
    fn computes_24ghz_1km_budget() {
        let r = budget(2.4, 1.0, 20.0).unwrap();
        assert!((r.fspl_db - 100.052).abs() < 0.05);
        assert!((r.rx_power_dbm + 80.052).abs() < 0.05);
        assert!((r.fade_margin_db - 9.948).abs() < 0.05);
        assert!(r.link_viable);
        assert!((r.fresnel_r1_m - 5.59).abs() < 0.05);
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(budget(0.0, 1.0, 20.0).is_err());
        assert!(budget(2.4, -1.0, 20.0).is_err());
        assert!(budget(2.4, 1.0, f64::NAN).is_err());
    }

    #[test]
    fn computes_budget_with_gains_loss_and_sensitivity() {
        let r = link_budget(LinkBudgetParams {
            freq_ghz: 2.4,
            dist_km: 1.0,
            tx_dbm: 20.0,
            tx_gain_dbi: 6.0,
            rx_gain_dbi: 3.0,
            loss_db: 2.0,
            rx_sens_dbm: -95.0,
        })
        .unwrap();
        assert!((r.eirp_dbm - 26.0).abs() < 1e-6);
        assert!((r.total_loss_db - (r.fspl_db + 2.0)).abs() < 1e-6);
        assert!((r.fade_margin_db - 21.948).abs() < 0.05);
        assert!(r.link_viable);
    }

    #[test]
    fn computes_fresnel_clearance_midpoint() {
        let c = fresnel_clearance(2.4, 1.0, 0.5, 1.0).unwrap();
        assert!((c.r1_m - 5.59).abs() < 0.05);
        assert!((c.clearance_m - 4.59).abs() < 0.05);
        assert!(c.clear_60pct);
        assert!(fresnel_clearance(2.4, 1.0, 1.0, 0.0).is_err());
    }

    #[test]
    fn computes_two_ray_path_loss() {
        let base = TwoRayInput {
            freq_ghz: 2.4,
            dist_km: 5.0,
            tx_height_m: 10.0,
            rx_height_m: 2.0,
            tx_dbm: 20.0,
        };
        let r = two_ray(base).unwrap();
        assert!(r.beyond_crossover);
        assert!((r.two_ray_loss_db - 121.938).abs() < 0.05);
        assert!((r.rx_power_dbm + 101.938).abs() < 0.05);
        assert!(two_ray(TwoRayInput {
            freq_ghz: 0.0,
            ..base
        })
        .is_err());
    }

    #[test]
    fn computes_channel_capacity() {
        let base = CapacityInput {
            bandwidth_hz: 20.0e6,
            rx_power_dbm: -80.0,
            noise_figure_db: 5.0,
            temp_k: 290.0,
        };
        let r = channel_capacity(base).unwrap();
        assert!((r.thermal_noise_dbm + 100.9649).abs() < 0.01);
        assert!((r.total_noise_dbm + 95.9649).abs() < 0.01);
        assert!((r.snr_db - 15.9649).abs() < 0.01);
        assert!(r.capacity_mbps > 100.0);
        assert!(channel_capacity(CapacityInput {
            bandwidth_hz: 0.0,
            ..base
        })
        .is_err());
    }

    #[test]
    fn computes_monostatic_radar_range() {
        let base = RadarInput {
            freq_ghz: 10.0,
            tx_dbm: 60.0,
            antenna_gain_dbi: 30.0,
            rcs_m2: 1.0,
            min_rx_dbm: -100.0,
        };
        let r = radar_range(base).unwrap();
        assert!((r.wavelength_m - 0.029_979_2).abs() < 1e-6);
        assert!((r.max_range_km - 8.203_57).abs() < 1e-4);
        assert!(radar_range(RadarInput {
            rcs_m2: 0.0,
            ..base
        })
        .is_err());
    }

    #[test]
    fn computes_ula_array_beam() {
        let base = BeamInput {
            elements: 8,
            spacing_lambda: 0.5,
            steer_deg: 30.0,
            eval_deg: 30.0,
        };
        let r = array_beam(base).unwrap();
        assert!((r.array_factor - 1.0).abs() < 1e-12);
        assert!((r.gain_dbi - 9.0309).abs() < 1e-3);
        assert!((r.hpbw_deg - 14.727).abs() < 0.05);
        assert!(array_beam(BeamInput {
            steer_deg: 95.0,
            ..base
        })
        .is_err());
    }

    #[test]
    fn computes_doppler_shift() {
        let base = DopplerInput {
            freq_ghz: 2.4,
            velocity_mps: 30.0,
            angle_deg: 0.0,
        };
        let r = doppler_shift(base).unwrap();
        assert!((r.doppler_shift_hz - 240.1661).abs() < 1e-4);
        assert!((r.observed_freq_ghz - 2.400_000_240).abs() < 1e-9);
        assert!((r.coherence_time_s.unwrap() - 0.001_761).abs() < 1e-5);
        assert!(doppler_shift(DopplerInput {
            angle_deg: 90.0,
            ..base
        })
        .unwrap()
        .coherence_time_s
        .is_none());
        assert!(doppler_shift(DopplerInput {
            velocity_mps: 3.0e8,
            ..base
        })
        .is_err());
    }

    #[test]
    fn computes_delay_spread() {
        let r = delay_spread(DelaySpreadInput {
            delays_ns: &[0.0, 100.0],
            powers_db: &[0.0, 0.0],
        })
        .unwrap();
        assert!((r.mean_excess_delay_ns - 50.0).abs() < 1e-12);
        assert!((r.rms_delay_spread_ns - 50.0).abs() < 1e-12);
        assert!((r.coherence_bw_50_hz.unwrap() - 4.0e6).abs() < 1e-6);
        assert!((r.coherence_bw_90_hz.unwrap() - 4.0e5).abs() < 1e-6);

        let single = delay_spread(DelaySpreadInput {
            delays_ns: &[10.0],
            powers_db: &[0.0],
        })
        .unwrap();
        assert!(single.coherence_bw_50_hz.is_none() && single.coherence_bw_90_hz.is_none());
        assert!(delay_spread(DelaySpreadInput {
            delays_ns: &[-1.0],
            powers_db: &[0.0],
        })
        .is_err());
    }

    #[test]
    fn computes_diffraction_loss() {
        let blocked = diffraction_loss(DiffractionInput {
            freq_ghz: 2.4,
            d1_km: 1.0,
            d2_km: 1.0,
            obstacle_height_m: 5.0,
        })
        .unwrap();
        assert!((blocked.wavelength_m - 0.124_914).abs() < 1e-6);
        assert!((blocked.fresnel_v - 0.894_737).abs() < 1e-6);
        assert!((blocked.loss_db - 13.228_131).abs() < 1e-5);

        let clear = diffraction_loss(DiffractionInput {
            freq_ghz: 2.4,
            d1_km: 1.0,
            d2_km: 1.0,
            obstacle_height_m: -5.0,
        })
        .unwrap();
        assert_eq!(clear.loss_db, 0.0);
        assert!(diffraction_loss(DiffractionInput {
            freq_ghz: 2.4,
            d1_km: 0.0,
            d2_km: 1.0,
            obstacle_height_m: 5.0,
        })
        .is_err());
    }

    #[test]
    fn computes_friis_cascade() {
        let r = friis_cascade(&[
            CascadeStage {
                gain_db: 20.0,
                nf_db: 1.0,
            },
            CascadeStage {
                gain_db: -3.0,
                nf_db: 3.0,
            },
            CascadeStage {
                gain_db: 10.0,
                nf_db: 10.0,
            },
        ])
        .unwrap();
        assert!((r.total_gain_db - 27.0).abs() < 1e-12);
        assert!((r.total_noise_factor - 1.448_451_64).abs() < 1e-8);
        assert!((r.total_nf_db - 1.609_040).abs() < 1e-6);
        assert!((r.equivalent_temp_k - 130.050_977).abs() < 1e-5);
        assert!(friis_cascade(&[]).is_err());
        assert!(friis_cascade(&[CascadeStage {
            gain_db: 10.0,
            nf_db: -1.0,
        }])
        .is_err());
    }

    #[test]
    fn computes_polarization_loss() {
        let aligned = polarization_loss(PolarizationInput { tilt_deg: 0.0 }).unwrap();
        assert_eq!(aligned.plf, 1.0);
        assert_eq!(aligned.loss_db, Some(0.0));

        let tilted = polarization_loss(PolarizationInput { tilt_deg: 45.0 }).unwrap();
        assert!((tilted.plf - 0.5).abs() < 1e-12);
        assert!((tilted.loss_db.unwrap() - 3.010_299_957).abs() < 1e-6);

        let ortho = polarization_loss(PolarizationInput { tilt_deg: 90.0 }).unwrap();
        assert_eq!(ortho.plf, 0.0);
        assert!(ortho.loss_db.is_none());

        assert!(polarization_loss(PolarizationInput { tilt_deg: f64::NAN }).is_err());
    }

    #[test]
    fn computes_skin_depth() {
        let cu = skin_depth(SkinDepthInput {
            freq_ghz: 1.0,
            conductivity_s_m: 5.96e7,
            rel_permeability: 1.0,
        })
        .unwrap();
        assert!((cu.skin_depth_m - 2.061_565e-6).abs() < 1e-12);
        assert!((cu.skin_depth_um - 2.061_565).abs() < 1e-6);
        assert!((cu.surface_resistance_ohm - 0.008_139).abs() < 1e-6);

        assert!(skin_depth(SkinDepthInput {
            freq_ghz: 0.0,
            conductivity_s_m: 5.96e7,
            rel_permeability: 1.0,
        })
        .is_err());
    }

    #[test]
    fn computes_vswr_mismatch() {
        let matched = vswr_mismatch(VswrInput { vswr: 1.0 }).unwrap();
        assert_eq!(matched.reflection_coeff, 0.0);
        assert!(matched.return_loss_db.is_none());
        assert_eq!(matched.mismatch_loss_db, 0.0);

        let r = vswr_mismatch(VswrInput { vswr: 2.0 }).unwrap();
        assert!((r.reflection_coeff - 1.0 / 3.0).abs() < 1e-12);
        assert!((r.reflected_power_ratio - 1.0 / 9.0).abs() < 1e-12);
        assert!((r.transmitted_power_ratio - 8.0 / 9.0).abs() < 1e-12);
        assert!((r.return_loss_db.unwrap() - 9.542_425).abs() < 1e-6);
        assert!((r.mismatch_loss_db - 0.511_525).abs() < 1e-6);

        assert!(vswr_mismatch(VswrInput { vswr: 0.9 }).is_err());
    }

    #[test]
    fn computes_rain_attenuation() {
        let r = rain_attenuation(RainInput {
            freq_ghz: 28.0,
            rain_rate_mm_hr: 25.0,
            dist_km: 2.0,
        })
        .unwrap();
        assert!((r.k - 0.205_091).abs() < 1e-6);
        assert!((r.alpha - 0.9679).abs() < 1e-4);
        assert!((r.specific_attenuation_db_per_km - 4.6236).abs() < 1e-3);
        assert!((r.total_loss_db - 9.2472).abs() < 2e-3);

        assert!(rain_attenuation(RainInput {
            freq_ghz: 28.0,
            rain_rate_mm_hr: -1.0,
            dist_km: 2.0,
        })
        .is_err());
    }

    #[test]
    fn computes_gas_attenuation() {
        let r = gas_attenuation(GasInput {
            freq_ghz: 60.0,
            dist_km: 2.0,
            water_vapor_g_m3: 7.5,
        })
        .unwrap();
        assert!((r.oxygen_db_per_km - 15.0).abs() < 1e-9);
        assert!((r.water_vapor_db_per_km - 0.172_853).abs() < 1e-5);
        assert!((r.specific_db_per_km - 15.172_853).abs() < 1e-5);
        assert!((r.total_loss_db - 30.345_706).abs() < 1e-4);

        assert!(gas_attenuation(GasInput {
            freq_ghz: 60.0,
            dist_km: 2.0,
            water_vapor_g_m3: -0.5,
        })
        .is_err());
    }

    #[test]
    fn computes_slant_range() {
        let r = slant_range(SlantInput {
            altitude_km: 550.0,
            ground_range_km: 1000.0,
        })
        .unwrap();
        assert!((r.slant_range_km - 1_177.539_893).abs() < 1e-6);
        assert!((r.elevation_deg - 23.254_899).abs() < 1e-6);
        assert!((r.round_trip_delay_ms - 7.855_701).abs() < 1e-6);
        assert!(r.above_horizon);

        assert!(slant_range(SlantInput {
            altitude_km: 0.0,
            ground_range_km: 100.0,
        })
        .is_err());
    }

    #[test]
    fn computes_effective_aperture() {
        let r = effective_aperture(ApertureInput {
            freq_ghz: 10.0,
            gain_dbi: 30.0,
        })
        .unwrap();
        assert!((r.wavelength_m - 0.029_979_245_8).abs() < 1e-9);
        assert!((r.gain_linear - 1_000.0).abs() < 1e-9);
        assert!((r.effective_area_m2 - 0.071_520_665).abs() < 1e-8);
        assert!((r.equivalent_diameter_m - 0.301_766_364).abs() < 1e-8);

        assert!(effective_aperture(ApertureInput {
            freq_ghz: 0.0,
            gain_dbi: 30.0,
        })
        .is_err());
    }

    #[test]
    fn computes_dish_gain() {
        let r = dish_gain(DishInput {
            diameter_m: 1.0,
            freq_ghz: 10.0,
            efficiency: 0.55,
        })
        .unwrap();
        assert!((r.wavelength_m - 0.029_979_245_8).abs() < 1e-9);
        assert!((r.gain_linear - 6_039.778_740).abs() < 1e-5);
        assert!((r.gain_dbi - 37.810_210).abs() < 1e-6);
        assert!((r.beamwidth_3db_deg - 2.098_547).abs() < 1e-6);

        assert!(dish_gain(DishInput {
            diameter_m: 1.0,
            freq_ghz: 10.0,
            efficiency: 1.2,
        })
        .is_err());
    }

    #[test]
    fn computes_radio_horizon() {
        let r = radio_horizon(HorizonInput {
            tx_height_m: 30.0,
            rx_height_m: 2.0,
            k_factor: 4.0 / 3.0,
        })
        .unwrap();
        assert!((r.effective_radius_km - 8_494.666_667).abs() < 1e-5);
        assert!((r.tx_horizon_km - 22.576_113).abs() < 1e-6);
        assert!((r.rx_horizon_km - 5.829_123).abs() < 1e-6);
        assert!((r.max_los_km - 28.405_236).abs() < 1e-6);

        assert!(radio_horizon(HorizonInput {
            tx_height_m: 30.0,
            rx_height_m: 2.0,
            k_factor: 0.0,
        })
        .is_err());
    }

    #[test]
    fn computes_eirp_power() {
        let r = eirp_power(EirpInput {
            tx_dbm: 20.0,
            loss_db: 2.0,
            gain_dbi: 12.0,
        })
        .unwrap();
        assert!((r.eirp_dbm - 30.0).abs() < 1e-12);
        assert!((r.eirp_watts - 1.0).abs() < 1e-12);
        assert!((r.erp_dbm - 27.85).abs() < 1e-12);

        assert!(eirp_power(EirpInput {
            tx_dbm: 20.0,
            loss_db: -0.5,
            gain_dbi: 12.0,
        })
        .is_err());
    }

    #[test]
    fn computes_band_info() {
        let r = band_info(BandInput { freq_ghz: 10.0 }).unwrap();
        assert!((r.wavelength_m - 0.029_979_245_8).abs() < 1e-9);
        assert!((r.period_ns - 0.1).abs() < 1e-12);
        assert_eq!(r.ieee_band, "X");
        assert_eq!(r.itu_band, "SHF");

        assert!(band_info(BandInput { freq_ghz: 0.0 }).is_err());
    }

    #[test]
    fn computes_thermal_noise() {
        let r = thermal_noise(NoiseInput {
            bandwidth_hz: 20.0e6,
            temp_k: 290.0,
            nf_db: 5.0,
        })
        .unwrap();
        assert!((r.thermal_noise_watts - 8.007_764_2e-14).abs() < 1e-24);
        assert!((r.thermal_noise_dbm + 100.964_887_238).abs() < 1e-9);
        assert!((r.effective_noise_dbm + 95.964_887_238).abs() < 1e-9);

        assert!(thermal_noise(NoiseInput {
            bandwidth_hz: 0.0,
            temp_k: 290.0,
            nf_db: 0.0,
        })
        .is_err());
    }

    #[test]
    fn computes_waveguide_te10() {
        let r = waveguide_te10(WaveguideInput {
            width_mm: 22.86,
            freq_ghz: 10.0,
        })
        .unwrap();
        assert!(r.propagating);
        assert!((r.cutoff_freq_ghz - 6.557_140_376).abs() < 1e-8);
        assert!((r.guide_wavelength_mm.unwrap() - 39.707_119_211).abs() < 1e-8);
        assert!((r.wave_impedance_ohm.unwrap() - 498.974_376_309).abs() < 1e-8);

        let cut = waveguide_te10(WaveguideInput {
            width_mm: 22.86,
            freq_ghz: 5.0,
        })
        .unwrap();
        assert!(!cut.propagating && cut.guide_wavelength_mm.is_none());

        assert!(waveguide_te10(WaveguideInput {
            width_mm: 0.0,
            freq_ghz: 10.0,
        })
        .is_err());
    }

    #[test]
    fn computes_coax_line() {
        let r = coax_line(CoaxInput {
            inner_mm: 0.9,
            outer_mm: 2.95,
            dielectric_er: 2.1,
        })
        .unwrap();
        assert!((r.impedance_ohm - 49.119_324_588).abs() < 1e-8);
        assert!((r.velocity_factor - 0.690_065_559).abs() < 1e-8);
        assert!((r.delay_ns_per_m - 4.833_802_973).abs() < 1e-8);
        assert!((r.te11_cutoff_ghz - 34.208_217_830).abs() < 1e-8);

        assert!(coax_line(CoaxInput {
            inner_mm: 2.95,
            outer_mm: 2.95,
            dielectric_er: 2.1,
        })
        .is_err());
    }

    #[test]
    fn computes_microstrip_line() {
        let r = microstrip_line(MicrostripInput {
            width_mm: 3.0,
            height_mm: 1.6,
            dielectric_er: 4.4,
        })
        .unwrap();
        assert!((r.effective_permittivity - 3.324_932_429).abs() < 1e-8);
        assert!((r.impedance_ohm - 50.820_626_984).abs() < 1e-8);
        assert!((r.velocity_factor - 0.548_414_070).abs() < 1e-8);
        assert!((r.delay_ns_per_m - 6.082_340_218).abs() < 1e-8);

        assert!(microstrip_line(MicrostripInput {
            width_mm: 3.0,
            height_mm: 1.6,
            dielectric_er: 0.9,
        })
        .is_err());
    }

    #[test]
    fn computes_quarter_wave_match() {
        let r = quarter_wave_match(QwaveInput {
            z_source_ohm: 50.0,
            z_load_ohm: 100.0,
            freq_ghz: 2.4,
            dielectric_er: 1.0,
        })
        .unwrap();
        assert!((r.z_quarter_ohm - 70.710_678_119).abs() < 1e-8);
        assert!((r.quarter_wavelength_mm - 31.228_381_042).abs() < 1e-8);
        assert!((r.swr_1_5_bandwidth_pct - 78.365_310_406).abs() < 1e-8);

        assert!(quarter_wave_match(QwaveInput {
            z_source_ohm: 50.0,
            z_load_ohm: 100.0,
            freq_ghz: 2.4,
            dielectric_er: 0.9,
        })
        .is_err());
    }

    #[test]
    fn computes_brewster_angle() {
        let r = brewster_angle(BrewsterInput {
            er1: 2.25,
            er2: 1.0,
        })
        .unwrap();
        assert_eq!(r.refractive_index_1, 1.5);
        assert_eq!(r.refractive_index_2, 1.0);
        assert!((r.brewster_deg - 33.690_067_526).abs() < 1e-8);
        assert!((r.critical_deg.unwrap() - 41.810_314_896).abs() < 1e-8);

        assert!(brewster_angle(BrewsterInput { er1: 0.9, er2: 1.0 }).is_err());
    }

    #[test]
    fn computes_snell_refraction() {
        let r = snell_refraction(SnellInput {
            er1: 1.0,
            er2: 2.25,
            incident_deg: 30.0,
        })
        .unwrap();
        assert!(!r.total_internal_reflection);
        assert!((r.transmitted_deg.unwrap() - 19.471_220_634).abs() < 1e-8);
        assert!((r.gamma_te_mag - 0.240_408_206).abs() < 1e-8);
        assert!((r.gamma_tm_mag - 0.158_899_800).abs() < 1e-8);

        assert!(snell_refraction(SnellInput {
            er1: 1.0,
            er2: 2.25,
            incident_deg: 95.0,
        })
        .is_err());
    }

    #[test]
    fn computes_attenuator_pad() {
        let pi = attenuator_pad(PadInput {
            topology: PadTopology::Pi,
            attenuation_db: 20.0,
            z0_ohm: 50.0,
        })
        .unwrap();
        assert!((pi.r_series_ohm - 247.5).abs() < 1e-12);
        assert!((pi.r_shunt_ohm - 550.0 / 9.0).abs() < 1e-12);

        let tee = attenuator_pad(PadInput {
            topology: PadTopology::Tee,
            attenuation_db: 20.0,
            z0_ohm: 50.0,
        })
        .unwrap();
        assert!((tee.r_series_ohm - 450.0 / 11.0).abs() < 1e-12);
        assert!((tee.r_shunt_ohm - 1000.0 / 99.0).abs() < 1e-12);

        assert!(attenuator_pad(PadInput {
            topology: PadTopology::Pi,
            attenuation_db: 0.0,
            z0_ohm: 50.0,
        })
        .is_err());
    }

    #[test]
    fn computes_l_match() {
        let up = l_match(LMatchInput {
            r_source_ohm: 50.0,
            r_load_ohm: 100.0,
            freq_ghz: 2.4,
        })
        .unwrap();
        assert!(up.shunt_across_load);
        assert!((up.q_factor - 1.0).abs() < 1e-12);
        assert!((up.x_series_ohm - 50.0).abs() < 1e-12);
        assert!((up.b_shunt_siemens - 0.01).abs() < 1e-12);
        assert!((up.series_inductance_nh - 3.315_727_981).abs() < 1e-8);
        assert!((up.shunt_capacitance_pf - 0.663_145_596).abs() < 1e-8);

        let down = l_match(LMatchInput {
            r_source_ohm: 100.0,
            r_load_ohm: 50.0,
            freq_ghz: 2.4,
        })
        .unwrap();
        assert!(!down.shunt_across_load);

        assert!(l_match(LMatchInput {
            r_source_ohm: 0.0,
            r_load_ohm: 50.0,
            freq_ghz: 2.4,
        })
        .is_err());
    }

    #[test]
    fn computes_g_over_t() {
        let dish = g_over_t(GOverTInput {
            gain_dbi: 40.0,
            nf_db: 1.0,
            antenna_temp_k: 50.0,
        })
        .unwrap();
        assert!((dish.receiver_temp_k - 75.088_369_420).abs() < 1e-8);
        assert!((dish.system_temp_k - 125.088_369_420).abs() < 1e-8);
        assert!((dish.g_over_t_db_per_k - 19.027_830_687).abs() < 1e-8);

        assert!(g_over_t(GOverTInput {
            gain_dbi: 40.0,
            nf_db: 1.0,
            antenna_temp_k: 0.0,
        })
        .is_err());
    }

    #[test]
    fn computes_shunt_stub_match() {
        let r = shunt_stub_match(StubInput {
            r_load_ohm: 60.0,
            x_load_ohm: -80.0,
            z0_ohm: 50.0,
        })
        .unwrap();
        assert!((r.d_lambda - 0.110_423_219).abs() < 1e-8);
        assert!((r.open_stub_lambda - 0.344_974_622).abs() < 1e-8);

        assert!(shunt_stub_match(StubInput {
            r_load_ohm: 0.0,
            x_load_ohm: -80.0,
            z0_ohm: 50.0,
        })
        .is_err());
    }

    #[test]
    fn computes_s11_metrics() {
        let open = s11_metrics(S11Input { s11_db: 0.0 }).unwrap();
        assert_eq!(open.reflection_coeff, 1.0);
        assert!(open.vswr.is_none());

        let r = s11_metrics(S11Input { s11_db: -20.0 }).unwrap();
        assert!((r.reflection_coeff - 0.1).abs() < 1e-12);
        assert!((r.vswr.unwrap() - 11.0 / 9.0).abs() < 1e-12);
        assert!((r.reflected_power_pct - 1.0).abs() < 1e-12);
        assert!((r.transmitted_power_pct - 99.0).abs() < 1e-12);
        assert_eq!(r.return_loss_db, 20.0);

        assert!(s11_metrics(S11Input { s11_db: 0.5 }).is_err());
    }

    #[test]
    fn converts_rf_power() {
        let r = power_convert(PowerInput {
            dbm: 30.0,
            z0_ohm: 50.0,
        })
        .unwrap();
        assert_eq!((r.watts, r.dbw), (1.0, 0.0));
        assert!((r.vrms - 7.071_067_812).abs() < 1e-8);
        assert!((r.dbv.unwrap() - 16.989_700_043).abs() < 1e-8);

        let under = power_convert(PowerInput {
            dbm: -4000.0,
            z0_ohm: 50.0,
        })
        .unwrap();
        assert!(under.dbv.is_none());

        assert!(power_convert(PowerInput {
            dbm: 0.0,
            z0_ohm: 0.0,
        })
        .is_err());
    }

    #[test]
    fn solves_fresnel_zone() {
        let r = fresnel_zone(FresnelZoneInput {
            freq_ghz: 6.0,
            d1_km: 10.0,
            d2_km: 10.0,
            zone_n: 1,
            k_factor: 4.0 / 3.0,
        })
        .unwrap();
        assert!((r.radius_m - 15.805_918_143).abs() < 1e-8);
        assert!((r.clearance_60_m - 9.483_550_886).abs() < 1e-8);
        assert!((r.earth_bulge_m - 5.886_046_147).abs() < 1e-8);

        assert!(fresnel_zone(FresnelZoneInput {
            freq_ghz: 6.0,
            d1_km: 10.0,
            d2_km: 10.0,
            zone_n: 0,
            k_factor: 4.0 / 3.0,
        })
        .is_err());
    }

    #[test]
    fn solves_pulse_radar() {
        let r = pulse_radar(PulseRadarInput {
            freq_ghz: 10.0,
            prf_hz: 1000.0,
            pulse_width_us: 10.0,
            peak_power_w: 100_000.0,
        })
        .unwrap();
        assert!((r.wavelength_m - 0.029_979_246).abs() < 1e-8);
        assert_eq!(r.pri_us, 1000.0);
        assert!((r.unambiguous_range_km - 149.896_229).abs() < 1e-8);
        assert!((r.unambiguous_velocity_mps - 7.494_811_45).abs() < 1e-8);
        assert!((r.duty_cycle - 0.01).abs() < 1e-12);
        assert!((r.avg_power_w - 1000.0).abs() < 1e-8);

        assert!(pulse_radar(PulseRadarInput {
            freq_ghz: 10.0,
            prf_hz: 1000.0,
            pulse_width_us: 1001.0,
            peak_power_w: 100_000.0,
        })
        .is_err());
    }
}
