use crate::materials::MaterialKind;
use crate::propagation::*;

#[test]
fn test_rf_band_frequencies_and_wavelength() {
    let wifi = RfBand::Wifi24GHz;
    assert_eq!(wifi.frequency_hz(), 2.4e9);
    assert!((wifi.wavelength_m() - 0.125).abs() < 1e-3);

    let fpv = RfBand::Fpv58GHz;
    assert_eq!(fpv.frequency_hz(), 5.8e9);
    assert!(fpv.wavelength_m() < wifi.wavelength_m());
}

#[test]
fn test_friis_fspl_inverse_square_law() {
    let f = 2.4e9;
    let l_1m = fspl_db(1.0, f);
    let l_2m = fspl_db(2.0, f);
    let l_4m = fspl_db(4.0, f);

    assert!((l_2m - l_1m - 6.0206).abs() < 1e-2);
    assert!((l_4m - l_2m - 6.0206).abs() < 1e-2);
}

#[test]
fn test_knife_edge_diffraction_monotonic() {
    let loss_shadow = knife_edge_loss_db(1.0);
    let loss_los = knife_edge_loss_db(-0.5);
    assert!(loss_shadow > loss_los);
}

#[test]
fn test_multipath_rx_power() {
    let rx_dbm = compute_multipath_rx_dbm(20.0, 10.0, 12.0, MaterialKind::Concrete, 2.4e9);
    assert!(rx_dbm.is_finite());
    assert!(rx_dbm < 20.0);
}

#[test]
fn test_fspl_guards_and_non_negative() {
    assert_eq!(fspl_db(0.0, 2.4e9), 0.0);
    assert_eq!(fspl_db(-5.0, 2.4e9), 0.0);
    assert_eq!(fspl_db(f64::NAN, 2.4e9), 0.0);
    assert_eq!(fspl_db(1.0, 0.0), 0.0);
    assert_eq!(fspl_db(1.0, -100.0), 0.0);
    assert_eq!(fspl_db(1.0, f64::INFINITY), 0.0);
    // When distance is very small (near field < lambda/(4pi)), fspl clamped >= 0.0
    assert_eq!(fspl_db(0.001, 2.4e9), 0.0);
}

#[test]
fn test_knife_edge_itu_r_p526() {
    assert_eq!(knife_edge_loss_db(-1.0), 0.0);
    assert_eq!(knife_edge_loss_db(-0.78), 0.0);
    let l_mid = knife_edge_loss_db(0.0);
    assert!(l_mid > 0.0 && (l_mid - 6.0).abs() < 1.0);
    let l_shadow = knife_edge_loss_db(2.0);
    assert!(l_shadow > l_mid);
}

#[test]
fn test_multipath_phase_inversion_at_zero_path_diff() {
    // If refl_dist == direct_dist, direct and reflected waves travel same distance.
    // With phase inversion (reflection from denser medium / Metal, Gamma < 0, phi_refl = PI),
    // they destructively interfere!
    let rx_metal = compute_multipath_rx_dbm(20.0, 10.0, 10.0, MaterialKind::Metal, 2.4e9);
    let rx_direct_only = 20.0 - fspl_db(10.0, 2.4e9);
    assert!(
        rx_metal < rx_direct_only - 20.0,
        "Destructive interference must occur when path difference is 0 and reflection phase inverts: rx_metal={rx_metal}, rx_direct={rx_direct_only}"
    );
}

#[test]
fn test_link_budget_with_gains_loss_and_fade_margin() {
    let r = link_budget(LinkBudgetInput {
        freq_hz: 2.4e9,
        distance_m: 1_000.0,
        tx_power_dbm: 20.0,
        tx_gain_dbi: 6.0,
        rx_gain_dbi: 4.0,
        misc_loss_db: 2.0,
        rx_sensitivity_dbm: -90.0,
    })
    .unwrap();
    assert!((r.eirp_dbm - 26.0).abs() < 1e-6);
    assert!((r.fspl_db - 100.052).abs() < 0.05);
    assert!((r.total_loss_db - (r.fspl_db + 2.0)).abs() < 1e-6);
    assert!((r.rx_power_dbm - (30.0 - r.total_loss_db)).abs() < 1e-6);
    assert!((r.fade_margin_db - (r.rx_power_dbm + 90.0)).abs() < 1e-6);
    assert!(r.link_viable);
}

#[test]
fn test_link_budget_non_viable_and_error_guards() {
    let weak = link_budget(LinkBudgetInput {
        freq_hz: 5.8e9,
        distance_m: 50_000.0,
        tx_power_dbm: 10.0,
        tx_gain_dbi: -2.0,
        rx_gain_dbi: 0.0,
        misc_loss_db: 1.5,
        rx_sensitivity_dbm: -90.0,
    })
    .unwrap();
    assert!(!weak.link_viable);
    assert!(weak.fade_margin_db < 0.0);

    let err_freq = link_budget(LinkBudgetInput {
        freq_hz: 0.0,
        distance_m: 100.0,
        tx_power_dbm: 20.0,
        tx_gain_dbi: 0.0,
        rx_gain_dbi: 0.0,
        misc_loss_db: 0.0,
        rx_sensitivity_dbm: -90.0,
    })
    .unwrap_err();
    assert_eq!(err_freq, LinkBudgetError::InvalidFrequency);
    assert!(!err_freq.to_string().is_empty());
}

#[test]
fn test_link_budget_rejects_invalid_distance_loss_and_levels() {
    let base = LinkBudgetInput {
        freq_hz: 2.4e9,
        distance_m: 1_000.0,
        tx_power_dbm: 20.0,
        tx_gain_dbi: 0.0,
        rx_gain_dbi: 0.0,
        misc_loss_db: 0.0,
        rx_sensitivity_dbm: -90.0,
    };
    let mut d = base;
    d.distance_m = -10.0;
    assert_eq!(
        link_budget(d).unwrap_err(),
        LinkBudgetError::InvalidDistance
    );
    let mut loss = base;
    loss.misc_loss_db = -0.5;
    assert_eq!(
        link_budget(loss).unwrap_err(),
        LinkBudgetError::InvalidMiscLoss
    );
    let mut nan_tx = base;
    nan_tx.tx_power_dbm = f64::NAN;
    assert_eq!(
        link_budget(nan_tx).unwrap_err(),
        LinkBudgetError::NonFiniteLevel
    );
    let mut inf_sens = base;
    inf_sens.rx_sensitivity_dbm = f64::INFINITY;
    assert_eq!(
        link_budget(inf_sens).unwrap_err(),
        LinkBudgetError::NonFiniteLevel
    );
}

#[test]
fn test_two_ray_regimes_scaling_and_crossover_continuity() {
    let near = two_ray_path_loss(TwoRayInput {
        freq_ghz: 2.4,
        dist_km: 0.5,
        tx_height_m: 10.0,
        rx_height_m: 2.0,
        tx_dbm: 20.0,
    })
    .unwrap();
    assert!((near.crossover_dist_m - 2012.01).abs() < 0.1);
    assert!(!near.beyond_crossover);
    assert!((near.path_loss_db - near.fspl_db).abs() < 1e-9);
    assert!((near.rx_power_dbm - (20.0 - near.fspl_db)).abs() < 1e-9);

    let far = two_ray_path_loss(TwoRayInput {
        freq_ghz: 2.4,
        dist_km: 5.0,
        tx_height_m: 10.0,
        rx_height_m: 2.0,
        tx_dbm: 20.0,
    })
    .unwrap();
    assert!(far.beyond_crossover);
    assert!((far.path_loss_db - far.two_ray_loss_db).abs() < 1e-9);
    assert!(far.two_ray_loss_db > far.fspl_db);

    let doubled = two_ray_path_loss(TwoRayInput {
        freq_ghz: 2.4,
        dist_km: 10.0,
        tx_height_m: 10.0,
        rx_height_m: 2.0,
        tx_dbm: 20.0,
    })
    .unwrap();
    assert!((doubled.two_ray_loss_db - far.two_ray_loss_db - 12.0412).abs() < 1e-3);

    let at_dc = two_ray_path_loss(TwoRayInput {
        freq_ghz: 2.4,
        dist_km: near.crossover_dist_m / 1000.0,
        tx_height_m: 10.0,
        rx_height_m: 2.0,
        tx_dbm: 20.0,
    })
    .unwrap();
    assert!((at_dc.fspl_db - at_dc.two_ray_loss_db).abs() < 1e-6);
}

#[test]
fn test_two_ray_rejects_invalid_and_non_finite_inputs() {
    let mk = |f, d, th, rh, tx| TwoRayInput {
        freq_ghz: f,
        dist_km: d,
        tx_height_m: th,
        rx_height_m: rh,
        tx_dbm: tx,
    };
    let cases = [
        (mk(0.0, 1.0, 10.0, 2.0, 20.0), TwoRayError::InvalidFrequency),
        (
            mk(f64::NAN, 1.0, 10.0, 2.0, 20.0),
            TwoRayError::InvalidFrequency,
        ),
        (mk(2.4, -1.0, 10.0, 2.0, 20.0), TwoRayError::InvalidDistance),
        (
            mk(2.4, f64::INFINITY, 10.0, 2.0, 20.0),
            TwoRayError::InvalidDistance,
        ),
        (mk(2.4, 1.0, 0.0, 2.0, 20.0), TwoRayError::InvalidTxHeight),
        (
            mk(2.4, 1.0, f64::NAN, 2.0, 20.0),
            TwoRayError::InvalidTxHeight,
        ),
        (mk(2.4, 1.0, 10.0, -2.0, 20.0), TwoRayError::InvalidRxHeight),
        (
            mk(2.4, 1.0, 10.0, f64::NEG_INFINITY, 20.0),
            TwoRayError::InvalidRxHeight,
        ),
        (
            mk(2.4, 1.0, 10.0, 2.0, f64::NAN),
            TwoRayError::NonFinitePower,
        ),
    ];
    for (input, expected) in cases {
        let err = two_ray_path_loss(input).unwrap_err();
        assert_eq!(err, expected);
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn test_channel_capacity_thermal_noise_and_shannon_scaling() {
    let ref_1hz = channel_capacity(CapacityInput {
        bandwidth_hz: 1.0,
        rx_power_dbm: -173.975_186_5,
        noise_figure_db: 0.0,
        temp_k: 290.0,
    })
    .unwrap();
    assert!((ref_1hz.thermal_noise_dbm + 173.975_186_5).abs() < 1e-4);
    assert!((ref_1hz.total_noise_dbm - ref_1hz.thermal_noise_dbm).abs() < 1e-12);
    assert!(ref_1hz.snr_db.abs() < 1e-4);
    assert!((ref_1hz.snr_linear - 1.0).abs() < 1e-4);
    assert!((ref_1hz.capacity_bps - 1.0).abs() < 1e-4);

    let wide = channel_capacity(CapacityInput {
        bandwidth_hz: 1.0e6,
        rx_power_dbm: ref_1hz.thermal_noise_dbm + 60.0 + 5.0 + 10.0 * 3.0_f64.log10(),
        noise_figure_db: 5.0,
        temp_k: 290.0,
    })
    .unwrap();
    assert!((wide.thermal_noise_dbm - (ref_1hz.thermal_noise_dbm + 60.0)).abs() < 1e-9);
    assert!((wide.total_noise_dbm - (wide.thermal_noise_dbm + 5.0)).abs() < 1e-9);
    assert!((wide.snr_linear - 3.0).abs() < 1e-4);
    assert!((wide.capacity_bps - 2.0e6).abs() < 100.0);
    assert!((wide.capacity_mbps - 2.0).abs() < 1e-4);
}

#[test]
fn test_channel_capacity_rejects_invalid_and_non_finite_inputs() {
    let mk = |bw, rx, nf, temp| CapacityInput {
        bandwidth_hz: bw,
        rx_power_dbm: rx,
        noise_figure_db: nf,
        temp_k: temp,
    };
    let cases = [
        (mk(0.0, -80.0, 0.0, 290.0), CapacityError::InvalidBandwidth),
        (mk(-1e6, -80.0, 0.0, 290.0), CapacityError::InvalidBandwidth),
        (
            mk(f64::NAN, -80.0, 0.0, 290.0),
            CapacityError::InvalidBandwidth,
        ),
        (
            mk(f64::INFINITY, -80.0, 0.0, 290.0),
            CapacityError::InvalidBandwidth,
        ),
        (mk(1e6, -80.0, 0.0, 0.0), CapacityError::InvalidTemperature),
        (mk(1e6, -80.0, 0.0, -5.0), CapacityError::InvalidTemperature),
        (
            mk(1e6, -80.0, 0.0, f64::NAN),
            CapacityError::InvalidTemperature,
        ),
        (
            mk(1e6, -80.0, -0.1, 290.0),
            CapacityError::InvalidNoiseFigure,
        ),
        (
            mk(1e6, -80.0, f64::INFINITY, 290.0),
            CapacityError::InvalidNoiseFigure,
        ),
        (
            mk(1e6, f64::NAN, 0.0, 290.0),
            CapacityError::NonFiniteRxPower,
        ),
        (
            mk(1e6, f64::NEG_INFINITY, 0.0, 290.0),
            CapacityError::NonFiniteRxPower,
        ),
    ];
    for (input, expected) in cases {
        let err = channel_capacity(input).unwrap_err();
        assert_eq!(err, expected);
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn test_radar_range_equation_and_scaling() {
    let base = RadarInput {
        freq_ghz: 10.0,
        tx_dbm: 60.0,
        antenna_gain_dbi: 30.0,
        rcs_m2: 1.0,
        min_rx_dbm: -100.0,
    };
    let r = radar_range(base).unwrap();
    assert!((r.wavelength_m - 0.029_979_245_8).abs() < 1e-12);
    assert!((r.max_range_m - 8_203.571_232).abs() < 1e-4);
    assert!((r.max_range_km - r.max_range_m / 1000.0).abs() < 1e-12);

    let rcs_16x = radar_range(RadarInput {
        rcs_m2: 16.0,
        ..base
    })
    .unwrap();
    assert!((rcs_16x.max_range_m - 2.0 * r.max_range_m).abs() < 1e-9);

    let tx_16x = radar_range(RadarInput {
        tx_dbm: base.tx_dbm + 10.0 * 16.0_f64.log10(),
        ..base
    })
    .unwrap();
    assert!((tx_16x.max_range_m - 2.0 * r.max_range_m).abs() < 1e-9);

    let gain_4x = radar_range(RadarInput {
        antenna_gain_dbi: base.antenna_gain_dbi + 10.0 * 4.0_f64.log10(),
        ..base
    })
    .unwrap();
    assert!((gain_4x.max_range_m - 2.0 * r.max_range_m).abs() < 1e-9);

    let lossy = radar_range(RadarInput {
        freq_ghz: 20.0,
        tx_dbm: -10.0,
        antenna_gain_dbi: -3.0,
        ..base
    })
    .unwrap();
    assert!(lossy.max_range_m.is_finite() && lossy.max_range_m > 0.0);
    assert!((lossy.wavelength_m - 0.5 * r.wavelength_m).abs() < 1e-12);
}

#[test]
fn test_radar_range_rejects_invalid_and_non_finite_inputs() {
    let base = RadarInput {
        freq_ghz: 10.0,
        tx_dbm: 60.0,
        antenna_gain_dbi: 30.0,
        rcs_m2: 1.0,
        min_rx_dbm: -100.0,
    };
    let check = |mut i: RadarInput, set: fn(&mut RadarInput, f64), v: f64, exp: RadarError| {
        set(&mut i, v);
        let err = radar_range(i).unwrap_err();
        assert_eq!(err, exp);
        assert!(!err.to_string().is_empty());
    };
    for bad in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        check(
            base,
            |r, v| r.freq_ghz = v,
            bad,
            RadarError::InvalidFrequency,
        );
        check(base, |r, v| r.rcs_m2 = v, bad, RadarError::InvalidRcs);
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(base, |r, v| r.tx_dbm = v, bad, RadarError::NonFiniteTxPower);
        check(
            base,
            |r, v| r.antenna_gain_dbi = v,
            bad,
            RadarError::NonFiniteGain,
        );
        check(
            base,
            |r, v| r.min_rx_dbm = v,
            bad,
            RadarError::NonFiniteMinRxPower,
        );
    }
}

#[test]
fn test_array_beam_physics_scaling_and_null_safety() {
    let mk = |elements, spacing_lambda, steer_deg, eval_deg| BeamInput {
        elements,
        spacing_lambda,
        steer_deg,
        eval_deg,
    };
    let broad = array_beam(mk(8, 0.5, 0.0, 0.0)).unwrap();
    assert_eq!(broad.phase_shift_rad, 0.0);
    assert!((broad.array_factor - 1.0).abs() < 1e-12);
    assert!((broad.directivity_dbi - 10.0 * 8.0_f64.log10()).abs() < 1e-9);
    assert!((broad.gain_dbi - broad.directivity_dbi).abs() < 1e-9);
    assert!((broad.hpbw_deg - 12.716).abs() < 0.05);

    let steered = array_beam(mk(8, 0.5, 30.0, 12.5)).unwrap();
    let ref_af = crate::array::PhasedArray::new(8, 0.5, 30.0).array_factor(12.5);
    assert!((steered.array_factor - ref_af).abs() < 1e-12);
    assert!(steered.hpbw_deg > broad.hpbw_deg);

    let null_pt = array_beam(mk(8, 0.5, 0.0, (0.25_f64).asin().to_degrees())).unwrap();
    assert!(null_pt.array_factor < 1e-12 && null_pt.gain_dbi.is_finite());

    let iso = array_beam(mk(1, 0.5, 45.0, -90.0)).unwrap();
    assert!((iso.array_factor - 1.0).abs() < 1e-12 && iso.gain_dbi == 0.0);
    assert_eq!(iso.hpbw_deg, 360.0);

    let endfire = array_beam(mk(16, 0.5, 90.0, 90.0)).unwrap();
    assert!((endfire.gain_dbi - (broad.gain_dbi + 10.0 * 2.0_f64.log10())).abs() < 1e-9);
    assert!(endfire.hpbw_deg.is_finite() && endfire.hpbw_deg > 0.0 && endfire.hpbw_deg < 60.0);
}

#[test]
fn test_array_beam_rejects_invalid_and_out_of_range_inputs() {
    let base = BeamInput {
        elements: 8,
        spacing_lambda: 0.5,
        steer_deg: 0.0,
        eval_deg: 0.0,
    };
    let check = |mut i: BeamInput, set: fn(&mut BeamInput, f64), v: f64, exp: BeamError| {
        set(&mut i, v);
        let err = array_beam(i).unwrap_err();
        assert_eq!(err, exp);
        assert!(!err.to_string().is_empty());
    };
    let zero = BeamInput {
        elements: 0,
        ..base
    };
    assert_eq!(array_beam(zero).unwrap_err(), BeamError::InvalidElements);
    for bad in [0.0, -0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(
            base,
            |b, v| b.spacing_lambda = v,
            bad,
            BeamError::InvalidSpacing,
        );
    }
    for bad in [-90.001, 90.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(
            base,
            |b, v| b.steer_deg = v,
            bad,
            BeamError::InvalidSteerAngle,
        );
        check(
            base,
            |b, v| b.eval_deg = v,
            bad,
            BeamError::InvalidEvalAngle,
        );
    }
    assert!(array_beam(BeamInput {
        steer_deg: -90.0,
        eval_deg: 90.0,
        ..base
    })
    .is_ok());
}

#[test]
fn test_doppler_shift_physics_symmetry_and_zero_shift() {
    let mk = |velocity_mps, angle_deg| DopplerInput {
        freq_ghz: 2.4,
        velocity_mps,
        angle_deg,
    };
    let head_on = doppler_shift(mk(30.0, 0.0)).unwrap();
    let expected_fd = 30.0 * 2.4e9 / SPEED_OF_LIGHT;
    assert!((head_on.wavelength_m - SPEED_OF_LIGHT / 2.4e9).abs() < 1e-12);
    assert!((head_on.doppler_shift_hz - expected_fd).abs() < 1e-9);
    assert!((head_on.observed_freq_ghz - (2.4 + expected_fd / 1e9)).abs() < 1e-15);
    assert!((head_on.coherence_time_s.unwrap() - 0.423 / expected_fd).abs() < 1e-12);

    let oblique = doppler_shift(mk(30.0, 60.0)).unwrap();
    assert!((oblique.doppler_shift_hz - 0.5 * head_on.doppler_shift_hz).abs() < 1e-9);
    assert!(
        (oblique.coherence_time_s.unwrap() - 2.0 * head_on.coherence_time_s.unwrap()).abs() < 1e-9
    );

    for receding in [
        doppler_shift(mk(-30.0, 0.0)).unwrap(),
        doppler_shift(mk(30.0, 180.0)).unwrap(),
    ] {
        assert!((receding.doppler_shift_hz + head_on.doppler_shift_hz).abs() < 1e-9);
        assert!(receding.observed_freq_ghz < 2.4);
        assert!(
            (receding.coherence_time_s.unwrap() - head_on.coherence_time_s.unwrap()).abs() < 1e-12
        );
    }

    for zero in [mk(0.0, 0.0), mk(-0.0, 0.0), mk(30.0, 90.0), mk(30.0, 270.0)] {
        let r = doppler_shift(zero).unwrap();
        assert_eq!(r.doppler_shift_hz, 0.0);
        assert!(!r.doppler_shift_hz.is_sign_negative());
        assert_eq!(r.observed_freq_ghz, 2.4);
        assert!(r.coherence_time_s.is_none());
    }
}

#[test]
fn test_doppler_shift_rejects_invalid_and_non_finite_inputs() {
    let base = DopplerInput {
        freq_ghz: 2.4,
        velocity_mps: 30.0,
        angle_deg: 0.0,
    };
    type DopplerCase = (&'static [f64], fn(&mut DopplerInput, f64), DopplerError);
    let cases: &[DopplerCase] = &[
        (
            &[0.0, -2.4, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            |d, v| d.freq_ghz = v,
            DopplerError::InvalidFrequency,
        ),
        (
            &[
                SPEED_OF_LIGHT,
                -SPEED_OF_LIGHT,
                3e8,
                -3e8,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ],
            |d, v| d.velocity_mps = v,
            DopplerError::InvalidVelocity,
        ),
        (
            &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            |d, v| d.angle_deg = v,
            DopplerError::NonFiniteAngle,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = doppler_shift(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    let edge = DopplerInput {
        velocity_mps: SPEED_OF_LIGHT - 1.0,
        angle_deg: -45.0,
        ..base
    };
    assert!(doppler_shift(edge).is_ok());
}

#[test]
fn test_delay_spread_physics_invariance_and_zero_spread() {
    let mk = |delays_ns, powers_db| {
        delay_spread(DelaySpreadInput {
            delays_ns,
            powers_db,
        })
        .unwrap()
    };
    let eq = mk(&[0.0, 100.0], &[0.0, 0.0]);
    assert!((eq.mean_excess_delay_ns - 50.0).abs() < 1e-12);
    assert!((eq.rms_delay_spread_ns - 50.0).abs() < 1e-12);
    assert!((eq.coherence_bw_50_hz.unwrap() - 4.0e6).abs() < 1e-6);
    assert!((eq.coherence_bw_90_hz.unwrap() - 4.0e5).abs() < 1e-6);

    let asym = mk(&[0.0, 50.0, 150.0], &[0.0, -3.0, -10.0]);
    assert!((asym.mean_excess_delay_ns - 25.018_536_771).abs() < 1e-8);
    assert!((asym.rms_delay_spread_ns - 39.519_672_664).abs() < 1e-8);
    let bw50 = asym.coherence_bw_50_hz.unwrap();
    let bw90 = asym.coherence_bw_90_hz.unwrap();
    assert!((bw50 / bw90 - 10.0).abs() < 1e-12);

    for variant in [
        mk(&[0.0, 50.0, 150.0], &[-10000.0, -10003.0, -10010.0]),
        mk(&[150.0, 0.0, 50.0], &[-10.0, 0.0, -3.0]),
    ] {
        assert!((variant.mean_excess_delay_ns - asym.mean_excess_delay_ns).abs() < 1e-12);
        assert!((variant.rms_delay_spread_ns - asym.rms_delay_spread_ns).abs() < 1e-12);
    }

    let shifted = mk(&[1.0e6, 1.0e6 + 50.0, 1.0e6 + 150.0], &[0.0, -3.0, -10.0]);
    assert!((shifted.rms_delay_spread_ns - asym.rms_delay_spread_ns).abs() < 1e-9);

    for (d, p, exp_mean) in [
        (&[10.0][..], &[0.0][..], 10.0),
        (&[-0.0][..], &[-5.0][..], 0.0),
        (&[25.0, 25.0][..], &[0.0, -3.0][..], 25.0),
    ] {
        let zero = mk(d, p);
        assert!((zero.mean_excess_delay_ns - exp_mean).abs() < 1e-12);
        assert!(!zero.mean_excess_delay_ns.is_sign_negative());
        assert_eq!(zero.rms_delay_spread_ns, 0.0);
        assert!(zero.coherence_bw_50_hz.is_none() && zero.coherence_bw_90_hz.is_none());
    }
}

#[test]
fn test_delay_spread_rejects_empty_mismatched_and_invalid_inputs() {
    fn check(delays_ns: &[f64], powers_db: &[f64], exp: DelaySpreadError) {
        let err = delay_spread(DelaySpreadInput {
            delays_ns,
            powers_db,
        })
        .unwrap_err();
        assert_eq!(err, exp);
        assert!(!err.to_string().is_empty());
    }
    check(&[], &[], DelaySpreadError::EmptyTaps);
    for (d, p) in [
        (&[0.0][..], &[][..]),
        (&[][..], &[0.0][..]),
        (&[0.0, 10.0][..], &[0.0][..]),
    ] {
        check(d, p, DelaySpreadError::LengthMismatch);
    }
    for bad_d in [-0.001, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(&[0.0, bad_d], &[0.0, -3.0], DelaySpreadError::InvalidDelay);
    }
    for bad_p in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(
            &[0.0, 10.0],
            &[0.0, bad_p],
            DelaySpreadError::NonFinitePower,
        );
    }
}

#[test]
fn test_diffraction_loss_physics_symmetry_and_clearance() {
    let mk = |d1_km, d2_km, h| {
        diffraction_loss(DiffractionInput {
            freq_ghz: 2.4,
            d1_km,
            d2_km,
            obstacle_height_m: h,
        })
        .unwrap()
    };
    let grazing = mk(1.0, 1.0, -0.0);
    assert!((grazing.wavelength_m - SPEED_OF_LIGHT / 2.4e9).abs() < 1e-12);
    assert_eq!(grazing.fresnel_v, 0.0);
    assert!(!grazing.fresnel_v.is_sign_negative());
    assert!((grazing.loss_db - 6.032_852_209).abs() < 1e-8);

    let blocked = mk(1.0, 1.0, 5.0);
    assert!((blocked.fresnel_v - 0.894_736_737).abs() < 1e-8);
    assert!((blocked.loss_db - 13.228_131_476).abs() < 1e-8);

    let swap_a = mk(1.0, 3.0, 4.0);
    let swap_b = mk(3.0, 1.0, 4.0);
    assert!((swap_a.fresnel_v - swap_b.fresnel_v).abs() < 1e-12);
    assert!((swap_a.loss_db - swap_b.loss_db).abs() < 1e-12);

    let partial_clear = mk(1.0, 1.0, -2.0);
    assert!(partial_clear.fresnel_v > -0.78 && partial_clear.fresnel_v < 0.0);
    assert!(partial_clear.loss_db > 0.0 && partial_clear.loss_db < grazing.loss_db);

    let deep_clear = mk(1.0, 1.0, -5.0);
    assert!(deep_clear.fresnel_v <= -0.78);
    assert_eq!(deep_clear.loss_db, 0.0);
}

#[test]
fn test_diffraction_loss_rejects_invalid_and_non_finite_inputs() {
    let base = DiffractionInput {
        freq_ghz: 2.4,
        d1_km: 1.0,
        d2_km: 1.0,
        obstacle_height_m: 5.0,
    };
    type DiffCase = (
        &'static [f64],
        fn(&mut DiffractionInput, f64),
        DiffractionError,
    );
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[DiffCase] = &[
        (
            pos_bad,
            |d, v| d.freq_ghz = v,
            DiffractionError::InvalidFrequency,
        ),
        (pos_bad, |d, v| d.d1_km = v, DiffractionError::InvalidD1),
        (pos_bad, |d, v| d.d2_km = v, DiffractionError::InvalidD2),
        (
            &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            |d, v| d.obstacle_height_m = v,
            DiffractionError::NonFiniteHeight,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = diffraction_loss(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
}

#[test]
fn test_friis_cascade_physics_and_identities() {
    let mk = |gain_db, nf_db| CascadeStage { gain_db, nf_db };
    let chain = friis_cascade(&[mk(20.0, 1.0), mk(-3.0, 3.0), mk(10.0, 10.0)]).unwrap();
    let f_exp = 10.0_f64.powf(0.1) + (10.0_f64.powf(0.3) - 1.0) / 100.0 + 9.0 / 10.0_f64.powf(1.7);
    assert!((chain.total_gain_db - 27.0).abs() < 1e-12);
    assert!((chain.total_noise_factor - f_exp).abs() < 1e-12);
    assert!((chain.total_nf_db - 10.0 * f_exp.log10()).abs() < 1e-12);
    assert!((chain.equivalent_temp_k - 290.0 * (f_exp - 1.0)).abs() < 1e-10);

    let with_ideal_tail =
        friis_cascade(&[mk(20.0, 1.0), mk(-3.0, 3.0), mk(10.0, 10.0), mk(5.0, 0.0)]).unwrap();
    assert!((with_ideal_tail.total_gain_db - 32.0).abs() < 1e-12);
    assert!((with_ideal_tail.total_noise_factor - chain.total_noise_factor).abs() < 1e-12);

    let atten_first = friis_cascade(&[mk(-3.0, 3.0), mk(20.0, 1.0)]).unwrap();
    assert!((atten_first.total_nf_db - 4.0).abs() < 1e-12);

    let lna_first = friis_cascade(&[mk(20.0, 1.0), mk(10.0, 10.0)]).unwrap();
    let mixer_first = friis_cascade(&[mk(10.0, 10.0), mk(20.0, 1.0)]).unwrap();
    assert!((lna_first.total_gain_db - mixer_first.total_gain_db).abs() < 1e-12);
    assert!(lna_first.total_nf_db < mixer_first.total_nf_db);

    let ideal = friis_cascade(&[mk(-0.0, -0.0)]).unwrap();
    assert_eq!(ideal.total_gain_db, 0.0);
    assert_eq!(ideal.total_noise_factor, 1.0);
    assert_eq!(ideal.total_nf_db, 0.0);
    assert_eq!(ideal.equivalent_temp_k, 0.0);
    assert!(!ideal.total_gain_db.is_sign_negative() && !ideal.total_nf_db.is_sign_negative());
}

#[test]
fn test_friis_cascade_rejects_empty_and_invalid_stages() {
    let check = |stages: &[CascadeStage], exp: CascadeError| {
        let err = friis_cascade(stages).unwrap_err();
        assert_eq!(err, exp);
        assert!(!err.to_string().is_empty());
    };
    let ok_stage = CascadeStage {
        gain_db: 15.0,
        nf_db: 1.5,
    };
    check(&[], CascadeError::EmptyStages);

    for bad_gain in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = CascadeStage {
            gain_db: bad_gain,
            nf_db: 1.0,
        };
        check(&[bad], CascadeError::NonFiniteGain);
        check(&[ok_stage, bad], CascadeError::NonFiniteGain);
    }
    for bad_nf in [-0.001, -3.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = CascadeStage {
            gain_db: 10.0,
            nf_db: bad_nf,
        };
        check(&[bad], CascadeError::InvalidNoiseFigure);
        check(&[ok_stage, bad], CascadeError::InvalidNoiseFigure);
    }
    assert!(friis_cascade(&[CascadeStage {
        gain_db: -10.0,
        nf_db: 0.0,
    }])
    .is_ok());
}

#[test]
fn test_polarization_loss_physics_and_identities() {
    let mk = |tilt_deg| polarization_loss(PolarizationInput { tilt_deg }).unwrap();

    for aligned in [0.0, -0.0, 180.0, -180.0, 360.0] {
        let r = mk(aligned);
        assert!((r.plf - 1.0).abs() < 1e-12);
        let loss = r.loss_db.unwrap();
        assert_eq!(loss, 0.0);
        assert!(!loss.is_sign_negative());
    }

    let deg30 = mk(30.0);
    assert!((deg30.plf - 0.75).abs() < 1e-12);
    assert!((deg30.loss_db.unwrap() + 10.0 * 0.75_f64.log10()).abs() < 1e-12);

    let deg45 = mk(45.0);
    let neg45 = mk(-45.0);
    assert!((deg45.plf - 0.5).abs() < 1e-12);
    assert!((deg45.loss_db.unwrap() - 10.0 * 2.0_f64.log10()).abs() < 1e-12);
    assert!((deg45.plf - neg45.plf).abs() < 1e-12);

    let deg60 = mk(60.0);
    assert!((deg60.plf - 0.25).abs() < 1e-12);
    assert!((deg60.loss_db.unwrap() - 20.0 * 2.0_f64.log10()).abs() < 1e-12);

    let near_ortho = mk(89.9);
    assert!(near_ortho.plf > 0.0 && near_ortho.plf < 1e-5);
    assert!(near_ortho.loss_db.unwrap() > 50.0);

    for ortho in [90.0, -90.0, 270.0, 450.0] {
        let r = mk(ortho);
        assert_eq!(r.plf, 0.0);
        assert!(!r.plf.is_sign_negative());
        assert!(r.loss_db.is_none());
    }
}

#[test]
fn test_polarization_loss_rejects_non_finite_tilt() {
    for bad_tilt in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = polarization_loss(PolarizationInput { tilt_deg: bad_tilt }).unwrap_err();
        assert_eq!(err, PolarizationError::NonFiniteTiltAngle);
        assert!(!err.to_string().is_empty());
    }
    let finite_bounds = polarization_loss(PolarizationInput { tilt_deg: -720.0 }).unwrap();
    assert!((0.0..=1.0).contains(&finite_bounds.plf));
}

#[test]
fn test_skin_depth_physics_and_scaling() {
    use crate::materials::MU_0;
    let mk = |freq_ghz, conductivity_s_m, rel_permeability| {
        skin_depth(SkinDepthInput {
            freq_ghz,
            conductivity_s_m,
            rel_permeability,
        })
        .unwrap()
    };

    let cu_1g = mk(1.0, 5.96e7, 1.0);
    let exp_delta = 1.0 / (std::f64::consts::PI * 1.0e9 * MU_0 * 5.96e7).sqrt();
    assert!((cu_1g.skin_depth_m - exp_delta).abs() < 1e-18);
    assert!((cu_1g.skin_depth_um - cu_1g.skin_depth_m * 1e6).abs() < 1e-12);
    assert!((cu_1g.skin_depth_um - 2.061_564_854).abs() < 1e-8);
    assert!((cu_1g.surface_resistance_ohm - 0.008_138_732).abs() < 1e-8);

    let cu_4g = mk(4.0, 5.96e7, 1.0);
    assert!((cu_4g.skin_depth_m * 2.0 - cu_1g.skin_depth_m).abs() < 1e-15);
    assert!((cu_4g.surface_resistance_ohm - 2.0 * cu_1g.surface_resistance_ohm).abs() < 1e-12);

    let steel = mk(1.0, 1.0e7, 100.0);
    assert!((steel.skin_depth_um - 0.503_292_121).abs() < 1e-8);
    assert!((steel.surface_resistance_ohm - 0.198_691_765).abs() < 1e-8);

    let high_sigma = mk(1.0, 4.0e7, 1.0);
    let low_sigma = mk(1.0, 1.0e7, 1.0);
    assert!((high_sigma.skin_depth_m * 2.0 - low_sigma.skin_depth_m).abs() < 1e-15);
    assert!(
        (high_sigma.surface_resistance_ohm * 2.0 - low_sigma.surface_resistance_ohm).abs() < 1e-12
    );
}

#[test]
fn test_skin_depth_rejects_non_positive_and_non_finite_inputs() {
    let base = SkinDepthInput {
        freq_ghz: 2.4,
        conductivity_s_m: 5.96e7,
        rel_permeability: 1.0,
    };
    type SkinCase = (fn(&mut SkinDepthInput, f64), SkinDepthError);
    let cases: &[SkinCase] = &[
        (|s, v| s.freq_ghz = v, SkinDepthError::InvalidFrequency),
        (
            |s, v| s.conductivity_s_m = v,
            SkinDepthError::InvalidConductivity,
        ),
        (
            |s, v| s.rel_permeability = v,
            SkinDepthError::InvalidPermeability,
        ),
    ];
    for (set, exp) in cases {
        for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut input = base;
            set(&mut input, bad);
            let err = skin_depth(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
}

#[test]
fn test_vswr_mismatch_physics_and_identities() {
    let matched = vswr_mismatch(VswrInput { vswr: 1.0 }).unwrap();
    assert_eq!(matched.reflection_coeff, 0.0);
    assert_eq!(matched.reflected_power_ratio, 0.0);
    assert_eq!(matched.transmitted_power_ratio, 1.0);
    assert!(matched.return_loss_db.is_none());
    assert_eq!(matched.mismatch_loss_db, 0.0);
    assert!(!matched.mismatch_loss_db.is_sign_negative());

    let s15 = vswr_mismatch(VswrInput { vswr: 1.5 }).unwrap();
    assert!((s15.reflection_coeff - 0.2).abs() < 1e-12);
    assert!((s15.reflected_power_ratio - 0.04).abs() < 1e-12);
    assert!((s15.transmitted_power_ratio - 0.96).abs() < 1e-12);
    assert!((s15.return_loss_db.unwrap() + 20.0 * 0.2_f64.log10()).abs() < 1e-12);
    assert!((s15.mismatch_loss_db + 10.0 * 0.96_f64.log10()).abs() < 1e-12);

    let s30 = vswr_mismatch(VswrInput { vswr: 3.0 }).unwrap();
    assert!((s30.reflection_coeff - 0.5).abs() < 1e-12);
    assert!((s30.reflected_power_ratio - 0.25).abs() < 1e-12);
    assert!((s30.transmitted_power_ratio - 0.75).abs() < 1e-12);
    assert!((s30.return_loss_db.unwrap() - 20.0 * 2.0_f64.log10()).abs() < 1e-12);
    assert!((s30.mismatch_loss_db + 10.0 * 0.75_f64.log10()).abs() < 1e-12);
    assert!(s30.return_loss_db.unwrap() < s15.return_loss_db.unwrap());
    assert!(s30.mismatch_loss_db > s15.mismatch_loss_db);

    let extreme = vswr_mismatch(VswrInput { vswr: 1.0e10 }).unwrap();
    assert!((extreme.transmitted_power_ratio - 4.0e-10).abs() < 1e-18);
    assert!(extreme.mismatch_loss_db.is_finite());
    assert!((extreme.reflected_power_ratio + extreme.transmitted_power_ratio - 1.0).abs() < 1e-12);
}

#[test]
fn test_vswr_mismatch_rejects_below_unity_and_non_finite_inputs() {
    for bad in [
        0.999_999,
        0.5,
        0.0,
        -0.0,
        -1.5,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let err = vswr_mismatch(VswrInput { vswr: bad }).unwrap_err();
        assert_eq!(err, VswrError::InvalidVswr);
        assert!(!err.to_string().is_empty());
    }
    assert!(vswr_mismatch(VswrInput { vswr: f64::MAX })
        .unwrap()
        .mismatch_loss_db
        .is_finite());
}

#[test]
fn test_rain_attenuation_physics_and_itu_bands() {
    let mk = |freq_ghz, rain_rate_mm_hr, dist_km| {
        rain_attenuation(RainInput {
            freq_ghz,
            rain_rate_mm_hr,
            dist_km,
        })
        .unwrap()
    };

    let clear = mk(28.0, -0.0, 5.0);
    assert_eq!(clear.specific_attenuation_db_per_km, 0.0);
    assert_eq!(clear.total_loss_db, 0.0);
    assert!(!clear.specific_attenuation_db_per_km.is_sign_negative());
    assert!(!clear.total_loss_db.is_sign_negative());

    let l_1g = mk(1.0, 25.0, 1.0);
    assert!((l_1g.k - 2.589_271e-5).abs() < 1e-10);
    assert!((l_1g.alpha - 0.9691).abs() < 1e-4);

    let sub = mk(0.5, 25.0, 1.0);
    assert!((sub.k - 0.25 * l_1g.k).abs() < 1e-12);
    assert!(sub.specific_attenuation_db_per_km < l_1g.specific_attenuation_db_per_km);

    let x_band = mk(10.0, 25.0, 4.0);
    assert!((x_band.k - 0.012_167).abs() < 1e-6);
    assert!((x_band.alpha - 1.2571).abs() < 1e-4);
    assert!((x_band.specific_attenuation_db_per_km - 0.6959).abs() < 1e-3);
    assert!((x_band.total_loss_db - 4.0 * x_band.specific_attenuation_db_per_km).abs() < 1e-12);

    let ka = mk(28.0, 25.0, 2.5);
    assert!((ka.k - 0.205_091).abs() < 1e-6);
    assert!((ka.alpha - 0.9679).abs() < 1e-4);
    assert!((ka.specific_attenuation_db_per_km - 4.6236).abs() < 1e-3);
    assert!((ka.total_loss_db - 2.5 * ka.specific_attenuation_db_per_km).abs() < 1e-12);

    let v_band = mk(60.0, 25.0, 1.0);
    let w_band = mk(100.0, 25.0, 1.0);
    assert!((v_band.k - 0.860_613).abs() < 1e-6 && (v_band.alpha - 0.7656).abs() < 1e-4);
    assert!((w_band.k - 1.367_108).abs() < 1e-6 && (w_band.alpha - 0.6815).abs() < 1e-4);
    assert!(x_band.specific_attenuation_db_per_km < ka.specific_attenuation_db_per_km);
    assert!(ka.specific_attenuation_db_per_km < v_band.specific_attenuation_db_per_km);
    assert!(v_band.specific_attenuation_db_per_km < w_band.specific_attenuation_db_per_km);
}

#[test]
fn test_rain_attenuation_rejects_invalid_and_non_finite_inputs() {
    let base = RainInput {
        freq_ghz: 28.0,
        rain_rate_mm_hr: 25.0,
        dist_km: 2.0,
    };
    type RainCase = (&'static [f64], fn(&mut RainInput, f64), RainError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let non_neg_bad = &[-0.001, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[RainCase] = &[
        (pos_bad, |r, v| r.freq_ghz = v, RainError::InvalidFrequency),
        (
            non_neg_bad,
            |r, v| r.rain_rate_mm_hr = v,
            RainError::InvalidRainRate,
        ),
        (pos_bad, |r, v| r.dist_km = v, RainError::InvalidDistance),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = rain_attenuation(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(rain_attenuation(RainInput {
        rain_rate_mm_hr: 0.0,
        ..base
    })
    .is_ok());
}

#[test]
fn test_gas_attenuation_physics_and_resonance_bands() {
    let mk = |freq_ghz, dist_km, water_vapor_g_m3| {
        gas_attenuation(GasInput {
            freq_ghz,
            dist_km,
            water_vapor_g_m3,
        })
        .unwrap()
    };

    let dry = mk(22.235, 3.0, -0.0);
    assert_eq!(dry.water_vapor_db_per_km, 0.0);
    assert!(!dry.water_vapor_db_per_km.is_sign_negative());
    assert!((dry.specific_db_per_km - dry.oxygen_db_per_km).abs() < 1e-12);
    assert!((dry.total_loss_db - 3.0 * dry.specific_db_per_km).abs() < 1e-12);

    let x_band = mk(10.0, 1.0, 7.5);
    let h2o_peak = mk(22.235, 2.0, 7.5);
    let ka_win = mk(35.0, 1.0, 7.5);
    assert!((h2o_peak.water_vapor_db_per_km - 0.178_881).abs() < 1e-5);
    assert!(h2o_peak.water_vapor_db_per_km > x_band.water_vapor_db_per_km);
    assert!(h2o_peak.water_vapor_db_per_km > ka_win.water_vapor_db_per_km);
    assert!((h2o_peak.total_loss_db - 2.0 * h2o_peak.specific_db_per_km).abs() < 1e-12);

    let humid = mk(22.235, 1.0, 15.0);
    assert!((humid.oxygen_db_per_km - h2o_peak.oxygen_db_per_km).abs() < 1e-12);
    assert!(humid.water_vapor_db_per_km > h2o_peak.water_vapor_db_per_km);

    let o2_54 = mk(54.0, 1.0, 7.5);
    let o2_60 = mk(60.0, 2.0, 7.5);
    let o2_62 = mk(62.0, 1.0, 7.5);
    let o2_66 = mk(66.0, 1.0, 7.5);
    let o2_119 = mk(118.75, 1.0, 7.5);
    let wv_183 = mk(183.31, 1.0, 7.5);
    assert!((o2_60.oxygen_db_per_km - 15.0).abs() < 1e-9);
    assert!(o2_60.oxygen_db_per_km > o2_54.oxygen_db_per_km);
    assert!(o2_60.oxygen_db_per_km > o2_62.oxygen_db_per_km);
    assert!(o2_62.oxygen_db_per_km > o2_66.oxygen_db_per_km);
    assert!((o2_119.oxygen_db_per_km - 1.378_992).abs() < 1e-5);
    assert!((wv_183.water_vapor_db_per_km - 28.681_136).abs() < 1e-4);
}

#[test]
fn test_gas_attenuation_rejects_invalid_and_non_finite_inputs() {
    let base = GasInput {
        freq_ghz: 60.0,
        dist_km: 1.5,
        water_vapor_g_m3: 7.5,
    };
    type GasCase = (&'static [f64], fn(&mut GasInput, f64), GasError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let non_neg_bad = &[-0.001, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[GasCase] = &[
        (pos_bad, |g, v| g.freq_ghz = v, GasError::InvalidFrequency),
        (pos_bad, |g, v| g.dist_km = v, GasError::InvalidDistance),
        (
            non_neg_bad,
            |g, v| g.water_vapor_g_m3 = v,
            GasError::InvalidWaterVapor,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = gas_attenuation(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    let high = gas_attenuation(GasInput {
        freq_ghz: 380.0,
        ..base
    })
    .unwrap();
    assert!(high.specific_db_per_km.is_finite() && high.total_loss_db.is_finite());
}

#[test]
fn test_slant_range_geometry_and_horizon() {
    let mk = |altitude_km, ground_range_km| {
        slant_range(SlantInput {
            altitude_km,
            ground_range_km,
        })
        .unwrap()
    };

    let zenith = mk(550.0, -0.0);
    assert_eq!(zenith.slant_range_km, 550.0);
    assert_eq!(zenith.elevation_deg, 90.0);
    assert!((zenith.round_trip_delay_ms - 3.669_205_047).abs() < 1e-8);
    assert!(zenith.above_horizon);

    let leo = mk(550.0, 1000.0);
    assert!((leo.slant_range_km - 1_177.539_893_116).abs() < 1e-9);
    assert!((leo.elevation_deg - 23.254_899_262).abs() < 1e-9);
    assert!((leo.round_trip_delay_ms - 7.855_700_580).abs() < 1e-9);
    assert!(leo.above_horizon);

    let air_vis = mk(10.0, 100.0);
    assert!((air_vis.slant_range_km - 100.575_794_780).abs() < 1e-9);
    assert!((air_vis.elevation_deg - 5.256_367_326).abs() < 1e-9);
    assert!(air_vis.above_horizon);

    let d_hor = EARTH_RADIUS_KM * (EARTH_RADIUS_KM / (EARTH_RADIUS_KM + 10.0)).acos();
    let hor = mk(10.0, d_hor);
    assert!((hor.slant_range_km - (10.0_f64 * (2.0 * EARTH_RADIUS_KM + 10.0)).sqrt()).abs() < 1e-9);
    assert!(hor.elevation_deg.abs() < 1e-12);
    assert!(mk(10.0, d_hor - 0.01).above_horizon);
    assert!(!mk(10.0, d_hor + 0.01).above_horizon);

    let air_occ = mk(10.0, 500.0);
    assert!((air_occ.slant_range_km - 500.363_778_904).abs() < 1e-9);
    assert!((air_occ.elevation_deg + 1.104_026_959).abs() < 1e-9);
    assert!(!air_occ.above_horizon);

    let antipode = mk(550.0, std::f64::consts::PI * EARTH_RADIUS_KM);
    assert!((antipode.slant_range_km - 13_292.0).abs() < 1e-9);
    assert!((antipode.elevation_deg + 90.0).abs() < 1e-9);
    assert!(!antipode.above_horizon);
}

#[test]
fn test_slant_range_rejects_invalid_and_non_finite_inputs() {
    let base = SlantInput {
        altitude_km: 550.0,
        ground_range_km: 100.0,
    };
    type SlantCase = (&'static [f64], fn(&mut SlantInput, f64), SlantError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let non_neg_bad = &[-0.001, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[SlantCase] = &[
        (
            pos_bad,
            |s, v| s.altitude_km = v,
            SlantError::InvalidAltitude,
        ),
        (
            non_neg_bad,
            |s, v| s.ground_range_km = v,
            SlantError::InvalidGroundRange,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = slant_range(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    let geo = slant_range(SlantInput {
        altitude_km: 35_786.0,
        ground_range_km: 0.0,
    })
    .unwrap();
    assert!((geo.round_trip_delay_ms - 238.738_494_215).abs() < 1e-7);
    assert!(geo.above_horizon);
}

#[test]
fn test_effective_aperture_physics_and_scaling() {
    let mk = |freq_ghz, gain_dbi| effective_aperture(ApertureInput { freq_ghz, gain_dbi }).unwrap();

    let iso_1g = mk(1.0, -0.0);
    assert!((iso_1g.wavelength_m - 0.299_792_458).abs() < 1e-12);
    assert_eq!(iso_1g.gain_linear, 1.0);
    assert!((iso_1g.effective_area_m2 - 0.007_152_066_466).abs() < 1e-11);
    assert!((iso_1g.equivalent_diameter_m - 0.095_426_903_185).abs() < 1e-11);

    let iso_2g = mk(2.0, 0.0);
    assert!((iso_2g.effective_area_m2 - 0.25 * iso_1g.effective_area_m2).abs() < 1e-12);
    assert!((iso_2g.equivalent_diameter_m - 0.5 * iso_1g.equivalent_diameter_m).abs() < 1e-12);

    let dish = mk(10.0, 30.0);
    assert!((dish.wavelength_m - 0.029_979_245_8).abs() < 1e-12);
    assert!((dish.gain_linear - 1_000.0).abs() < 1e-9);
    assert!((dish.effective_area_m2 - 0.071_520_664_663).abs() < 1e-11);
    assert!((dish.equivalent_diameter_m - 0.301_766_364_120).abs() < 1e-11);
    let area_from_diam = std::f64::consts::PI * (0.5 * dish.equivalent_diameter_m).powi(2);
    assert!((area_from_diam - dish.effective_area_m2).abs() < 1e-14);

    let lossy = mk(2.4, -3.0);
    assert!((lossy.gain_linear - 0.501_187_233_627).abs() < 1e-11);
    assert!((lossy.effective_area_m2 - 0.000_622_313_265).abs() < 1e-11);
    assert!((lossy.equivalent_diameter_m - 0.028_148_780_761).abs() < 1e-11);
}

#[test]
fn test_effective_aperture_rejects_invalid_and_non_finite_inputs() {
    let base = ApertureInput {
        freq_ghz: 10.0,
        gain_dbi: 20.0,
    };
    type ApertureCase = (&'static [f64], fn(&mut ApertureInput, f64), ApertureError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let finite_bad = &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[ApertureCase] = &[
        (
            pos_bad,
            |a, v| a.freq_ghz = v,
            ApertureError::InvalidFrequency,
        ),
        (
            finite_bad,
            |a, v| a.gain_dbi = v,
            ApertureError::NonFiniteGain,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = effective_aperture(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(effective_aperture(ApertureInput {
        gain_dbi: -10.0,
        ..base
    })
    .is_ok());
}

#[test]
fn test_dish_gain_physics_and_scaling() {
    let mk = |diameter_m, freq_ghz, efficiency| {
        dish_gain(DishInput {
            diameter_m,
            freq_ghz,
            efficiency,
        })
        .unwrap()
    };

    let d1 = mk(1.0, 10.0, 0.55);
    assert!((d1.wavelength_m - 0.029_979_245_8).abs() < 1e-12);
    assert!((d1.gain_linear - 6_039.778_739_555).abs() < 1e-6);
    assert!((d1.gain_dbi - 37.810_210_290).abs() < 1e-8);
    assert!((d1.beamwidth_3db_deg - 2.098_547_206).abs() < 1e-9);

    let d2 = mk(2.0, 10.0, 0.55);
    assert!((d2.gain_linear - 4.0 * d1.gain_linear).abs() < 1e-9);
    assert!((d2.gain_dbi - d1.gain_dbi - 6.020_599_913).abs() < 1e-8);
    assert!((d2.beamwidth_3db_deg - 0.5 * d1.beamwidth_3db_deg).abs() < 1e-12);

    let f20 = mk(1.0, 20.0, 0.55);
    assert!((f20.gain_linear - 4.0 * d1.gain_linear).abs() < 1e-9);
    assert!((f20.beamwidth_3db_deg - 0.5 * d1.beamwidth_3db_deg).abs() < 1e-12);

    let ideal = mk(1.0, 10.0, 1.0);
    assert!((ideal.gain_linear - d1.gain_linear / 0.55).abs() < 1e-9);
    assert_eq!(ideal.beamwidth_3db_deg, d1.beamwidth_3db_deg);
    let ap = effective_aperture(ApertureInput {
        freq_ghz: 10.0,
        gain_dbi: ideal.gain_dbi,
    })
    .unwrap();
    assert!((ap.equivalent_diameter_m - 1.0).abs() < 1e-12);
}

#[test]
fn test_dish_gain_rejects_invalid_and_non_finite_inputs() {
    let base = DishInput {
        diameter_m: 1.0,
        freq_ghz: 10.0,
        efficiency: 0.55,
    };
    type DishCase = (&'static [f64], fn(&mut DishInput, f64), DishError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let eff_bad = &[
        0.0,
        -0.0,
        -0.1,
        1.0001,
        1.5,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let cases: &[DishCase] = &[
        (pos_bad, |d, v| d.diameter_m = v, DishError::InvalidDiameter),
        (pos_bad, |d, v| d.freq_ghz = v, DishError::InvalidFrequency),
        (
            eff_bad,
            |d, v| d.efficiency = v,
            DishError::InvalidEfficiency,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = dish_gain(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(dish_gain(DishInput {
        efficiency: 1.0,
        ..base
    })
    .is_ok());
}

#[test]
fn test_radio_horizon_physics_and_refraction() {
    let mk = |tx_height_m, rx_height_m, k_factor| {
        radio_horizon(HorizonInput {
            tx_height_m,
            rx_height_m,
            k_factor,
        })
        .unwrap()
    };

    let ground = mk(-0.0, 0.0, 4.0 / 3.0);
    assert_eq!(ground.tx_horizon_km, 0.0);
    assert_eq!(ground.rx_horizon_km, 0.0);
    assert_eq!(ground.max_los_km, 0.0);
    assert!(!ground.tx_horizon_km.is_sign_negative());

    let std = mk(30.0, 2.0, 4.0 / 3.0);
    assert!((std.effective_radius_km - EARTH_RADIUS_KM * (4.0 / 3.0)).abs() < 1e-12);
    assert!((std.tx_horizon_km - 22.576_113_483).abs() < 1e-8);
    assert!((std.rx_horizon_km - 5.829_122_633).abs() < 1e-8);
    assert!((std.max_los_km - 28.405_236_116).abs() < 1e-8);

    let swapped = mk(2.0, 30.0, 4.0 / 3.0);
    assert_eq!(swapped.tx_horizon_km, std.rx_horizon_km);
    assert_eq!(swapped.rx_horizon_km, std.tx_horizon_km);
    assert!((swapped.max_los_km - std.max_los_km).abs() < 1e-12);

    let geom = mk(30.0, 2.0, 1.0);
    let super_ref = mk(30.0, 2.0, 2.0);
    assert_eq!(geom.effective_radius_km, EARTH_RADIUS_KM);
    assert!(geom.max_los_km < std.max_los_km && std.max_los_km < super_ref.max_los_km);

    let d_hor = EARTH_RADIUS_KM * (EARTH_RADIUS_KM / (EARTH_RADIUS_KM + 10.0)).acos();
    let sl = slant_range(SlantInput {
        altitude_km: 10.0,
        ground_range_km: d_hor,
    })
    .unwrap();
    let air = mk(10_000.0, 0.0, 1.0);
    assert!((air.tx_horizon_km - sl.slant_range_km).abs() < 1e-9);
}

#[test]
fn test_radio_horizon_rejects_invalid_and_non_finite_inputs() {
    let base = HorizonInput {
        tx_height_m: 30.0,
        rx_height_m: 2.0,
        k_factor: 4.0 / 3.0,
    };
    type HorizonCase = (&'static [f64], fn(&mut HorizonInput, f64), HorizonError);
    let non_neg_bad = &[-1.0e-6, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[HorizonCase] = &[
        (
            non_neg_bad,
            |h, v| h.tx_height_m = v,
            HorizonError::InvalidTxHeight,
        ),
        (
            non_neg_bad,
            |h, v| h.rx_height_m = v,
            HorizonError::InvalidRxHeight,
        ),
        (pos_bad, |h, v| h.k_factor = v, HorizonError::InvalidKFactor),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = radio_horizon(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(radio_horizon(HorizonInput {
        tx_height_m: 0.0,
        rx_height_m: 0.0,
        k_factor: 1.0e-3,
    })
    .is_ok());
}

#[test]
fn test_eirp_power_physics_and_dipole_conversion() {
    let mk = |tx_dbm, loss_db, gain_dbi| {
        eirp_power(EirpInput {
            tx_dbm,
            loss_db,
            gain_dbi,
        })
        .unwrap()
    };

    let milliwatt = mk(-0.0, 0.0, 0.0);
    assert_eq!(milliwatt.eirp_dbm, 0.0);
    assert!(!milliwatt.eirp_dbm.is_sign_negative());
    assert!((milliwatt.eirp_watts - 1.0e-3).abs() < 1e-15);
    assert!((milliwatt.erp_dbm + 2.15).abs() < 1e-12);

    let one_watt = mk(20.0, 2.0, 12.0);
    assert!((one_watt.eirp_dbm - 30.0).abs() < 1e-12);
    assert!((one_watt.eirp_watts - 1.0).abs() < 1e-12);
    assert!((one_watt.erp_dbm - 27.85).abs() < 1e-12);

    let ten_watts = mk(30.0, 2.0, 12.0);
    assert!((ten_watts.eirp_dbm - 40.0).abs() < 1e-12);
    assert!((ten_watts.eirp_watts - 10.0 * one_watt.eirp_watts).abs() < 1e-12);

    let dipole = mk(2.15, 0.0, 0.0);
    assert_eq!(dipole.erp_dbm, 0.0);
    assert!(!dipole.erp_dbm.is_sign_negative());

    let low = mk(-10.0, 3.0, 2.5);
    assert!((low.eirp_dbm + 10.5).abs() < 1e-12);
    assert!((low.eirp_watts - 10.0_f64.powf(-4.05)).abs() < 1e-16);
    assert!((low.erp_dbm + 12.65).abs() < 1e-12);
}

#[test]
fn test_eirp_power_rejects_invalid_and_non_finite_inputs() {
    let base = EirpInput {
        tx_dbm: 20.0,
        loss_db: 1.5,
        gain_dbi: 6.0,
    };
    type EirpCase = (&'static [f64], fn(&mut EirpInput, f64), EirpError);
    let finite_bad = &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let loss_bad = &[-1.0e-6, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[EirpCase] = &[
        (finite_bad, |e, v| e.tx_dbm = v, EirpError::NonFiniteTxPower),
        (loss_bad, |e, v| e.loss_db = v, EirpError::InvalidLoss),
        (finite_bad, |e, v| e.gain_dbi = v, EirpError::NonFiniteGain),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = eirp_power(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(eirp_power(EirpInput {
        tx_dbm: -40.0,
        loss_db: -0.0,
        gain_dbi: -3.0,
    })
    .is_ok());
}

#[test]
fn test_band_info_physics_and_standard_bands() {
    let f1 = band_info(BandInput { freq_ghz: 1.0 }).unwrap();
    assert!((f1.wavelength_m - SPEED_OF_LIGHT * 1.0e-9).abs() < 1e-12);
    assert!((f1.period_ns - 1.0).abs() < 1e-12);

    let cases = [
        (0.014, "HF", "HF"),
        (0.144, "VHF", "VHF"),
        (0.9, "UHF", "UHF"),
        (1.5, "L", "UHF"),
        (2.4, "S", "UHF"),
        (5.8, "C", "SHF"),
        (10.0, "X", "SHF"),
        (14.0, "Ku", "SHF"),
        (24.0, "K", "SHF"),
        (28.0, "Ka", "SHF"),
        (60.0, "V", "EHF"),
        (77.0, "W", "EHF"),
        (140.0, "mm", "EHF"),
    ];
    for (freq_ghz, exp_ieee, exp_itu) in cases {
        let r = band_info(BandInput { freq_ghz }).unwrap();
        assert_eq!(r.ieee_band, exp_ieee);
        assert_eq!(r.itu_band, exp_itu);
        assert!((r.wavelength_m * freq_ghz * 1.0e9 - SPEED_OF_LIGHT).abs() < 1e-6);
        assert!((r.period_ns * freq_ghz - 1.0).abs() < 1e-12);
    }
}

#[test]
fn test_band_info_boundaries_and_strict_validation() {
    let edges = [
        (1.0e-9, "sub-HF", "sub-ELF"),
        (1.0e-8, "sub-HF", "ELF"),
        (1.0e-4, "sub-HF", "LF"),
        (0.003, "HF", "MF"),
        (0.03, "VHF", "HF"),
        (0.3, "UHF", "VHF"),
        (1.0, "L", "UHF"),
        (3.0, "S", "UHF"),
        (12.0, "Ku", "SHF"),
        (18.0, "K", "SHF"),
        (27.0, "Ka", "SHF"),
        (30.0, "Ka", "SHF"),
        (40.0, "V", "EHF"),
        (75.0, "W", "EHF"),
        (110.0, "mm", "EHF"),
        (300.0, "mm", "EHF"),
        (400.0, "above-mm", "THF"),
        (5000.0, "above-mm", "above-THF"),
    ];
    for (freq_ghz, exp_ieee, exp_itu) in edges {
        let r = band_info(BandInput { freq_ghz }).unwrap();
        assert_eq!((r.ieee_band, r.itu_band), (exp_ieee, exp_itu));
    }
    for bad in [0.0, -0.0, -2.4, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = band_info(BandInput { freq_ghz: bad }).unwrap_err();
        assert_eq!(err, BandError::InvalidFrequency);
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn test_thermal_noise_physics_and_scaling() {
    let mk = |bandwidth_hz, temp_k, nf_db| {
        thermal_noise(NoiseInput {
            bandwidth_hz,
            temp_k,
            nf_db,
        })
        .unwrap()
    };

    let hz1 = mk(1.0, 290.0, 0.0);
    assert!((hz1.thermal_noise_watts - 4.003_882_1e-21).abs() < 1e-32);
    assert!((hz1.thermal_noise_dbm + 173.975_187_194).abs() < 1e-9);
    assert_eq!(hz1.effective_noise_dbm, hz1.thermal_noise_dbm);

    let wifi = mk(20.0e6, 290.0, 5.0);
    let cap = channel_capacity(CapacityInput {
        bandwidth_hz: 20.0e6,
        rx_power_dbm: -80.0,
        noise_figure_db: 5.0,
        temp_k: 290.0,
    })
    .unwrap();
    assert!((wifi.thermal_noise_watts - 8.007_764_2e-14).abs() < 1e-24);
    assert!((wifi.thermal_noise_dbm - cap.thermal_noise_dbm).abs() < 1e-12);
    assert!((wifi.effective_noise_dbm - cap.total_noise_dbm).abs() < 1e-12);

    let dbl_bw = mk(2.0, 290.0, 0.0);
    let dbl_temp = mk(1.0, 580.0, 0.0);
    assert!((dbl_bw.thermal_noise_watts - 2.0 * hz1.thermal_noise_watts).abs() < 1e-32);
    assert!((dbl_temp.thermal_noise_watts - 2.0 * hz1.thermal_noise_watts).abs() < 1e-32);
    assert!(
        (dbl_bw.thermal_noise_dbm - hz1.thermal_noise_dbm - 10.0 * 2.0_f64.log10()).abs() < 1e-12
    );
    assert!(
        (dbl_temp.thermal_noise_dbm - hz1.thermal_noise_dbm - 10.0 * 2.0_f64.log10()).abs() < 1e-12
    );
}

#[test]
fn test_thermal_noise_boundaries_and_strict_validation() {
    let base = NoiseInput {
        bandwidth_hz: 1.0e6,
        temp_k: 290.0,
        nf_db: 3.0,
    };
    type NoiseCase = (&'static [f64], fn(&mut NoiseInput, f64), NoiseError);
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let nf_bad = &[-1.0e-6, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let cases: &[NoiseCase] = &[
        (
            pos_bad,
            |n, v| n.bandwidth_hz = v,
            NoiseError::InvalidBandwidth,
        ),
        (pos_bad, |n, v| n.temp_k = v, NoiseError::InvalidTemperature),
        (nf_bad, |n, v| n.nf_db = v, NoiseError::InvalidNoiseFigure),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = thermal_noise(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    let tiny = thermal_noise(NoiseInput {
        bandwidth_hz: 1.0e-305,
        temp_k: 1.0,
        nf_db: -0.0,
    })
    .unwrap();
    assert!(tiny.thermal_noise_dbm.is_finite() && tiny.effective_noise_dbm.is_finite());
}

#[test]
fn test_waveguide_te10_physics_and_scaling() {
    let mk = |width_mm, freq_ghz| waveguide_te10(WaveguideInput { width_mm, freq_ghz }).unwrap();

    let wr90 = mk(22.86, 10.0);
    assert!(wr90.propagating);
    assert!((wr90.cutoff_freq_ghz - 6.557_140_376).abs() < 1e-8);
    assert!((wr90.guide_wavelength_mm.unwrap() - 39.707_119_211).abs() < 1e-8);
    assert!((wr90.wave_impedance_ohm.unwrap() - 498.974_376_309).abs() < 1e-8);

    let wr28 = mk(7.112, 35.0);
    assert!(wr28.propagating);
    assert!((wr28.cutoff_freq_ghz - 21.076_522_638).abs() < 1e-8);
    assert!((wr28.guide_wavelength_mm.unwrap() - 10.728_927_462).abs() < 1e-8);
    assert!((wr28.wave_impedance_ohm.unwrap() - 471.882_875_975).abs() < 1e-8);

    let dbl_w = mk(45.72, 10.0);
    assert!((dbl_w.cutoff_freq_ghz - 0.5 * wr90.cutoff_freq_ghz).abs() < 1e-12);

    let hi_f = mk(22.86, 1.0e8);
    assert!(hi_f.propagating);
    let lambda_0_mm = (SPEED_OF_LIGHT / 1.0e8) / 1.0e6;
    assert!((hi_f.guide_wavelength_mm.unwrap() - lambda_0_mm).abs() < 1e-15);
    assert!((hi_f.wave_impedance_ohm.unwrap() - 376.730_313_668).abs() < 1e-9);
}

#[test]
fn test_waveguide_te10_boundaries_and_strict_validation() {
    let below = waveguide_te10(WaveguideInput {
        width_mm: 22.86,
        freq_ghz: 5.0,
    })
    .unwrap();
    assert!(!below.propagating);
    assert!(below.guide_wavelength_mm.is_none() && below.wave_impedance_ohm.is_none());

    let at_cutoff = waveguide_te10(WaveguideInput {
        width_mm: 22.86,
        freq_ghz: below.cutoff_freq_ghz,
    })
    .unwrap();
    assert!(!at_cutoff.propagating);
    assert!(at_cutoff.guide_wavelength_mm.is_none() && at_cutoff.wave_impedance_ohm.is_none());

    let just_above = waveguide_te10(WaveguideInput {
        width_mm: 22.86,
        freq_ghz: below.cutoff_freq_ghz * 1.000_001,
    })
    .unwrap();
    assert!(just_above.propagating);
    assert!(
        just_above.guide_wavelength_mm.unwrap().is_finite()
            && just_above.wave_impedance_ohm.unwrap().is_finite()
    );

    let bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for &v in bad {
        let ew = waveguide_te10(WaveguideInput {
            width_mm: v,
            freq_ghz: 10.0,
        })
        .unwrap_err();
        assert_eq!(ew, WaveguideError::InvalidWidth);
        assert!(!ew.to_string().is_empty());

        let ef = waveguide_te10(WaveguideInput {
            width_mm: 22.86,
            freq_ghz: v,
        })
        .unwrap_err();
        assert_eq!(ef, WaveguideError::InvalidFrequency);
        assert!(!ef.to_string().is_empty());
    }
}

#[test]
fn test_coax_line_physics_and_scaling() {
    let mk = |inner_mm, outer_mm, dielectric_er| {
        coax_line(CoaxInput {
            inner_mm,
            outer_mm,
            dielectric_er,
        })
        .unwrap()
    };

    let ptfe = mk(0.9, 2.95, 2.1);
    assert!((ptfe.impedance_ohm - 49.119_324_588).abs() < 1e-8);
    assert!((ptfe.velocity_factor - 0.690_065_559).abs() < 1e-8);
    assert!((ptfe.delay_ns_per_m - 4.833_802_973).abs() < 1e-8);
    assert!((ptfe.te11_cutoff_ghz - 34.208_217_830).abs() < 1e-8);

    let air = mk(3.04, 7.0, 1.0);
    assert!((air.impedance_ohm - 50.008_537_828).abs() < 1e-8);
    assert!((air.velocity_factor - 1.0).abs() < 1e-12);
    assert!((air.delay_ns_per_m - 3.335_640_952).abs() < 1e-8);
    assert!((air.te11_cutoff_ghz - 19.009_343_264).abs() < 1e-8);

    let air2x = mk(6.08, 14.0, 1.0);
    assert!((air2x.impedance_ohm - air.impedance_ohm).abs() < 1e-12);
    assert!((air2x.te11_cutoff_ghz - 0.5 * air.te11_cutoff_ghz).abs() < 1e-12);

    let er4 = mk(3.04, 7.0, 4.0);
    assert!((er4.impedance_ohm - 0.5 * air.impedance_ohm).abs() < 1e-12);
    assert!((er4.velocity_factor - 0.5).abs() < 1e-12);
    assert!((er4.delay_ns_per_m - 2.0 * air.delay_ns_per_m).abs() < 1e-12);
    assert!((er4.te11_cutoff_ghz - 0.5 * air.te11_cutoff_ghz).abs() < 1e-12);
}

#[test]
fn test_coax_line_boundaries_and_strict_validation() {
    for (i, o) in [(1e-300, 2e-300), (1e-308, 1e308), (1.0, 1.0 + 1e-9)] {
        let r = coax_line(CoaxInput {
            inner_mm: i,
            outer_mm: o,
            dielectric_er: 1.0,
        })
        .unwrap();
        assert!(r.impedance_ohm > 0.0 && r.impedance_ohm.is_finite());
        assert!(r.te11_cutoff_ghz.is_finite());
    }

    for &v in &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let ei = coax_line(CoaxInput {
            inner_mm: v,
            outer_mm: 2.0,
            dielectric_er: 2.1,
        })
        .unwrap_err();
        assert_eq!(ei, CoaxError::InvalidInnerDiameter);
        assert!(!ei.to_string().is_empty());
    }

    for &v in &[0.0, 0.5, 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let eo = coax_line(CoaxInput {
            inner_mm: 1.0,
            outer_mm: v,
            dielectric_er: 2.1,
        })
        .unwrap_err();
        assert_eq!(eo, CoaxError::InvalidOuterDiameter);
        assert!(!eo.to_string().is_empty());
    }

    for &v in &[0.999, 0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let ed = coax_line(CoaxInput {
            inner_mm: 1.0,
            outer_mm: 3.0,
            dielectric_er: v,
        })
        .unwrap_err();
        assert_eq!(ed, CoaxError::InvalidDielectric);
        assert!(!ed.to_string().is_empty());
    }
}

#[test]
fn test_microstrip_line_physics_and_scaling() {
    let mk = |width_mm, height_mm, dielectric_er| {
        microstrip_line(MicrostripInput {
            width_mm,
            height_mm,
            dielectric_er,
        })
        .unwrap()
    };

    let wide = mk(3.0, 1.6, 4.4);
    assert!((wide.effective_permittivity - 3.324_932_429).abs() < 1e-8);
    assert!((wide.impedance_ohm - 50.820_626_984).abs() < 1e-8);
    assert!((wide.velocity_factor - 0.548_414_070).abs() < 1e-8);
    assert!((wide.delay_ns_per_m - 6.082_340_218).abs() < 1e-8);

    let narrow = mk(0.8, 1.6, 4.4);
    assert!((narrow.effective_permittivity - 3.057).abs() < 1e-12);
    assert!((narrow.impedance_ohm - 95.412_716_233).abs() < 1e-8);
    assert!((narrow.velocity_factor - 0.571_942_383).abs() < 1e-8);
    assert!((narrow.delay_ns_per_m - 5.832_127_589).abs() < 1e-8);

    let unit = mk(1.6, 1.6, 4.4);
    assert!((unit.effective_permittivity - 3.171_495_167).abs() < 1e-8);
    assert!((unit.impedance_ohm - 71.096_064_123).abs() < 1e-8);

    let scaled = mk(6.0, 3.2, 4.4);
    assert!((scaled.effective_permittivity - wide.effective_permittivity).abs() < 1e-12);
    assert!((scaled.impedance_ohm - wide.impedance_ohm).abs() < 1e-12);

    let air = mk(3.0, 1.6, 1.0);
    assert!((air.effective_permittivity - 1.0).abs() < 1e-12);
    assert!((air.impedance_ohm - 92.668_350_064).abs() < 1e-8);
    assert!((air.velocity_factor - 1.0).abs() < 1e-12);
    assert!((air.delay_ns_per_m - 3.335_640_952).abs() < 1e-8);
}

#[test]
fn test_microstrip_line_extreme_ratios_and_continuity() {
    let base = MicrostripInput {
        width_mm: 3.0,
        height_mm: 1.6,
        dielectric_er: 4.4,
    };
    for (width_mm, height_mm) in [(1e-300, 2e-300), (1e-308, 1e308), (1e308, 1e-308)] {
        let r = microstrip_line(MicrostripInput {
            width_mm,
            height_mm,
            ..base
        })
        .unwrap();
        assert!(r.effective_permittivity >= 1.0 && r.effective_permittivity.is_finite());
        assert!(r.impedance_ohm >= 0.0 && r.impedance_ohm.is_finite());
        assert!(r.velocity_factor > 0.0 && r.delay_ns_per_m.is_finite());
    }
    let at_one = microstrip_line(MicrostripInput {
        width_mm: 1.0,
        height_mm: 1.0,
        ..base
    })
    .unwrap();
    let above = microstrip_line(MicrostripInput {
        width_mm: 1.0 + 1e-12,
        height_mm: 1.0,
        ..base
    })
    .unwrap();
    assert!((at_one.effective_permittivity - above.effective_permittivity).abs() < 1e-11);
}

#[test]
fn test_microstrip_line_strict_validation() {
    let base = MicrostripInput {
        width_mm: 3.0,
        height_mm: 1.6,
        dielectric_er: 4.4,
    };
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (
        &'static [f64],
        fn(&mut MicrostripInput, f64),
        MicrostripError,
    );
    let cases: &[Case] = &[
        (
            pos_bad,
            |m, v| m.width_mm = v,
            MicrostripError::InvalidWidth,
        ),
        (
            pos_bad,
            |m, v| m.height_mm = v,
            MicrostripError::InvalidHeight,
        ),
        (
            &[0.999, 0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            |m, v| m.dielectric_er = v,
            MicrostripError::InvalidDielectric,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = microstrip_line(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
}

#[test]
fn test_quarter_wave_match_physics_and_symmetry() {
    let mk = |z_source_ohm, z_load_ohm, freq_ghz, dielectric_er| {
        quarter_wave_match(QwaveInput {
            z_source_ohm,
            z_load_ohm,
            freq_ghz,
            dielectric_er,
        })
        .unwrap()
    };

    let air = mk(50.0, 100.0, 2.4, 1.0);
    assert!((air.z_quarter_ohm - 70.710_678_119).abs() < 1e-8);
    assert!((air.quarter_wavelength_mm - 31.228_381_042).abs() < 1e-8);
    assert!((air.swr_1_5_bandwidth_pct - 78.365_310_406).abs() < 1e-8);

    let swapped = mk(100.0, 50.0, 2.4, 1.0);
    assert_eq!(air, swapped);

    let diel = mk(50.0, 200.0, 10.0, 4.0);
    assert!((diel.z_quarter_ohm - 100.0).abs() < 1e-12);
    assert!((diel.quarter_wavelength_mm - 3.747_405_725).abs() < 1e-8);
    assert!((diel.swr_1_5_bandwidth_pct - 35.095_931_218).abs() < 1e-8);

    let matched = mk(50.0, 50.0, 2.4, 1.0);
    assert_eq!(matched.z_quarter_ohm, 50.0);
    assert_eq!(matched.swr_1_5_bandwidth_pct, 0.0);

    assert!((mk(50.0, 75.0, 2.4, 1.0).swr_1_5_bandwidth_pct - 200.0).abs() < 1e-12);
    assert!((mk(50.0, 60.0, 5.8, 2.2).swr_1_5_bandwidth_pct - 200.0).abs() < 1e-12);
}

#[test]
fn test_quarter_wave_match_extreme_scales_and_continuity() {
    for (zs, zl) in [(1e-308, 2e-308), (1e308, 0.5e308)] {
        let r = quarter_wave_match(QwaveInput {
            z_source_ohm: zs,
            z_load_ohm: zl,
            freq_ghz: 2.4,
            dielectric_er: 1.0,
        })
        .unwrap();
        assert!(r.z_quarter_ohm.is_finite() && r.z_quarter_ohm > 0.0);
        assert!((r.swr_1_5_bandwidth_pct - 78.365_310_406).abs() < 1e-8);
    }
    let big = quarter_wave_match(QwaveInput {
        z_source_ohm: 1.6e308,
        z_load_ohm: 1.0e308,
        freq_ghz: 1e300,
        dielectric_er: 1.0,
    })
    .unwrap();
    assert!(big.z_quarter_ohm.is_finite() && big.quarter_wavelength_mm.is_finite());
    assert!(big.swr_1_5_bandwidth_pct > 100.0 && big.swr_1_5_bandwidth_pct < 200.0);

    let wide = quarter_wave_match(QwaveInput {
        z_source_ohm: 1.0,
        z_load_ohm: 1e16,
        freq_ghz: 1.0,
        dielectric_er: 1.0,
    })
    .unwrap();
    assert!((wide.swr_1_5_bandwidth_pct - 5.197_977e-7).abs() < 1e-12);

    let lo = quarter_wave_match(QwaveInput {
        z_source_ohm: 50.0,
        z_load_ohm: 85.61,
        freq_ghz: 1.0,
        dielectric_er: 1.0,
    })
    .unwrap();
    let hi = quarter_wave_match(QwaveInput {
        z_source_ohm: 50.0,
        z_load_ohm: 85.62,
        freq_ghz: 1.0,
        dielectric_er: 1.0,
    })
    .unwrap();
    assert!((lo.swr_1_5_bandwidth_pct - hi.swr_1_5_bandwidth_pct).abs() < 0.05);
}

#[test]
fn test_quarter_wave_match_strict_validation() {
    let base = QwaveInput {
        z_source_ohm: 50.0,
        z_load_ohm: 100.0,
        freq_ghz: 2.4,
        dielectric_er: 1.0,
    };
    let pos_bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (&'static [f64], fn(&mut QwaveInput, f64), QwaveError);
    let cases: &[Case] = &[
        (
            pos_bad,
            |q, v| q.z_source_ohm = v,
            QwaveError::InvalidSourceImpedance,
        ),
        (
            pos_bad,
            |q, v| q.z_load_ohm = v,
            QwaveError::InvalidLoadImpedance,
        ),
        (pos_bad, |q, v| q.freq_ghz = v, QwaveError::InvalidFrequency),
        (
            &[0.999, 0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            |q, v| q.dielectric_er = v,
            QwaveError::InvalidDielectric,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = quarter_wave_match(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
}

#[test]
fn test_brewster_angle_physics_and_complementarity() {
    let mk = |er1, er2| brewster_angle(BrewsterInput { er1, er2 }).unwrap();

    let air_to_glass = mk(1.0, 2.25);
    assert_eq!(air_to_glass.refractive_index_1, 1.0);
    assert_eq!(air_to_glass.refractive_index_2, 1.5);
    assert!((air_to_glass.brewster_deg - 1.5_f64.atan().to_degrees()).abs() < 1e-12);
    assert_eq!(air_to_glass.critical_deg, None);

    let glass_to_air = mk(2.25, 1.0);
    assert_eq!(glass_to_air.refractive_index_1, 1.5);
    assert_eq!(glass_to_air.refractive_index_2, 1.0);
    assert!((glass_to_air.brewster_deg - (1.0 / 1.5_f64).atan().to_degrees()).abs() < 1e-12);
    let crit = glass_to_air.critical_deg.unwrap();
    assert!((crit - (1.0 / 1.5_f64).asin().to_degrees()).abs() < 1e-12);
    assert!(glass_to_air.brewster_deg < crit && crit < 90.0);
    assert!((air_to_glass.brewster_deg + glass_to_air.brewster_deg - 90.0).abs() < 1e-12);

    let matched = mk(4.4, 4.4);
    assert!((matched.brewster_deg - 45.0).abs() < 1e-12);
    assert!((matched.refractive_index_1 - 4.4_f64.sqrt()).abs() < 1e-12);
    assert_eq!(matched.refractive_index_1, matched.refractive_index_2);
    assert_eq!(matched.critical_deg, None);
}

#[test]
fn test_brewster_angle_extreme_scales_and_boundaries() {
    let mk = |er1, er2| brewster_angle(BrewsterInput { er1, er2 }).unwrap();

    let hi_to_lo = mk(1.0e308, 1.0);
    assert!(hi_to_lo.refractive_index_1.is_finite() && hi_to_lo.brewster_deg > 0.0);
    assert!(hi_to_lo
        .critical_deg
        .is_some_and(|c| c.is_finite() && c > 0.0));

    let lo_to_hi = mk(1.0, 1.0e308);
    assert!((lo_to_hi.brewster_deg - 90.0).abs() < 1e-12);
    assert_eq!(lo_to_hi.critical_deg, None);

    let big_eq = mk(1.0e308, 1.0e308);
    assert!((big_eq.brewster_deg - 45.0).abs() < 1e-12);
    assert_eq!(big_eq.critical_deg, None);

    let eps_above = mk(1.0 + f64::EPSILON, 1.0);
    assert!(eps_above
        .critical_deg
        .is_some_and(|c| c.is_finite() && c <= 90.0 && c > 89.99));

    let just_above = mk(1.0 + 1.0e-9, 1.0);
    assert!(just_above
        .critical_deg
        .is_some_and(|c| c > 89.99 && c < 90.0));

    let just_below = mk(1.0, 1.0 + 1.0e-9);
    assert_eq!(just_below.critical_deg, None);
    assert!((just_below.brewster_deg - 45.0).abs() < 1e-6);
}

#[test]
fn test_brewster_angle_strict_validation() {
    let bad = &[
        0.999,
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    for &v in bad {
        let e1 = brewster_angle(BrewsterInput { er1: v, er2: 2.25 }).unwrap_err();
        assert_eq!(e1, BrewsterError::InvalidEr1);
        assert!(!e1.to_string().is_empty());

        let e2 = brewster_angle(BrewsterInput { er1: 2.25, er2: v }).unwrap_err();
        assert_eq!(e2, BrewsterError::InvalidEr2);
        assert!(!e2.to_string().is_empty());
    }
    assert_eq!(
        brewster_angle(BrewsterInput { er1: 0.5, er2: 0.5 }).unwrap_err(),
        BrewsterError::InvalidEr1
    );
}

#[test]
fn test_snell_refraction_physics_reciprocity_and_brewster() {
    let mk = |er1, er2, incident_deg| {
        snell_refraction(SnellInput {
            er1,
            er2,
            incident_deg,
        })
        .unwrap()
    };

    let normal = mk(1.0, 2.25, 0.0);
    assert_eq!(normal.transmitted_deg, Some(0.0));
    assert!(!normal.total_internal_reflection);
    assert!((normal.gamma_te_mag - 0.2).abs() < 1e-12);
    assert!((normal.gamma_tm_mag - 0.2).abs() < 1e-12);

    let oblique = mk(1.0, 2.25, 30.0);
    let tx = oblique.transmitted_deg.unwrap();
    assert!((tx - (1.0 / 3.0_f64).asin().to_degrees()).abs() < 1e-12);
    assert!(oblique.gamma_te_mag >= oblique.gamma_tm_mag);

    let rev = mk(2.25, 1.0, tx);
    assert!((rev.transmitted_deg.unwrap() - 30.0).abs() < 1e-11);
    assert!((rev.gamma_te_mag - oblique.gamma_te_mag).abs() < 1e-12);
    assert!((rev.gamma_tm_mag - oblique.gamma_tm_mag).abs() < 1e-12);

    let theta_b = brewster_angle(BrewsterInput {
        er1: 1.0,
        er2: 2.25,
    })
    .unwrap()
    .brewster_deg;
    let brew = mk(1.0, 2.25, theta_b);
    assert!(brew.gamma_tm_mag < 1e-12);
    assert!((brew.gamma_te_mag - 5.0 / 13.0).abs() < 1e-12);
    assert!((brew.transmitted_deg.unwrap() + theta_b - 90.0).abs() < 1e-11);

    let matched = mk(4.4, 4.4, 60.0);
    assert_eq!(matched.transmitted_deg, Some(60.0));
    assert!(!matched.total_internal_reflection);
    assert_eq!(matched.gamma_te_mag, 0.0);
    assert_eq!(matched.gamma_tm_mag, 0.0);
}

#[test]
fn test_snell_refraction_tir_and_grazing_boundaries() {
    let mk = |er1, er2, incident_deg| {
        snell_refraction(SnellInput {
            er1,
            er2,
            incident_deg,
        })
        .unwrap()
    };

    let tir = mk(2.25, 1.0, 45.0);
    assert_eq!(tir.transmitted_deg, None);
    assert!(tir.total_internal_reflection);
    assert_eq!((tir.gamma_te_mag, tir.gamma_tm_mag), (1.0, 1.0));

    let graze_rd = mk(1.0, 2.25, 90.0);
    assert!(!graze_rd.total_internal_reflection);
    assert!(
        (graze_rd.transmitted_deg.unwrap() - (2.0 / 3.0_f64).asin().to_degrees()).abs() < 1e-12
    );
    assert_eq!((graze_rd.gamma_te_mag, graze_rd.gamma_tm_mag), (1.0, 1.0));

    let graze_matched = mk(2.25, 2.25, 90.0);
    assert_eq!(graze_matched.transmitted_deg, Some(90.0));
    assert_eq!(
        (graze_matched.gamma_te_mag, graze_matched.gamma_tm_mag),
        (0.0, 0.0)
    );

    assert!(mk(2.25, 1.0, 90.0).total_internal_reflection);
}

#[test]
fn test_snell_refraction_extreme_scales_and_signed_zero() {
    let mk = |er1, er2, incident_deg| {
        snell_refraction(SnellInput {
            er1,
            er2,
            incident_deg,
        })
        .unwrap()
    };

    let eps_tir = mk(1.0 + f64::EPSILON, 1.0, 90.0);
    assert!(eps_tir.total_internal_reflection && eps_tir.transmitted_deg.is_none());
    let eps_rd = mk(1.0, 1.0 + f64::EPSILON, 90.0);
    assert!(!eps_rd.total_internal_reflection && eps_rd.transmitted_deg.is_some());

    let hi_norm = mk(1.0e308, 1.0, 0.0);
    assert!(!hi_norm.total_internal_reflection && hi_norm.transmitted_deg == Some(0.0));
    assert!(mk(1.0e308, 1.0, 1.0e-10).total_internal_reflection);

    let lo_hi = mk(1.0, 1.0e308, 90.0);
    assert!(lo_hi
        .transmitted_deg
        .is_some_and(|d| d.is_finite() && d > 0.0));
    assert_eq!((lo_hi.gamma_te_mag, lo_hi.gamma_tm_mag), (1.0, 1.0));

    assert!(mk(1.0, 2.25, -0.0)
        .transmitted_deg
        .unwrap()
        .is_sign_positive());
    assert!(mk(2.25, 2.25, -0.0)
        .transmitted_deg
        .unwrap()
        .is_sign_positive());
}

#[test]
fn test_snell_refraction_strict_validation() {
    let base = SnellInput {
        er1: 1.0,
        er2: 2.25,
        incident_deg: 30.0,
    };
    let er_bad = &[
        0.999,
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let ang_bad = &[-0.001, 90.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (&'static [f64], fn(&mut SnellInput, f64), SnellError);
    let cases: &[Case] = &[
        (er_bad, |s, v| s.er1 = v, SnellError::InvalidEr1),
        (er_bad, |s, v| s.er2 = v, SnellError::InvalidEr2),
        (
            ang_bad,
            |s, v| s.incident_deg = v,
            SnellError::InvalidIncidentDeg,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = snell_refraction(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert_eq!(
        snell_refraction(SnellInput {
            er1: 0.5,
            er2: 0.5,
            incident_deg: -5.0
        })
        .unwrap_err(),
        SnellError::InvalidEr1
    );
}

#[test]
fn test_attenuator_pad_physics_duality_and_network_match() {
    let par = |a: f64, b: f64| (a * b) / (a + b);
    let mk = |topology, attenuation_db, z0_ohm| {
        attenuator_pad(PadInput {
            topology,
            attenuation_db,
            z0_ohm,
        })
        .unwrap()
    };

    let pi20 = mk(PadTopology::Pi, 20.0, 50.0);
    assert!((pi20.r_series_ohm - 247.5).abs() < 1e-12);
    assert!((pi20.r_shunt_ohm - 550.0 / 9.0).abs() < 1e-12);

    let tee20 = mk(PadTopology::Tee, 20.0, 50.0);
    assert!((tee20.r_series_ohm - 450.0 / 11.0).abs() < 1e-12);
    assert!((tee20.r_shunt_ohm - 1000.0 / 99.0).abs() < 1e-12);

    for db in [0.5, 3.0, 6.0, 10.0, 40.0] {
        let pi = mk(PadTopology::Pi, db, 75.0);
        let tee = mk(PadTopology::Tee, db, 75.0);
        let z_right = par(pi.r_shunt_ohm, 75.0);
        let r_in_pi = par(pi.r_shunt_ohm, pi.r_series_ohm + z_right);
        let r_in_tee = tee.r_series_ohm + par(tee.r_shunt_ohm, tee.r_series_ohm + 75.0);
        assert!((r_in_pi - 75.0).abs() < 1e-11);
        assert!((r_in_tee - 75.0).abs() < 1e-11);
        assert!((20.0 * (1.0 + pi.r_series_ohm / z_right).log10() - db).abs() < 1e-11);
        assert!((pi.r_series_ohm * tee.r_shunt_ohm - 75.0 * 75.0).abs() < 1e-9);
        assert!((pi.r_shunt_ohm * tee.r_series_ohm - 75.0 * 75.0).abs() < 1e-9);
    }

    let tee_50 = mk(PadTopology::Tee, 6.0, 50.0);
    let tee_100 = mk(PadTopology::Tee, 6.0, 100.0);
    assert!((tee_100.r_series_ohm - 2.0 * tee_50.r_series_ohm).abs() < 1e-12);
    assert!((tee_100.r_shunt_ohm - 2.0 * tee_50.r_shunt_ohm).abs() < 1e-12);
}

#[test]
fn test_attenuator_pad_extreme_scales_and_continuity() {
    let mk = |topology, attenuation_db, z0_ohm| {
        attenuator_pad(PadInput {
            topology,
            attenuation_db,
            z0_ohm,
        })
        .unwrap()
    };

    for topo in [PadTopology::Pi, PadTopology::Tee] {
        let tiny = mk(topo, 1.0e-16, 50.0);
        assert!(tiny.r_series_ohm > 0.0 && tiny.r_series_ohm.is_finite());
        assert!(tiny.r_shunt_ohm > 0.0 && tiny.r_shunt_ohm.is_finite());

        let lo_2 = mk(topo, 2.0 - 1.0e-12, 50.0);
        let hi_2 = mk(topo, 2.0 + 1.0e-12, 50.0);
        assert!((lo_2.r_series_ohm - hi_2.r_series_ohm).abs() < 1e-8);
        assert!((lo_2.r_shunt_ohm - hi_2.r_shunt_ohm).abs() < 1e-8);
    }

    let ultra_tiny = mk(PadTopology::Tee, 1.0e-300, 50.0);
    assert!(ultra_tiny.r_series_ohm > 0.0 && ultra_tiny.r_series_ohm.is_finite());

    let k2_ovf = mk(PadTopology::Pi, 3500.0, 50.0);
    assert!(k2_ovf.r_series_ohm.is_finite() && (k2_ovf.r_shunt_ohm - 50.0).abs() < 1e-12);

    let hi_pi = mk(PadTopology::Pi, 7000.0, 1.0e-200);
    assert!(hi_pi.r_series_ohm > 0.0 && hi_pi.r_series_ohm.is_finite());
    let hi_tee = mk(PadTopology::Tee, 7000.0, 1.0e300);
    assert!(hi_tee.r_shunt_ohm > 0.0 && hi_tee.r_shunt_ohm.is_finite());
}

#[test]
fn test_attenuator_pad_strict_validation_and_topology_parsing() {
    let bad = &[0.0, -0.0, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for &v in bad {
        for topo in [PadTopology::Pi, PadTopology::Tee] {
            let ea = attenuator_pad(PadInput {
                topology: topo,
                attenuation_db: v,
                z0_ohm: 50.0,
            })
            .unwrap_err();
            assert_eq!(ea, PadError::InvalidAttenuation);
            assert!(!ea.to_string().is_empty());

            let ez = attenuator_pad(PadInput {
                topology: topo,
                attenuation_db: 6.0,
                z0_ohm: v,
            })
            .unwrap_err();
            assert_eq!(ez, PadError::InvalidImpedance);
            assert!(!ez.to_string().is_empty());
        }
    }
    assert_eq!(
        attenuator_pad(PadInput {
            topology: PadTopology::Pi,
            attenuation_db: 0.0,
            z0_ohm: 0.0,
        })
        .unwrap_err(),
        PadError::InvalidAttenuation
    );
    assert_eq!("pi".parse(), Ok(PadTopology::Pi));
    assert_eq!("TEE".parse(), Ok(PadTopology::Tee));
    assert_eq!(PadTopology::Pi.to_string(), "pi");
    assert_eq!(PadTopology::Tee.to_string(), "tee");
    assert!("bridge".parse::<PadTopology>().is_err());
    assert!("".parse::<PadTopology>().is_err());
}

#[test]
fn test_l_match_physics_symmetry_and_network_match() {
    let mk = |r_source_ohm, r_load_ohm, freq_ghz| {
        l_match(LMatchInput {
            r_source_ohm,
            r_load_ohm,
            freq_ghz,
        })
        .unwrap()
    };

    let up = mk(50.0, 100.0, 2.4);
    assert!(up.shunt_across_load);
    assert!((up.q_factor - 1.0).abs() < 1e-12);
    assert!((up.x_series_ohm - 50.0).abs() < 1e-12);
    assert!((up.b_shunt_siemens - 0.01).abs() < 1e-12);
    assert!((up.series_inductance_nh - 3.315_727_981_081).abs() < 1e-11);
    assert!((up.shunt_capacitance_pf - 0.663_145_596_216).abs() < 1e-11);

    let down = mk(100.0, 50.0, 2.4);
    assert!(!down.shunt_across_load);
    assert_eq!(
        (up.q_factor, up.x_series_ohm, up.b_shunt_siemens),
        (down.q_factor, down.x_series_ohm, down.b_shunt_siemens)
    );
    assert_eq!(
        (up.series_inductance_nh, up.shunt_capacitance_pf),
        (down.series_inductance_nh, down.shunt_capacitance_pf)
    );

    for (rs, rl, f) in [(50.0, 200.0, 1.0), (12.5, 50.0, 5.8), (450.0, 50.0, 0.915)] {
        let r = mk(rs, rl, f);
        let (re, im) = if r.shunt_across_load {
            let d = (1.0 / rl).hypot(r.b_shunt_siemens).powi(2);
            ((1.0 / rl) / d, -(r.b_shunt_siemens / d) + r.x_series_ohm)
        } else {
            let d = rl.hypot(r.x_series_ohm).powi(2);
            let (g_s, b_s) = (rl / d, -r.x_series_ohm / d);
            let d_in = g_s.hypot(b_s + r.b_shunt_siemens).powi(2);
            (g_s / d_in, -(b_s + r.b_shunt_siemens) / d_in)
        };
        assert!((re - rs).abs() < 1e-11 && im.abs() < 1e-11);
    }

    let m = mk(50.0, 50.0, 2.4);
    assert!(m.shunt_across_load && m.q_factor == 0.0);
    assert_eq!((m.x_series_ohm, m.b_shunt_siemens), (0.0, 0.0));
    assert_eq!((m.series_inductance_nh, m.shunt_capacitance_pf), (0.0, 0.0));
}

#[test]
fn test_l_match_extreme_scales_and_continuity() {
    let mk = |rs, rl, f| {
        l_match(LMatchInput {
            r_source_ohm: rs,
            r_load_ohm: rl,
            freq_ghz: f,
        })
        .unwrap()
    };

    let tiny = mk(1.0e-300, 2.0e-300, 2.4);
    assert!((tiny.q_factor - 1.0).abs() < 1e-12);
    assert!(tiny.series_inductance_nh > 0.0 && tiny.shunt_capacitance_pf.is_finite());

    let wide = mk(1.0e200, 1.0e-200, 1.0e10);
    assert!((wide.q_factor - 1.0e200).abs() / 1.0e200 < 1e-12);
    assert!((wide.x_series_ohm - 1.0).abs() < 1e-12 && (wide.b_shunt_siemens - 1.0).abs() < 1e-12);

    let max_span = mk(1.0e308, 1.0e-308, 1.0);
    assert!((max_span.x_series_ohm - 1.0).abs() < 1e-12);
    assert!((max_span.b_shunt_siemens - 1.0).abs() < 1e-12);
    assert!(max_span.series_inductance_nh.is_finite() && max_span.shunt_capacitance_pf.is_finite());

    let hi_f = mk(50.0, 100.0, 1.0e308);
    assert!(hi_f.series_inductance_nh > 0.0 && hi_f.series_inductance_nh.is_finite());
    assert!(hi_f.shunt_capacitance_pf > 0.0 && hi_f.shunt_capacitance_pf.is_finite());

    let eps = 2.0_f64.powi(-40);
    let above = mk(50.0, 50.0 + eps, 2.4);
    let below = mk(50.0, 50.0 - eps, 2.4);
    assert!(above.shunt_across_load && !below.shunt_across_load);
    assert!((above.q_factor - (eps / 50.0).sqrt()).abs() < 1e-15);
    assert!((below.q_factor - above.q_factor).abs() < 1e-15);
}

#[test]
fn test_l_match_strict_validation() {
    let base = LMatchInput {
        r_source_ohm: 50.0,
        r_load_ohm: 100.0,
        freq_ghz: 2.4,
    };
    let bad = &[0.0, -0.0, -50.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (&'static [f64], fn(&mut LMatchInput, f64), LMatchError);
    let cases: &[Case] = &[
        (
            bad,
            |m, v| m.r_source_ohm = v,
            LMatchError::InvalidSourceResistance,
        ),
        (
            bad,
            |m, v| m.r_load_ohm = v,
            LMatchError::InvalidLoadResistance,
        ),
        (bad, |m, v| m.freq_ghz = v, LMatchError::InvalidFrequency),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = l_match(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert_eq!(
        l_match(LMatchInput {
            r_source_ohm: 0.0,
            r_load_ohm: 0.0,
            freq_ghz: 0.0,
        })
        .unwrap_err(),
        LMatchError::InvalidSourceResistance
    );
}

#[test]
fn test_g_over_t_physics_precision_and_scales() {
    let mk = |gain_dbi, nf_db, antenna_temp_k| {
        g_over_t(GOverTInput {
            gain_dbi,
            nf_db,
            antenna_temp_k,
        })
        .unwrap()
    };

    let dish = mk(40.0, 1.0, 50.0);
    assert!((dish.receiver_temp_k - 75.088_369_420_3).abs() < 1e-9);
    assert!((dish.system_temp_k - 125.088_369_420_3).abs() < 1e-9);
    assert!((dish.g_over_t_db_per_k - 19.027_830_686_6).abs() < 1e-9);

    let std_10 = mk(30.0, 10.0, 290.0);
    assert!((std_10.receiver_temp_k - 2610.0).abs() < 1e-11);
    assert!((std_10.system_temp_k - 2900.0).abs() < 1e-11);
    assert!((std_10.g_over_t_db_per_k + 4.623_979_979).abs() < 1e-9);

    let ideal = mk(-0.0, -0.0, 1.0);
    assert_eq!(
        (
            ideal.receiver_temp_k,
            ideal.system_temp_k,
            ideal.g_over_t_db_per_k
        ),
        (0.0, 1.0, 0.0)
    );
    assert!(ideal.receiver_temp_k.is_sign_positive() && ideal.g_over_t_db_per_k.is_sign_positive());

    let tiny = mk(0.0, 1.0e-12, 100.0);
    let exp_tiny = 290.0 * 1.0e-12 * std::f64::consts::LN_10 / 10.0;
    assert!((tiny.receiver_temp_k - exp_tiny).abs() < 1e-22);

    let lo = mk(20.0, 1.0 - 1.0e-12, 290.0);
    let hi = mk(20.0, 1.0 + 1.0e-12, 290.0);
    assert!((hi.receiver_temp_k - lo.receiver_temp_k).abs() < 1e-9);
    assert!((hi.g_over_t_db_per_k - lo.g_over_t_db_per_k).abs() < 1e-11);

    let max_ant = mk(50.0, 10.0, 1.0e308);
    assert!(max_ant.g_over_t_db_per_k.is_finite());
    let huge_nf = mk(50.0, 4000.0, 290.0);
    assert!((huge_nf.g_over_t_db_per_k - (50.0 - 10.0 * 290.0_f64.log10() - 4000.0)).abs() < 1e-9);
}

#[test]
fn test_g_over_t_strict_validation() {
    let base = GOverTInput {
        gain_dbi: 30.0,
        nf_db: 2.0,
        antenna_temp_k: 100.0,
    };
    let non_fin = &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let nf_bad = &[-1.0e-12, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let temp_bad = &[0.0, -0.0, -50.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (&'static [f64], fn(&mut GOverTInput, f64), GOverTError);
    let cases: &[Case] = &[
        (non_fin, |g, v| g.gain_dbi = v, GOverTError::NonFiniteGain),
        (nf_bad, |g, v| g.nf_db = v, GOverTError::InvalidNoiseFigure),
        (
            temp_bad,
            |g, v| g.antenna_temp_k = v,
            GOverTError::InvalidAntennaTemp,
        ),
    ];
    for (vals, set, exp) in cases {
        for &v in *vals {
            let mut input = base;
            set(&mut input, v);
            let err = g_over_t(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert!(g_over_t(GOverTInput {
        gain_dbi: -3.0,
        ..base
    })
    .is_ok());
    assert_eq!(
        g_over_t(GOverTInput {
            gain_dbi: f64::NAN,
            nf_db: -1.0,
            antenna_temp_k: 0.0,
        })
        .unwrap_err(),
        GOverTError::NonFiniteGain
    );
}

#[test]
fn test_shunt_stub_match_physics_and_admittance() {
    let mk = |r_load_ohm, x_load_ohm, z0_ohm| {
        let out = shunt_stub_match(StubInput {
            r_load_ohm,
            x_load_ohm,
            z0_ohm,
        })
        .unwrap();
        assert!(
            0.0 <= out.d_lambda
                && out.d_lambda < 0.5
                && 0.0 <= out.open_stub_lambda
                && out.open_stub_lambda < 0.5
        );
        out
    };
    let pozar = mk(60.0, -80.0, 50.0);
    assert!(
        (pozar.d_lambda - 0.110_423_218_638).abs() < 1e-11
            && (pozar.open_stub_lambda - 0.344_974_621_636).abs() < 1e-11
    );
    let g_pos = mk(25.0, 25.0, 50.0);
    assert_eq!((g_pos.d_lambda, g_pos.open_stub_lambda), (0.0, 0.125));
    let g_neg = mk(25.0, -25.0, 50.0);
    assert_eq!((g_neg.d_lambda, g_neg.open_stub_lambda), (0.0, 0.375));
    let matched = mk(50.0, -0.0, 50.0);
    assert_eq!((matched.d_lambda, matched.open_stub_lambda), (0.0, 0.0));
    assert!(matched.d_lambda.is_sign_positive() && matched.open_stub_lambda.is_sign_positive());
    let tau = std::f64::consts::TAU;
    for (rl, xl, z0) in [
        (60.0, -80.0, 50.0),
        (100.0, 0.0, 50.0),
        (25.0, 0.0, 50.0),
        (12.5, -37.5, 50.0),
        (300.0, 400.0, 50.0),
        (150.0, 75.0, 75.0),
    ] {
        let out = mk(rl, xl, z0);
        let (r, x, t) = (rl / z0, xl / z0, (tau * out.d_lambda).tan());
        let den = r * r + (x + t) * (x + t);
        let g = (r * (1.0 - x * t) + (x + t) * (r * t)) / den;
        let b = (r * (r * t) - (x + t) * (1.0 - x * t)) / den;
        assert!((g - 1.0).abs() < 1e-11 && (b + (tau * out.open_stub_lambda).tan()).abs() < 1e-11);
    }
}

#[test]
fn test_shunt_stub_match_continuity_and_extreme_scales() {
    let mk = |r, x, z| {
        let o = shunt_stub_match(StubInput {
            r_load_ohm: r,
            x_load_ohm: x,
            z0_ohm: z,
        })
        .unwrap();
        assert!(
            0.0 <= o.d_lambda
                && o.d_lambda < 0.5
                && 0.0 <= o.open_stub_lambda
                && o.open_stub_lambda < 0.5
        );
        (o.d_lambda, o.open_stub_lambda)
    };
    for x in [50.0, -50.0] {
        let (ed, el) = mk(50.0, x, 50.0);
        for d in [-1e-12, 1e-12] {
            let (nd, nl) = mk(50.0 + d, x, 50.0);
            assert!((nd - ed).abs() < 1e-11 && (nl - el).abs() < 1e-11);
        }
    }
    let (ud, ul) = mk(1.0, 2.0, 1.0);
    for s in [1e-300, 1e300] {
        let (sd, sl) = mk(s, 2.0 * s, s);
        assert!((sd - ud).abs() < 1e-12 && (sl - ul).abs() < 1e-12);
    }
    assert_eq!(mk(1e308, 0.0, 1e-308), (0.25, 0.25));
    assert_eq!(mk(1e-308, 0.0, 1e308), (0.0, 0.25));
    assert_eq!(mk(1e-308, 1e308, 1e308), (0.375, 0.25));
    let (nd, nl) = mk(50.0 + 1e-16, 0.0, 50.0);
    assert!(nd < 0.5 && nl < 0.5);
}

#[test]
fn test_shunt_stub_match_strict_validation() {
    let mk = |r, x, z| {
        shunt_stub_match(StubInput {
            r_load_ohm: r,
            x_load_ohm: x,
            z0_ohm: z,
        })
    };
    let bad = &[0.0, -0.0, -50.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for &v in bad {
        let e1 = mk(v, -80.0, 50.0).unwrap_err();
        assert_eq!(e1, StubError::InvalidLoadResistance);
        assert!(!e1.to_string().is_empty());
        let e2 = mk(60.0, -80.0, v).unwrap_err();
        assert_eq!(e2, StubError::InvalidCharacteristicImpedance);
        assert!(!e2.to_string().is_empty());
    }
    for &v in &bad[3..] {
        let e = mk(60.0, v, 50.0).unwrap_err();
        assert_eq!(e, StubError::NonFiniteLoadReactance);
        assert!(!e.to_string().is_empty());
    }
    assert!(mk(60.0, -0.0, 50.0).is_ok());
    assert_eq!(
        mk(0.0, f64::NAN, 0.0).unwrap_err(),
        StubError::InvalidLoadResistance
    );
    assert_eq!(
        mk(50.0, f64::NAN, 0.0).unwrap_err(),
        StubError::NonFiniteLoadReactance
    );
}

#[test]
fn test_s11_metrics_physics_and_vswr_duality() {
    for z in [0.0, -0.0] {
        let open = s11_metrics(S11Input { s11_db: z }).unwrap();
        assert_eq!(open.reflection_coeff, 1.0);
        assert!(open.vswr.is_none());
        assert_eq!(open.reflected_power_pct, 100.0);
        assert_eq!(open.transmitted_power_pct, 0.0);
        assert_eq!(open.return_loss_db, 0.0);
        assert!(!open.return_loss_db.is_sign_negative());
    }
    let half = s11_metrics(S11Input {
        s11_db: 20.0 * 0.5_f64.log10(),
    })
    .unwrap();
    assert!((half.reflection_coeff - 0.5).abs() < 1e-12);
    assert!((half.vswr.unwrap() - 3.0).abs() < 1e-12);
    assert!((half.reflected_power_pct - 25.0).abs() < 1e-12);
    assert!((half.transmitted_power_pct - 75.0).abs() < 1e-12);

    let r20 = s11_metrics(S11Input { s11_db: -20.0 }).unwrap();
    assert!((r20.reflection_coeff - 0.1).abs() < 1e-12);
    assert!((r20.vswr.unwrap() - 11.0 / 9.0).abs() < 1e-12);
    assert!((r20.reflected_power_pct - 1.0).abs() < 1e-12);
    assert!((r20.transmitted_power_pct - 99.0).abs() < 1e-12);
    assert_eq!(r20.return_loss_db, 20.0);

    for vswr in [1.05, 1.2, 1.5, 2.0, 3.0, 10.0, 50.0] {
        let vm = vswr_mismatch(VswrInput { vswr }).unwrap();
        let rl = vm.return_loss_db.unwrap();
        let sm = s11_metrics(S11Input { s11_db: -rl }).unwrap();
        assert!((sm.reflection_coeff - vm.reflection_coeff).abs() < 1e-12);
        assert!((sm.vswr.unwrap() - vswr).abs() < 1e-11);
        assert!((sm.reflected_power_pct - 100.0 * vm.reflected_power_ratio).abs() < 1e-10);
        assert!((sm.transmitted_power_pct - 100.0 * vm.transmitted_power_ratio).abs() < 1e-10);
        assert!((sm.reflected_power_pct + sm.transmitted_power_pct - 100.0).abs() < 1e-11);
    }
}

#[test]
fn test_s11_metrics_extremes_and_strict_validation() {
    let tiny = s11_metrics(S11Input { s11_db: -1e-12 }).unwrap();
    let eps = 1e-12 * std::f64::consts::LN_10 / 20.0;
    assert!(((tiny.vswr.unwrap() - 2.0 / eps) / (2.0 / eps)).abs() < 1e-11);
    assert!(((tiny.transmitted_power_pct - 200.0 * eps) / (200.0 * eps)).abs() < 1e-11);

    let rounded_open = s11_metrics(S11Input { s11_db: -1e-20 }).unwrap();
    assert_eq!(rounded_open.reflection_coeff, 1.0);
    assert!(rounded_open.vswr.is_none());
    assert_eq!(rounded_open.transmitted_power_pct, 0.0);

    for deep in [-10_000.0, -f64::MAX] {
        let matched = s11_metrics(S11Input { s11_db: deep }).unwrap();
        assert_eq!(matched.reflection_coeff, 0.0);
        assert_eq!(matched.vswr, Some(1.0));
        assert_eq!(matched.reflected_power_pct, 0.0);
        assert_eq!(matched.transmitted_power_pct, 100.0);
        assert_eq!(matched.return_loss_db, -deep);
    }

    for bad in [
        1e-15,
        0.001,
        1.0,
        f64::MAX,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let err = s11_metrics(S11Input { s11_db: bad }).unwrap_err();
        assert_eq!(err, S11Error::InvalidS11Db);
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn test_power_convert_physics_and_impedance_scaling() {
    let mk = |dbm, z0_ohm| power_convert(PowerInput { dbm, z0_ohm }).unwrap();

    let w1 = mk(30.0, 50.0);
    assert_eq!((w1.watts, w1.dbw), (1.0, 0.0));
    assert!(!w1.dbw.is_sign_negative());
    assert!((w1.vrms - 50.0_f64.sqrt()).abs() < 1e-12);
    assert!((w1.dbv.unwrap() - 10.0 * 50.0_f64.log10()).abs() < 1e-12);

    let ref_1v = mk(30.0, 1.0);
    assert_eq!((ref_1v.watts, ref_1v.dbw, ref_1v.vrms), (1.0, 0.0, 1.0));
    assert_eq!(ref_1v.dbv, Some(0.0));
    assert!(!ref_1v.dbv.unwrap().is_sign_negative());

    for (dbm, z0) in [
        (-90.0, 50.0),
        (-10.0, 75.0),
        (0.0, 50.0),
        (20.0, 300.0),
        (43.0, 50.0),
    ] {
        let r = mk(dbm, z0);
        let dbv = r.dbv.unwrap();
        assert_eq!(r.dbw, dbm - 30.0);
        assert!(((r.vrms * r.vrms / z0) - r.watts).abs() / r.watts < 1e-12);
        assert!((10.0_f64.powf(dbv / 20.0) - r.vrms).abs() / r.vrms < 1e-12);
        assert!(((r.dbw + 10.0 * z0.log10()) - dbv).abs() < 1e-11);
    }

    let hi = mk(2030.0, 1e200);
    assert!(hi.vrms.is_finite() && (hi.vrms - 1e200).abs() / 1e200 < 1e-11);
    assert!((hi.dbv.unwrap() - 4000.0).abs() < 1e-9);

    let lo = mk(-2000.0, 1e-200);
    assert!(lo.vrms > 0.0 && lo.vrms.is_finite());
    assert!((lo.dbv.unwrap() + 4030.0).abs() < 1e-9);
}

#[test]
fn test_power_convert_underflow_and_strict_validation() {
    let mk = |dbm, z0_ohm| power_convert(PowerInput { dbm, z0_ohm });
    for deep in [-4000.0, -f64::MAX] {
        let under = mk(deep, 50.0).unwrap();
        assert_eq!((under.watts, under.vrms), (0.0, 0.0));
        assert!(under.dbv.is_none());
    }

    let over = mk(4000.0, 50.0).unwrap();
    assert_eq!(over.dbw, 3970.0);
    assert!((over.dbv.unwrap() - (3970.0 + 10.0 * 50.0_f64.log10())).abs() < 1e-11);
    assert_eq!(mk(-0.0, 50.0).unwrap().dbw, -30.0);

    for bad_dbm in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = mk(bad_dbm, 50.0).unwrap_err();
        assert_eq!(err, PowerError::NonFiniteDbm);
        assert!(!err.to_string().is_empty());
    }
    for bad_z in [0.0, -0.0, -50.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = mk(0.0, bad_z).unwrap_err();
        assert_eq!(err, PowerError::InvalidImpedance);
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(mk(f64::NAN, 0.0).unwrap_err(), PowerError::NonFiniteDbm);
}

#[test]
fn test_fresnel_zone_physics_symmetry_and_scaling() {
    let mk = |freq_ghz, d1_km, d2_km, zone_n, k_factor| {
        fresnel_zone(FresnelZoneInput {
            freq_ghz,
            d1_km,
            d2_km,
            zone_n,
            k_factor,
        })
        .unwrap()
    };

    let c_mid = mk(6.0, 10.0, 10.0, 1, 4.0 / 3.0);
    assert!((c_mid.radius_m - 15.805_918_142_687).abs() < 1e-11);
    assert!((c_mid.clearance_60_m - 9.483_550_885_612).abs() < 1e-11);
    assert!((c_mid.earth_bulge_m - 5.886_046_146_602).abs() < 1e-11);

    let z4 = mk(6.0, 10.0, 10.0, 4, 4.0 / 3.0);
    assert!((z4.radius_m - 2.0 * c_mid.radius_m).abs() < 1e-12);
    assert!((z4.clearance_60_m - 2.0 * c_mid.clearance_60_m).abs() < 1e-12);
    assert_eq!(z4.earth_bulge_m, c_mid.earth_bulge_m);

    let a = mk(11.0, 5.0, 15.0, 2, 2.0 / 3.0);
    let b = mk(11.0, 15.0, 5.0, 2, 2.0 / 3.0);
    assert!((a.radius_m - 14.296_990_894_463).abs() < 1e-11);
    assert!((a.earth_bulge_m - 8.829_069_219_903).abs() < 1e-11);
    assert!((a.radius_m - b.radius_m).abs() < 1e-13);
    assert!((a.earth_bulge_m - b.earth_bulge_m).abs() < 1e-13);

    let k1 = mk(2.4, 0.5, 0.5, 1, 1.0);
    let k2 = mk(2.4, 0.5, 0.5, 1, 2.0);
    assert!((k2.earth_bulge_m - 0.5 * k1.earth_bulge_m).abs() < 1e-15);
}

#[test]
fn test_fresnel_zone_extreme_scales() {
    let base = FresnelZoneInput {
        freq_ghz: 6.0,
        d1_km: 10.0,
        d2_km: 10.0,
        zone_n: 1,
        k_factor: 4.0 / 3.0,
    };
    let hi_f = fresnel_zone(FresnelZoneInput {
        freq_ghz: 1.0e308,
        ..base
    })
    .unwrap();
    assert!(hi_f.radius_m > 0.0 && hi_f.radius_m.is_finite());
    assert_eq!(hi_f.clearance_60_m, 0.6 * hi_f.radius_m);

    let wide = fresnel_zone(FresnelZoneInput {
        d1_km: 1.0e200,
        d2_km: 1.0e200,
        k_factor: 1.0e200,
        ..base
    })
    .unwrap();
    assert!(wide.radius_m > 0.0 && wide.radius_m.is_finite());
    assert!(wide.earth_bulge_m > 0.0 && wide.earth_bulge_m.is_finite());

    let tiny = fresnel_zone(FresnelZoneInput {
        freq_ghz: 1.0e-200,
        d1_km: 1.0e-200,
        d2_km: 1.0e-200,
        ..base
    })
    .unwrap();
    assert!(tiny.radius_m > 0.0 && tiny.radius_m.is_finite());
}

#[test]
fn test_fresnel_zone_strict_validation() {
    let base = FresnelZoneInput {
        freq_ghz: 6.0,
        d1_km: 10.0,
        d2_km: 10.0,
        zone_n: 1,
        k_factor: 4.0 / 3.0,
    };
    let bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (fn(&mut FresnelZoneInput, f64), FresnelZoneError);
    let cases: &[Case] = &[
        (|i, v| i.freq_ghz = v, FresnelZoneError::InvalidFrequency),
        (|i, v| i.d1_km = v, FresnelZoneError::InvalidD1),
        (|i, v| i.d2_km = v, FresnelZoneError::InvalidD2),
        (|i, v| i.k_factor = v, FresnelZoneError::InvalidKFactor),
    ];
    for (set, exp) in cases {
        for &v in bad {
            let mut input = base;
            set(&mut input, v);
            let err = fresnel_zone(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    assert_eq!(
        fresnel_zone(FresnelZoneInput { zone_n: 0, ..base }).unwrap_err(),
        FresnelZoneError::InvalidZone
    );
    assert_eq!(
        fresnel_zone(FresnelZoneInput {
            freq_ghz: 0.0,
            d1_km: 0.0,
            zone_n: 0,
            ..base
        })
        .unwrap_err(),
        FresnelZoneError::InvalidFrequency
    );
}

#[test]
fn test_pulse_radar_physics_and_scaling() {
    let mk = |freq_ghz, prf_hz, pulse_width_us, peak_power_w| {
        pulse_radar(PulseRadarInput {
            freq_ghz,
            prf_hz,
            pulse_width_us,
            peak_power_w,
        })
        .unwrap()
    };

    let base = mk(10.0, 1000.0, 10.0, 100_000.0);
    assert!((base.wavelength_m - 0.029_979_245_8).abs() < 1e-12);
    assert_eq!(base.pri_us, 1000.0);
    assert!((base.unambiguous_range_km - 149.896_229).abs() < 1e-12);
    assert!((base.unambiguous_velocity_mps - 7.494_811_45).abs() < 1e-12);
    assert!((base.duty_cycle - 0.01).abs() < 1e-15);
    assert!((base.avg_power_w - 1000.0).abs() < 1e-12);

    let hi_prf = mk(10.0, 2000.0, 10.0, 100_000.0);
    assert!((hi_prf.pri_us - 0.5 * base.pri_us).abs() < 1e-12);
    assert!((hi_prf.unambiguous_range_km - 0.5 * base.unambiguous_range_km).abs() < 1e-12);
    assert!((hi_prf.unambiguous_velocity_mps - 2.0 * base.unambiguous_velocity_mps).abs() < 1e-12);
    assert!((hi_prf.avg_power_w - 2.0 * base.avg_power_w).abs() < 1e-12);

    let cw = mk(10.0, 1000.0, 1000.0, 500.0);
    assert_eq!(cw.duty_cycle, 1.0);
    assert_eq!(cw.avg_power_w, 500.0);
}

#[test]
fn test_pulse_radar_extreme_scales() {
    let hi = pulse_radar(PulseRadarInput {
        freq_ghz: 1.0e308,
        prf_hz: 1.0e308,
        pulse_width_us: 1.0e-305,
        peak_power_w: 1.0e3,
    })
    .unwrap();
    assert!(hi.wavelength_m > 0.0 && hi.unambiguous_range_km > 0.0);
    assert!((hi.unambiguous_velocity_mps - 0.074_948_114_5).abs() < 1e-10);
    assert!((hi.duty_cycle - 1.0e-3).abs() < 1e-15);
    assert!((hi.avg_power_w - 1.0).abs() < 1e-12);

    let lo_f = pulse_radar(PulseRadarInput {
        freq_ghz: 1.0e-200,
        prf_hz: 1.0e109,
        pulse_width_us: 1.0e-104,
        peak_power_w: 1.0e200,
    })
    .unwrap();
    assert!(lo_f.unambiguous_velocity_mps.is_finite() && lo_f.unambiguous_velocity_mps > 0.0);
    assert!((lo_f.avg_power_w - 1.0e199).abs() / 1.0e199 < 1e-12);

    let lo_prf = pulse_radar(PulseRadarInput {
        freq_ghz: 10.0,
        prf_hz: 1.0e-300,
        pulse_width_us: 1.0e305,
        peak_power_w: 1.0,
    })
    .unwrap();
    assert!(lo_prf.pri_us.is_finite() && (lo_prf.duty_cycle - 0.1).abs() < 1e-12);
}

#[test]
fn test_pulse_radar_strict_validation() {
    let base = PulseRadarInput {
        freq_ghz: 10.0,
        prf_hz: 1000.0,
        pulse_width_us: 10.0,
        peak_power_w: 100_000.0,
    };
    let bad = &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    type Case = (fn(&mut PulseRadarInput, f64), PulseRadarError);
    let cases: &[Case] = &[
        (|i, v| i.freq_ghz = v, PulseRadarError::InvalidFrequency),
        (|i, v| i.prf_hz = v, PulseRadarError::InvalidPrf),
        (
            |i, v| i.pulse_width_us = v,
            PulseRadarError::InvalidPulseWidth,
        ),
        (|i, v| i.peak_power_w = v, PulseRadarError::InvalidPeakPower),
    ];
    for (set, exp) in cases {
        for &v in bad {
            let mut input = base;
            set(&mut input, v);
            let err = pulse_radar(input).unwrap_err();
            assert_eq!(err, *exp);
            assert!(!err.to_string().is_empty());
        }
    }
    for (pw, prf) in [(1000.001, 1000.0), (1.0e308, 1.0e308), (2.0e-302, 1.0e308)] {
        let err = pulse_radar(PulseRadarInput {
            pulse_width_us: pw,
            prf_hz: prf,
            ..base
        })
        .unwrap_err();
        assert_eq!(err, PulseRadarError::DutyCycleExceedsUnity);
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(
        pulse_radar(PulseRadarInput {
            freq_ghz: 0.0,
            pulse_width_us: 2000.0,
            ..base
        })
        .unwrap_err(),
        PulseRadarError::InvalidFrequency
    );
}

#[test]
fn test_fspl_doubling_distance_adds_6db() {
    let fspl_1km = fspl_db(1000.0, 2.4e9);
    let fspl_2km = fspl_db(2000.0, 2.4e9);
    assert!(((fspl_2km - fspl_1km) - 6.020599913279624).abs() < 1e-9);
}

#[test]
fn test_thermal_noise_doubling_bandwidth_adds_3db() {
    let n1 = thermal_noise(NoiseInput {
        bandwidth_hz: 1.0e6,
        temperature_k: 290.0,
        noise_figure_db: 0.0,
    })
    .unwrap();
    let n2 = thermal_noise(NoiseInput {
        bandwidth_hz: 2.0e6,
        temperature_k: 290.0,
        noise_figure_db: 0.0,
    })
    .unwrap();
    assert!(((n2.thermal_noise_dbm - n1.thermal_noise_dbm) - 3.010299956639812).abs() < 1e-9);
}

#[test]
fn test_vswr_unity_gives_zero_reflection() {
    let out = vswr_mismatch(VswrInput { vswr: 1.0 }).unwrap();
    assert_eq!(out.reflection_coeff, 0.0);
    assert_eq!(out.mismatch_loss_db, 0.0);
}

#[test]
fn test_power_convert_zero_dbm_is_one_mw() {
    let out = power_convert(PowerInput {
        dbm: 0.0,
        impedance_ohm: 50.0,
    })
    .unwrap();
    assert!((out.watts - 1e-3).abs() < 1e-15);
    assert!((out.dbw + 30.0).abs() < 1e-12);
}
