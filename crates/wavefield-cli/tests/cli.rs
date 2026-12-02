use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_wavefield"))
        .args(args)
        .output()
        .expect("run wavefield")
}

#[test]
fn link_budget_json_output() {
    let out = run(&[
        "link-budget",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--tx-dbm",
        "20.0",
        "--json",
    ]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"fspl_db\":") && s.contains("\"rx_power_dbm\":"));
}

#[test]
fn array_json_and_invalid_usage() {
    let ok = run(&[
        "array",
        "--elements",
        "8",
        "--spacing-lambda",
        "0.5",
        "--steer-deg",
        "30",
        "--json",
    ]);
    assert!(ok.status.success());
    let s = String::from_utf8_lossy(&ok.stdout);
    assert!(s.contains("\"phase_shift_rad\":") && s.contains("\"steer_af_db\":"));
    let bad = run(&["unknown"]);
    assert!(!bad.status.success());
}

#[test]
fn fresnel_json_and_invalid_obstacle() {
    let ok = run(&[
        "fresnel",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--obstacle-dist-km",
        "0.5",
        "--obstacle-height-m",
        "1.0",
        "--json",
    ]);
    assert!(ok.status.success());
    let s = String::from_utf8_lossy(&ok.stdout);
    assert!(s.contains("\"r1_m\":") && s.contains("\"clear_60pct\":true"));
    let bad = run(&[
        "fresnel",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--obstacle-dist-km",
        "1.5",
        "--obstacle-height-m",
        "1.0",
    ]);
    assert!(!bad.status.success());
}

#[test]
fn link_budget_gains_loss_and_fade_margin_json() {
    let out = run(&[
        "link-budget",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--tx-dbm",
        "20.0",
        "--tx-gain-dbi",
        "6.0",
        "--rx-gain-dbi",
        "4.0",
        "--loss-db",
        "2.0",
        "--rx-sens-dbm",
        "-95.0",
        "--json",
    ]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"eirp_dbm\":26.0000") && s.contains("\"total_loss_db\":"));
    assert!(s.contains("\"fade_margin_db\":") && s.contains("\"link_viable\":true"));
}

#[test]
fn link_budget_text_non_viable_and_invalid_flags() {
    let weak = run(&[
        "link-budget",
        "--freq-ghz",
        "5.8",
        "--dist-km",
        "50.0",
        "--tx-dbm",
        "10.0",
    ]);
    assert!(weak.status.success());
    let s = String::from_utf8_lossy(&weak.stdout);
    assert!(s.contains("EIRP:") && s.contains("Fade Margin:") && s.contains("Viable: false"));
    assert!(!run(&[
        "link-budget",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--tx-dbm",
        "20",
        "--loss-db",
        "-1"
    ])
    .status
    .success());
    assert!(!run(&[
        "link-budget",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "1.0",
        "--tx-dbm",
        "20",
        "--rx-sens-dbm",
        "bad"
    ])
    .status
    .success());
}

#[test]
fn two_ray_json_output() {
    let out = run(&[
        "two-ray",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "5.0",
        "--tx-height-m",
        "10",
        "--rx-height-m",
        "2",
        "--tx-dbm",
        "20",
        "--json",
    ]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"crossover_dist_m\":") && s.contains("\"fspl_db\":"));
    assert!(s.contains("\"two_ray_loss_db\":") && s.contains("\"path_loss_db\":"));
    assert!(s.contains("\"rx_power_dbm\":") && s.contains("\"beyond_crossover\":true"));
}

#[test]
fn two_ray_text_pre_crossover() {
    let near = run(&[
        "two-ray",
        "--freq-ghz",
        "2.4",
        "--dist-km",
        "0.5",
        "--tx-height-m",
        "10",
        "--rx-height-m",
        "2",
        "--tx-dbm",
        "20",
    ]);
    assert!(near.status.success());
    let s = String::from_utf8_lossy(&near.stdout);
    assert!(
        s.contains("Crossover:")
            && s.contains("Path Loss:")
            && s.contains("Beyond Crossover: false")
    );
}

#[test]
fn two_ray_invalid_and_missing_flags() {
    for (h1, h2) in [("0", "2"), ("10", "-1"), ("bad", "2")] {
        assert!(!run(&[
            "two-ray",
            "--freq-ghz",
            "2.4",
            "--dist-km",
            "1",
            "--tx-height-m",
            h1,
            "--rx-height-m",
            h2,
            "--tx-dbm",
            "20",
        ])
        .status
        .success());
    }
    assert!(!run(&["two-ray", "--freq-ghz", "2.4", "--dist-km", "1"])
        .status
        .success());
}

#[test]
fn capacity_json_output() {
    let out = run(&[
        "capacity", "--bw-mhz", "20", "--rx-dbm", "-80", "--nf-db", "5", "--temp-k", "290",
        "--json",
    ]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"thermal_noise_dbm\":") && s.contains("\"total_noise_dbm\":"));
    assert!(s.contains("\"snr_db\":") && s.contains("\"snr_linear\":"));
    assert!(s.contains("\"capacity_bps\":") && s.contains("\"capacity_mbps\":"));
}

#[test]
fn capacity_text_with_defaults() {
    let out = run(&["capacity", "--bw-mhz", "10", "--rx-dbm", "-90"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("Thermal Noise:") && s.contains("Total Noise:"));
    assert!(s.contains("SNR:") && s.contains("Capacity:") && s.contains("Mbps"));
}

#[test]
fn capacity_invalid_and_missing_flags() {
    for args in [
        &["capacity", "--bw-mhz", "0", "--rx-dbm", "-80"][..],
        &[
            "capacity", "--bw-mhz", "20", "--rx-dbm", "-80", "--nf-db", "-1",
        ][..],
        &[
            "capacity", "--bw-mhz", "20", "--rx-dbm", "-80", "--temp-k", "0",
        ][..],
        &["capacity", "--bw-mhz", "bad", "--rx-dbm", "-80"][..],
        &["capacity", "--bw-mhz", "20"][..],
    ] {
        assert!(!run(args).status.success());
    }
}

#[test]
fn radar_json_and_text_outputs() {
    let json_out = run(&[
        "radar",
        "--freq-ghz",
        "10",
        "--tx-dbm",
        "60",
        "--gain-dbi",
        "30",
        "--rcs-m2",
        "1",
        "--min-rx-dbm",
        "-100",
        "--json",
    ]);
    assert!(json_out.status.success());
    let js = String::from_utf8_lossy(&json_out.stdout);
    assert!(js.contains("\"wavelength_m\":0.029979"));
    assert!(js.contains("\"max_range_m\":8203.5712") && js.contains("\"max_range_km\":8.2036"));

    let text_out = run(&[
        "radar",
        "--freq-ghz",
        "10",
        "--tx-dbm",
        "60",
        "--gain-dbi",
        "30",
        "--rcs-m2",
        "1",
        "--min-rx-dbm",
        "-100",
    ]);
    assert!(text_out.status.success());
    let ts = String::from_utf8_lossy(&text_out.stdout);
    assert!(ts.contains("Wavelength: 0.0300 m") && ts.contains("Max Range: 8.20 km (8203.57 m)"));
}

#[test]
fn radar_invalid_and_missing_flags() {
    for (f, tx, g, rcs) in [
        ("0", "60", "30", "1"),
        ("10", "60", "30", "-1"),
        ("10", "NaN", "30", "1"),
        ("10", "60", "bad", "1"),
    ] {
        assert!(!run(&[
            "radar",
            "--freq-ghz",
            f,
            "--tx-dbm",
            tx,
            "--gain-dbi",
            g,
            "--rcs-m2",
            rcs,
            "--min-rx-dbm",
            "-100",
        ])
        .status
        .success());
    }
    assert!(!run(&["radar", "--freq-ghz", "10", "--tx-dbm", "60"])
        .status
        .success());
}

#[test]
fn beam_json_and_text_outputs() {
    let json_out = run(&[
        "beam",
        "--elements",
        "8",
        "--spacing",
        "0.5",
        "--steer-deg",
        "30",
        "--eval-deg",
        "30",
        "--json",
    ]);
    assert!(json_out.status.success());
    let js = String::from_utf8_lossy(&json_out.stdout);
    assert!(js.contains("\"phase_shift_rad\":-1.570796"));
    assert!(js.contains("\"array_factor\":1.000000") && js.contains("\"array_factor_db\":0.0000"));
    assert!(js.contains("\"directivity_dbi\":9.0309") && js.contains("\"gain_dbi\":9.0309"));
    assert!(js.contains("\"hpbw_deg\":14.7341"));

    let text_out = run(&[
        "beam",
        "--elements",
        "8",
        "--spacing",
        "0.5",
        "--steer-deg",
        "0",
        "--eval-deg",
        "0",
    ]);
    assert!(text_out.status.success());
    let ts = String::from_utf8_lossy(&text_out.stdout);
    assert!(ts.contains("Phase Shift: 0.0000 rad | AF: 1.0000 (0.00 dB)"));
    assert!(ts.contains("Directivity: 9.03 dBi | Gain: 9.03 dBi | HPBW: 12.72 deg"));
}

#[test]
fn beam_invalid_and_missing_flags() {
    for (n, s, st, ev) in [
        ("0", "0.5", "0", "0"),
        ("8", "0", "0", "0"),
        ("8", "0.5", "95", "0"),
        ("8", "0.5", "0", "-91"),
        ("8", "bad", "0", "0"),
    ] {
        assert!(!run(&[
            "beam",
            "--elements",
            n,
            "--spacing",
            s,
            "--steer-deg",
            st,
            "--eval-deg",
            ev,
        ])
        .status
        .success());
    }
    assert!(!run(&["beam", "--elements", "8", "--spacing", "0.5"])
        .status
        .success());
}

#[test]
fn doppler_json_outputs() {
    let json_out = run(&[
        "doppler",
        "--freq-ghz",
        "2.4",
        "--velocity-mps",
        "30",
        "--json",
    ]);
    assert!(json_out.status.success());
    let js = String::from_utf8_lossy(&json_out.stdout);
    assert!(
        js.contains("\"wavelength_m\":0.124914") && js.contains("\"doppler_shift_hz\":240.1661")
    );
    assert!(
        js.contains("\"observed_freq_ghz\":2.400000240")
            && js.contains("\"coherence_time_s\":0.001761")
    );

    let zero_json = run(&[
        "doppler",
        "--freq-ghz",
        "2.4",
        "--velocity-mps",
        "30",
        "--angle-deg",
        "90",
        "--json",
    ]);
    assert!(zero_json.status.success());
    let zjs = String::from_utf8_lossy(&zero_json.stdout);
    assert!(
        zjs.contains("\"doppler_shift_hz\":0.0000") && zjs.contains("\"coherence_time_s\":null")
    );
}

#[test]
fn doppler_text_outputs() {
    let text_out = run(&[
        "doppler",
        "--freq-ghz",
        "10",
        "--velocity-mps",
        "-150",
        "--angle-deg",
        "60",
    ]);
    assert!(text_out.status.success());
    let ts = String::from_utf8_lossy(&text_out.stdout);
    assert!(ts.contains("Wavelength: 0.0300 m | Doppler Shift: -2501.73 Hz"));
    assert!(ts.contains("Observed Freq: 9.999997498 GHz | Coherence Time: 0.000169 s"));

    let zero_text = run(&["doppler", "--freq-ghz", "2.4", "--velocity-mps", "0"]);
    assert!(zero_text.status.success());
    let zts = String::from_utf8_lossy(&zero_text.stdout);
    assert!(zts.contains("Doppler Shift: 0.00 Hz") && zts.contains("Coherence Time: inf"));
}

#[test]
fn doppler_invalid_and_missing_flags() {
    for (f, v, a) in [
        ("0", "30", "0"),
        ("-2.4", "30", "0"),
        ("NaN", "30", "0"),
        ("2.4", "299792458", "0"),
        ("2.4", "-300000000", "0"),
        ("2.4", "bad", "0"),
        ("2.4", "30", "NaN"),
        ("2.4", "30", "bad"),
    ] {
        assert!(!run(&[
            "doppler",
            "--freq-ghz",
            f,
            "--velocity-mps",
            v,
            "--angle-deg",
            a,
        ])
        .status
        .success());
    }
    for missing in [
        &["doppler", "--freq-ghz", "2.4"][..],
        &["doppler", "--velocity-mps", "30"][..],
        &[
            "doppler",
            "--freq-ghz",
            "2.4",
            "--velocity-mps",
            "30",
            "--angle-deg",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn delay_spread_json_outputs() {
    let json_out = run(&[
        "delay-spread",
        "--delays-ns",
        "0,100",
        "--powers-db",
        "0,0",
        "--json",
    ]);
    assert!(json_out.status.success());
    let js = String::from_utf8_lossy(&json_out.stdout);
    assert!(js.contains("\"mean_excess_delay_ns\":50.0000"));
    assert!(js.contains("\"rms_delay_spread_ns\":50.0000"));
    assert!(js.contains("\"coherence_bw_50_hz\":4000000.0000"));
    assert!(js.contains("\"coherence_bw_90_hz\":400000.0000"));

    let single_json = run(&[
        "delay-spread",
        "--delays-ns",
        "10",
        "--powers-db",
        "-5",
        "--json",
    ]);
    assert!(single_json.status.success());
    let sjs = String::from_utf8_lossy(&single_json.stdout);
    assert!(sjs.contains("\"mean_excess_delay_ns\":10.0000"));
    assert!(sjs.contains("\"rms_delay_spread_ns\":0.0000"));
    assert!(
        sjs.contains("\"coherence_bw_50_hz\":null") && sjs.contains("\"coherence_bw_90_hz\":null")
    );
}

#[test]
fn delay_spread_text_outputs() {
    let text_out = run(&[
        "delay-spread",
        "--delays-ns",
        "0,50,150",
        "--powers-db",
        "0,-3,-10",
    ]);
    assert!(text_out.status.success());
    let ts = String::from_utf8_lossy(&text_out.stdout);
    assert!(ts.contains("Mean Excess Delay: 25.02 ns | RMS Delay Spread: 39.52 ns"));
    assert!(ts.contains("Coherence BW (50%): 5060770.66 Hz | Coherence BW (90%): 506077.07 Hz"));

    let single_text = run(&["delay-spread", "--delays-ns", "10", "--powers-db", "0"]);
    assert!(single_text.status.success());
    let sts = String::from_utf8_lossy(&single_text.stdout);
    assert!(sts.contains("Mean Excess Delay: 10.00 ns | RMS Delay Spread: 0.00 ns"));
    assert!(sts.contains("Coherence BW (50%): inf | Coherence BW (90%): inf"));
}

#[test]
fn delay_spread_invalid_and_missing_flags() {
    for (d, p) in [
        ("0,50", "0"),
        ("0,-1", "0,0"),
        ("0,NaN", "0,0"),
        ("0,50", "0,inf"),
        ("", "0"),
        ("0,", "0,0"),
        ("0,bad", "0,0"),
    ] {
        assert!(!run(&["delay-spread", "--delays-ns", d, "--powers-db", p])
            .status
            .success());
    }
    for missing in [
        &["delay-spread", "--delays-ns", "0,50"][..],
        &["delay-spread", "--powers-db", "0,-3"][..],
        &["delay-spread", "--delays-ns", "0,50", "--powers-db"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn diffraction_json_outputs() {
    let blocked = run(&[
        "diffraction",
        "--freq-ghz",
        "2.4",
        "--d1-km",
        "1",
        "--d2-km",
        "1",
        "--height-m",
        "5",
        "--json",
    ]);
    assert!(blocked.status.success());
    let bjs = String::from_utf8_lossy(&blocked.stdout);
    assert!(bjs.contains("\"wavelength_m\":0.124914"));
    assert!(bjs.contains("\"fresnel_v\":0.8947") && bjs.contains("\"loss_db\":13.2281"));

    let clear = run(&[
        "diffraction",
        "--freq-ghz",
        "2.4",
        "--d1-km",
        "1",
        "--d2-km",
        "1",
        "--height-m",
        "-5",
        "--json",
    ]);
    assert!(clear.status.success());
    let cjs = String::from_utf8_lossy(&clear.stdout);
    assert!(cjs.contains("\"fresnel_v\":-0.8947") && cjs.contains("\"loss_db\":0.0000"));
}

#[test]
fn diffraction_text_outputs() {
    let blocked = run(&[
        "diffraction",
        "--freq-ghz",
        "2.4",
        "--d1-km",
        "1",
        "--d2-km",
        "1",
        "--height-m",
        "5",
    ]);
    assert!(blocked.status.success());
    let bts = String::from_utf8_lossy(&blocked.stdout);
    assert!(bts.contains("Wavelength: 0.1249 m | Fresnel v: 0.8947 | Diffraction Loss: 13.23 dB"));

    let grazing = run(&[
        "diffraction",
        "--freq-ghz",
        "2.4",
        "--d1-km",
        "1",
        "--d2-km",
        "1",
        "--height-m",
        "0",
    ]);
    assert!(grazing.status.success());
    let gts = String::from_utf8_lossy(&grazing.stdout);
    assert!(gts.contains("Fresnel v: 0.0000 | Diffraction Loss: 6.03 dB"));
}

#[test]
fn diffraction_invalid_and_missing_flags() {
    for (f, d1, d2, h) in [
        ("0", "1", "1", "5"),
        ("2.4", "0", "1", "5"),
        ("2.4", "1", "-1", "5"),
        ("2.4", "1", "1", "NaN"),
        ("2.4", "1", "1", "inf"),
        ("bad", "1", "1", "5"),
    ] {
        let args = [
            "diffraction",
            "--freq-ghz",
            f,
            "--d1-km",
            d1,
            "--d2-km",
            d2,
            "--height-m",
            h,
        ];
        assert!(!run(&args).status.success());
    }
    let base = [
        "diffraction",
        "--freq-ghz",
        "2.4",
        "--d1-km",
        "1",
        "--d2-km",
        "1",
    ];
    for extra in [&[][..], &["--height-m"][..]] {
        let mut args = base.to_vec();
        args.extend_from_slice(extra);
        assert!(!run(&args).status.success());
    }
    assert!(
        !run(&["diffraction", "--freq-ghz", "2.4", "--height-m", "5"])
            .status
            .success()
    );
}

#[test]
fn cascade_json_outputs() {
    let chain = run(&[
        "cascade",
        "--gains-db",
        "20,-3,10",
        "--nfs-db",
        "1,3,10",
        "--json",
    ]);
    assert!(chain.status.success());
    let cjs = String::from_utf8_lossy(&chain.stdout);
    assert!(cjs.contains("\"total_gain_db\":27.0000"));
    assert!(cjs.contains("\"total_noise_factor\":1.448452"));
    assert!(
        cjs.contains("\"total_nf_db\":1.6090") && cjs.contains("\"equivalent_temp_k\":130.0510")
    );

    let ideal = run(&["cascade", "--gains-db", "15", "--nfs-db", "0", "--json"]);
    assert!(ideal.status.success());
    let ijs = String::from_utf8_lossy(&ideal.stdout);
    assert!(ijs.contains("\"total_gain_db\":15.0000"));
    assert!(ijs.contains("\"total_noise_factor\":1.000000"));
    assert!(ijs.contains("\"total_nf_db\":0.0000") && ijs.contains("\"equivalent_temp_k\":0.0000"));
}

#[test]
fn cascade_text_outputs() {
    let chain = run(&["cascade", "--gains-db", "20,-3,10", "--nfs-db", "1,3,10"]);
    assert!(chain.status.success());
    let cts = String::from_utf8_lossy(&chain.stdout);
    assert!(cts.contains("Total Gain: 27.00 dB | Total NF: 1.61 dB (1.4485 linear)"));
    assert!(cts.contains("Equivalent Noise Temp: 130.05 K"));

    let atten = run(&["cascade", "--gains-db", "-3,20", "--nfs-db", "3,1"]);
    assert!(atten.status.success());
    let ats = String::from_utf8_lossy(&atten.stdout);
    assert!(ats.contains("Total Gain: 17.00 dB | Total NF: 4.00 dB (2.5119 linear)"));
    assert!(ats.contains("Equivalent Noise Temp: 438.45 K"));
}

#[test]
fn cascade_invalid_and_missing_flags() {
    for (g, n) in [
        ("20,-3", "1"),
        ("20", "1,3"),
        ("20,10", "1,-0.5"),
        ("NaN,10", "1,3"),
        ("20,inf", "1,3"),
        ("20,10", "1,inf"),
        ("", "1"),
        ("20,", "1,3"),
        ("20,bad", "1,3"),
    ] {
        assert!(!run(&["cascade", "--gains-db", g, "--nfs-db", n])
            .status
            .success());
    }
    for missing in [
        &["cascade"][..],
        &["cascade", "--gains-db", "20,-3"][..],
        &["cascade", "--nfs-db", "1,3"][..],
        &["cascade", "--gains-db", "20,-3", "--nfs-db"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn polarization_json_outputs() {
    let tilted = run(&["polarization", "--tilt-deg", "45", "--json"]);
    assert!(tilted.status.success());
    let tjs = String::from_utf8_lossy(&tilted.stdout);
    assert!(tjs.contains("\"plf\":0.500000") && tjs.contains("\"loss_db\":3.0103"));

    let aligned = run(&["polarization", "--tilt-deg", "-0", "--json"]);
    assert!(aligned.status.success());
    let ajs = String::from_utf8_lossy(&aligned.stdout);
    assert!(ajs.contains("\"plf\":1.000000") && ajs.contains("\"loss_db\":0.0000"));

    let ortho = run(&["polarization", "--tilt-deg", "90", "--json"]);
    assert!(ortho.status.success());
    let ojs = String::from_utf8_lossy(&ortho.stdout);
    assert!(ojs.contains("\"plf\":0.000000") && ojs.contains("\"loss_db\":null"));
}

#[test]
fn polarization_text_outputs() {
    let tilted = run(&["polarization", "--tilt-deg", "-60"]);
    assert!(tilted.status.success());
    let tts = String::from_utf8_lossy(&tilted.stdout);
    assert!(tts.contains("PLF: 0.2500 | Polarization Loss: 6.02 dB"));

    let ortho = run(&["polarization", "--tilt-deg", "270"]);
    assert!(ortho.status.success());
    let ots = String::from_utf8_lossy(&ortho.stdout);
    assert!(ots.contains("PLF: 0.0000 | Polarization Loss: inf"));
}

#[test]
fn polarization_invalid_and_missing_flags() {
    for bad in ["NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["polarization", "--tilt-deg", bad]).status.success());
    }
    for missing in [&["polarization"][..], &["polarization", "--tilt-deg"][..]] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn skin_depth_json_outputs() {
    let cu = run(&[
        "skin-depth",
        "--freq-ghz",
        "1",
        "--conductivity",
        "5.96e7",
        "--json",
    ]);
    assert!(cu.status.success());
    let cjs = String::from_utf8_lossy(&cu.stdout);
    assert!(cjs.contains("\"skin_depth_m\":2.061565e-6"));
    assert!(
        cjs.contains("\"skin_depth_um\":2.0616")
            && cjs.contains("\"surface_resistance_ohm\":0.008139")
    );

    let steel = run(&[
        "skin-depth",
        "--freq-ghz",
        "1",
        "--conductivity",
        "1e7",
        "--mu-r",
        "100",
        "--json",
    ]);
    assert!(steel.status.success());
    let sjs = String::from_utf8_lossy(&steel.stdout);
    assert!(sjs.contains("\"skin_depth_m\":5.032921e-7"));
    assert!(
        sjs.contains("\"skin_depth_um\":0.5033")
            && sjs.contains("\"surface_resistance_ohm\":0.198692")
    );
}

#[test]
fn skin_depth_text_outputs() {
    let cu = run(&[
        "skin-depth",
        "--freq-ghz",
        "2.4",
        "--conductivity",
        "5.96e7",
    ]);
    assert!(cu.status.success());
    let cts = String::from_utf8_lossy(&cu.stdout);
    assert!(
        cts.contains("Skin Depth: 1.3307 um (1.330734e-6 m) | Surface Resistance: 0.012608 Ohm")
    );

    let steel = run(&[
        "skin-depth",
        "--freq-ghz",
        "1",
        "--conductivity",
        "1e7",
        "--mu-r",
        "100",
    ]);
    assert!(steel.status.success());
    let sts = String::from_utf8_lossy(&steel.stdout);
    assert!(
        sts.contains("Skin Depth: 0.5033 um (5.032921e-7 m) | Surface Resistance: 0.198692 Ohm")
    );
}

#[test]
fn skin_depth_invalid_and_missing_flags() {
    for (f, s, m) in [
        ("0", "5.96e7", "1"),
        ("-1", "5.96e7", "1"),
        ("NaN", "5.96e7", "1"),
        ("1", "0", "1"),
        ("1", "-5.96e7", "1"),
        ("1", "inf", "1"),
        ("1", "5.96e7", "0"),
        ("1", "5.96e7", "-2"),
        ("1", "5.96e7", "bad"),
        ("bad", "5.96e7", "1"),
    ] {
        assert!(!run(&[
            "skin-depth",
            "--freq-ghz",
            f,
            "--conductivity",
            s,
            "--mu-r",
            m,
        ])
        .status
        .success());
    }
    for missing in [
        &["skin-depth"][..],
        &["skin-depth", "--freq-ghz", "1"][..],
        &["skin-depth", "--conductivity", "5.96e7"][..],
        &[
            "skin-depth",
            "--freq-ghz",
            "1",
            "--conductivity",
            "5.96e7",
            "--mu-r",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn vswr_json_outputs() {
    let matched = run(&["vswr", "--vswr", "1.0", "--json"]);
    assert!(matched.status.success());
    let mjs = String::from_utf8_lossy(&matched.stdout);
    assert!(
        mjs.contains("\"reflection_coeff\":0.000000")
            && mjs.contains("\"reflected_power_ratio\":0.000000")
            && mjs.contains("\"transmitted_power_ratio\":1.000000")
    );
    assert!(mjs.contains("\"return_loss_db\":null") && mjs.contains("\"mismatch_loss_db\":0.0000"));

    let s15 = run(&["vswr", "--vswr", "1.5", "--json"]);
    assert!(s15.status.success());
    let js15 = String::from_utf8_lossy(&s15.stdout);
    assert!(
        js15.contains("\"reflection_coeff\":0.200000")
            && js15.contains("\"reflected_power_ratio\":0.040000")
            && js15.contains("\"transmitted_power_ratio\":0.960000")
    );
    assert!(
        js15.contains("\"return_loss_db\":13.9794") && js15.contains("\"mismatch_loss_db\":0.1773")
    );
}

#[test]
fn vswr_text_outputs() {
    let matched = run(&["vswr", "--vswr", "1"]);
    assert!(matched.status.success());
    let mts = String::from_utf8_lossy(&matched.stdout);
    assert!(mts.contains(
        "|Gamma|: 0.0000 | Reflected Power: 0.0000 | Transmitted Power: 1.0000 | Return Loss: inf | Mismatch Loss: 0.00 dB"
    ));

    let s30 = run(&["vswr", "--vswr", "3"]);
    assert!(s30.status.success());
    let ts30 = String::from_utf8_lossy(&s30.stdout);
    assert!(ts30.contains(
        "|Gamma|: 0.5000 | Reflected Power: 0.2500 | Transmitted Power: 0.7500 | Return Loss: 6.02 dB | Mismatch Loss: 1.25 dB"
    ));
}

#[test]
fn vswr_invalid_and_missing_flags() {
    for bad in ["0.99", "0", "-1", "NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["vswr", "--vswr", bad]).status.success());
    }
    for missing in [&["vswr"][..], &["vswr", "--vswr"][..]] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn rain_json_outputs() {
    let ka = run(&[
        "rain",
        "--freq-ghz",
        "28",
        "--rain-mm-hr",
        "25",
        "--dist-km",
        "2",
        "--json",
    ]);
    assert!(ka.status.success());
    let kjs = String::from_utf8_lossy(&ka.stdout);
    assert!(kjs.contains("\"k\":0.205091") && kjs.contains("\"alpha\":0.9679"));
    assert!(
        kjs.contains("\"specific_attenuation_db_per_km\":4.6236")
            && kjs.contains("\"total_loss_db\":9.2472")
    );

    let clear = run(&[
        "rain",
        "--freq-ghz",
        "28",
        "--rain-mm-hr",
        "0",
        "--dist-km",
        "2",
        "--json",
    ]);
    assert!(clear.status.success());
    let cjs = String::from_utf8_lossy(&clear.stdout);
    assert!(
        cjs.contains("\"specific_attenuation_db_per_km\":0.0000")
            && cjs.contains("\"total_loss_db\":0.0000")
    );
}

#[test]
fn rain_text_outputs() {
    let ku = run(&[
        "rain",
        "--freq-ghz",
        "12",
        "--rain-mm-hr",
        "25",
        "--dist-km",
        "5",
    ]);
    assert!(ku.status.success());
    let kts = String::from_utf8_lossy(&ku.stdout);
    assert!(kts.contains(
        "k: 0.023858 | alpha: 1.1825 | Specific Attenuation: 1.0731 dB/km | Total Rain Loss: 5.37 dB"
    ));

    let ka = run(&[
        "rain",
        "--freq-ghz",
        "28",
        "--rain-mm-hr",
        "25",
        "--dist-km",
        "2",
    ]);
    assert!(ka.status.success());
    let ats = String::from_utf8_lossy(&ka.stdout);
    assert!(ats.contains(
        "k: 0.205091 | alpha: 0.9679 | Specific Attenuation: 4.6236 dB/km | Total Rain Loss: 9.25 dB"
    ));
}

#[test]
fn rain_invalid_and_missing_flags() {
    for (f, r, d) in [
        ("0", "25", "2"),
        ("-1", "25", "2"),
        ("NaN", "25", "2"),
        ("28", "-0.1", "2"),
        ("28", "inf", "2"),
        ("28", "25", "0"),
        ("28", "25", "-2"),
        ("28", "25", "NaN"),
        ("bad", "25", "2"),
    ] {
        assert!(
            !run(&["rain", "--freq-ghz", f, "--rain-mm-hr", r, "--dist-km", d,])
                .status
                .success()
        );
    }
    for missing in [
        &["rain"][..],
        &["rain", "--freq-ghz", "28", "--rain-mm-hr", "25"][..],
        &["rain", "--freq-ghz", "28", "--dist-km", "2"][..],
        &["rain", "--rain-mm-hr", "25", "--dist-km", "2"][..],
        &[
            "rain",
            "--freq-ghz",
            "28",
            "--rain-mm-hr",
            "25",
            "--dist-km",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn gas_json_outputs() {
    let o2 = run(&["gas", "--freq-ghz", "60", "--dist-km", "2", "--json"]);
    assert!(o2.status.success());
    let ojs = String::from_utf8_lossy(&o2.stdout);
    assert!(ojs.contains("\"oxygen_db_per_km\":15.000000"));
    assert!(ojs.contains("\"water_vapor_db_per_km\":0.172853"));
    assert!(
        ojs.contains("\"specific_db_per_km\":15.172853")
            && ojs.contains("\"total_loss_db\":30.3457")
    );

    let dry = run(&[
        "gas",
        "--freq-ghz",
        "22.235",
        "--dist-km",
        "1",
        "--vapor-g-m3",
        "0",
        "--json",
    ]);
    assert!(dry.status.success());
    let djs = String::from_utf8_lossy(&dry.stdout);
    assert!(djs.contains("\"oxygen_db_per_km\":0.012662"));
    assert!(djs.contains("\"water_vapor_db_per_km\":0.000000"));
    assert!(
        djs.contains("\"specific_db_per_km\":0.012662") && djs.contains("\"total_loss_db\":0.0127")
    );
}

#[test]
fn gas_text_outputs() {
    let wv = run(&["gas", "--freq-ghz", "22.235", "--dist-km", "10"]);
    assert!(wv.status.success());
    let wts = String::from_utf8_lossy(&wv.stdout);
    assert!(wts.contains(
        "Oxygen: 0.0127 dB/km | Water Vapor: 0.1789 dB/km | Specific Attenuation: 0.1915 dB/km | Total Gas Loss: 1.92 dB"
    ));

    let o2 = run(&[
        "gas",
        "--freq-ghz",
        "60",
        "--dist-km",
        "2",
        "--vapor-g-m3",
        "15",
    ]);
    assert!(o2.status.success());
    let ots = String::from_utf8_lossy(&o2.stdout);
    assert!(ots.contains(
        "Oxygen: 15.0000 dB/km | Water Vapor: 0.4239 dB/km | Specific Attenuation: 15.4239 dB/km | Total Gas Loss: 30.85 dB"
    ));
}

#[test]
fn gas_invalid_and_missing_flags() {
    for (f, d, w) in [
        ("0", "2", "7.5"),
        ("-1", "2", "7.5"),
        ("NaN", "2", "7.5"),
        ("bad", "2", "7.5"),
        ("60", "0", "7.5"),
        ("60", "-2", "7.5"),
        ("60", "NaN", "7.5"),
        ("60", "2", "-0.1"),
        ("60", "2", "inf"),
        ("60", "2", "bad"),
    ] {
        assert!(
            !run(&["gas", "--freq-ghz", f, "--dist-km", d, "--vapor-g-m3", w])
                .status
                .success()
        );
    }
    for missing in [
        &["gas"][..],
        &["gas", "--freq-ghz", "60"][..],
        &["gas", "--dist-km", "2"][..],
        &["gas", "--freq-ghz", "60", "--dist-km"][..],
        &["gas", "--freq-ghz", "60", "--dist-km", "2", "--vapor-g-m3"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn slant_json_outputs() {
    let leo = run(&[
        "slant",
        "--altitude-km",
        "550",
        "--ground-km",
        "1000",
        "--json",
    ]);
    assert!(leo.status.success());
    let ljs = String::from_utf8_lossy(&leo.stdout);
    assert!(
        ljs.contains("\"slant_range_km\":1177.5399") && ljs.contains("\"elevation_deg\":23.2549")
    );
    assert!(
        ljs.contains("\"round_trip_delay_ms\":7.855701") && ljs.contains("\"above_horizon\":true")
    );

    let occ = run(&[
        "slant",
        "--altitude-km",
        "10",
        "--ground-km",
        "500",
        "--json",
    ]);
    assert!(occ.status.success());
    let ojs = String::from_utf8_lossy(&occ.stdout);
    assert!(
        ojs.contains("\"slant_range_km\":500.3638") && ojs.contains("\"elevation_deg\":-1.1040")
    );
    assert!(
        ojs.contains("\"round_trip_delay_ms\":3.338068") && ojs.contains("\"above_horizon\":false")
    );
}

#[test]
fn slant_text_outputs() {
    let zenith = run(&["slant", "--altitude-km", "550", "--ground-km", "0"]);
    assert!(zenith.status.success());
    let zts = String::from_utf8_lossy(&zenith.stdout);
    assert!(zts.contains(
        "Slant Range: 550.00 km | Elevation: 90.00 deg | Round-Trip Delay: 3.6692 ms | Above Horizon: true"
    ));

    let occ = run(&["slant", "--altitude-km", "10", "--ground-km", "500"]);
    assert!(occ.status.success());
    let ots = String::from_utf8_lossy(&occ.stdout);
    assert!(ots.contains(
        "Slant Range: 500.36 km | Elevation: -1.10 deg | Round-Trip Delay: 3.3381 ms | Above Horizon: false"
    ));
}

#[test]
fn slant_invalid_and_missing_flags() {
    for (a, g) in [
        ("0", "100"),
        ("-1", "100"),
        ("NaN", "100"),
        ("inf", "100"),
        ("bad", "100"),
        ("550", "-0.1"),
        ("550", "-10"),
        ("550", "NaN"),
        ("550", "inf"),
        ("550", "bad"),
    ] {
        assert!(!run(&["slant", "--altitude-km", a, "--ground-km", g])
            .status
            .success());
    }
    for missing in [
        &["slant"][..],
        &["slant", "--altitude-km", "550"][..],
        &["slant", "--ground-km", "100"][..],
        &["slant", "--altitude-km", "550", "--ground-km"][..],
        &["slant", "--ground-km", "100", "--altitude-km"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn aperture_json_outputs() {
    let dish = run(&["aperture", "--freq-ghz", "10", "--gain-dbi", "30", "--json"]);
    assert!(dish.status.success());
    let djs = String::from_utf8_lossy(&dish.stdout);
    assert!(
        djs.contains("\"wavelength_m\":0.029979") && djs.contains("\"gain_linear\":1000.000000")
    );
    assert!(
        djs.contains("\"effective_area_m2\":0.071521")
            && djs.contains("\"equivalent_diameter_m\":0.301766")
    );

    let lossy = run(&[
        "aperture",
        "--freq-ghz",
        "2.4",
        "--gain-dbi",
        "-3",
        "--json",
    ]);
    assert!(lossy.status.success());
    let ljs = String::from_utf8_lossy(&lossy.stdout);
    assert!(ljs.contains("\"wavelength_m\":0.124914") && ljs.contains("\"gain_linear\":0.501187"));
    assert!(
        ljs.contains("\"effective_area_m2\":0.000622")
            && ljs.contains("\"equivalent_diameter_m\":0.028149")
    );
}

#[test]
fn aperture_text_outputs() {
    let dish = run(&["aperture", "--freq-ghz", "10", "--gain-dbi", "30"]);
    assert!(dish.status.success());
    let dts = String::from_utf8_lossy(&dish.stdout);
    assert!(dts.contains(
        "Wavelength: 0.0300 m | Gain: 1000.0000 linear | Effective Area: 0.071521 m^2 | Equivalent Diameter: 0.3018 m"
    ));

    let iso = run(&["aperture", "--freq-ghz", "1", "--gain-dbi", "0"]);
    assert!(iso.status.success());
    let its = String::from_utf8_lossy(&iso.stdout);
    assert!(its.contains(
        "Wavelength: 0.2998 m | Gain: 1.0000 linear | Effective Area: 0.007152 m^2 | Equivalent Diameter: 0.0954 m"
    ));
}

#[test]
fn aperture_invalid_and_missing_flags() {
    for (f, g) in [
        ("0", "30"),
        ("-1", "30"),
        ("NaN", "30"),
        ("inf", "30"),
        ("bad", "30"),
        ("10", "NaN"),
        ("10", "inf"),
        ("10", "-inf"),
        ("10", "bad"),
    ] {
        assert!(!run(&["aperture", "--freq-ghz", f, "--gain-dbi", g])
            .status
            .success());
    }
    for missing in [
        &["aperture"][..],
        &["aperture", "--freq-ghz", "10"][..],
        &["aperture", "--gain-dbi", "30"][..],
        &["aperture", "--freq-ghz", "10", "--gain-dbi"][..],
        &["aperture", "--gain-dbi", "30", "--freq-ghz"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn dish_json_outputs() {
    let xband = run(&["dish", "--diameter-m", "1", "--freq-ghz", "10", "--json"]);
    assert!(xband.status.success());
    let xjs = String::from_utf8_lossy(&xband.stdout);
    assert!(
        xjs.contains("\"wavelength_m\":0.029979") && xjs.contains("\"gain_linear\":6039.778740")
    );
    assert!(xjs.contains("\"gain_dbi\":37.8102") && xjs.contains("\"beamwidth_3db_deg\":2.0985"));

    let sband = run(&[
        "dish",
        "--diameter-m",
        "2.4",
        "--freq-ghz",
        "2.4",
        "--efficiency",
        "0.65",
        "--json",
    ]);
    assert!(sband.status.success());
    let sjs = String::from_utf8_lossy(&sband.stdout);
    assert!(
        sjs.contains("\"wavelength_m\":0.124914") && sjs.contains("\"gain_linear\":2368.190655")
    );
    assert!(sjs.contains("\"gain_dbi\":33.7442") && sjs.contains("\"beamwidth_3db_deg\":3.6433"));
}

#[test]
fn dish_text_outputs() {
    let xband = run(&["dish", "--diameter-m", "1", "--freq-ghz", "10"]);
    assert!(xband.status.success());
    let xts = String::from_utf8_lossy(&xband.stdout);
    assert!(xts.contains(
        "Wavelength: 0.0300 m | Gain: 37.81 dBi (6039.7787 linear) | 3dB Beamwidth: 2.10 deg"
    ));

    let kuband = run(&[
        "dish",
        "--diameter-m",
        "0.6",
        "--freq-ghz",
        "12",
        "--efficiency",
        "0.55",
    ]);
    assert!(kuband.status.success());
    let kts = String::from_utf8_lossy(&kuband.stdout);
    assert!(kts.contains(
        "Wavelength: 0.0250 m | Gain: 34.96 dBi (3131.0213 linear) | 3dB Beamwidth: 2.91 deg"
    ));
}

#[test]
fn dish_invalid_and_missing_flags() {
    for (d, f, e) in [
        ("0", "10", "0.55"),
        ("-1", "10", "0.55"),
        ("NaN", "10", "0.55"),
        ("inf", "10", "0.55"),
        ("bad", "10", "0.55"),
        ("1", "0", "0.55"),
        ("1", "-2", "0.55"),
        ("1", "NaN", "0.55"),
        ("1", "10", "0"),
        ("1", "10", "-0.1"),
        ("1", "10", "1.01"),
        ("1", "10", "inf"),
        ("1", "10", "bad"),
    ] {
        assert!(!run(&[
            "dish",
            "--diameter-m",
            d,
            "--freq-ghz",
            f,
            "--efficiency",
            e
        ])
        .status
        .success());
    }
    for missing in [
        &["dish"][..],
        &["dish", "--diameter-m", "1"][..],
        &["dish", "--freq-ghz", "10"][..],
        &["dish", "--diameter-m", "1", "--freq-ghz"][..],
        &[
            "dish",
            "--diameter-m",
            "1",
            "--freq-ghz",
            "10",
            "--efficiency",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn horizon_json_outputs() {
    let std = run(&[
        "horizon",
        "--tx-height-m",
        "30",
        "--rx-height-m",
        "2",
        "--json",
    ]);
    assert!(std.status.success());
    let sjs = String::from_utf8_lossy(&std.stdout);
    assert!(
        sjs.contains("\"effective_radius_km\":8494.6667")
            && sjs.contains("\"tx_horizon_km\":22.5761")
    );
    assert!(sjs.contains("\"rx_horizon_km\":5.8291") && sjs.contains("\"max_los_km\":28.4052"));

    let geom = run(&[
        "horizon",
        "--tx-height-m",
        "100",
        "--rx-height-m",
        "100",
        "--k-factor",
        "1",
        "--json",
    ]);
    assert!(geom.status.success());
    let gjs = String::from_utf8_lossy(&geom.stdout);
    assert!(
        gjs.contains("\"effective_radius_km\":6371.0000")
            && gjs.contains("\"tx_horizon_km\":35.6961")
    );
    assert!(gjs.contains("\"rx_horizon_km\":35.6961") && gjs.contains("\"max_los_km\":71.3922"));
}

#[test]
fn horizon_text_outputs() {
    let std = run(&["horizon", "--tx-height-m", "50", "--rx-height-m", "10"]);
    assert!(std.status.success());
    let sts = String::from_utf8_lossy(&std.stdout);
    assert!(sts.contains(
        "Effective Radius: 8494.67 km | Tx Horizon: 29.15 km | Rx Horizon: 13.03 km | Max LOS: 42.18 km"
    ));

    let super_ref = run(&[
        "horizon",
        "--tx-height-m",
        "30",
        "--rx-height-m",
        "2",
        "--k-factor",
        "2",
    ]);
    assert!(super_ref.status.success());
    let rts = String::from_utf8_lossy(&super_ref.stdout);
    assert!(rts.contains(
        "Effective Radius: 12742.00 km | Tx Horizon: 27.65 km | Rx Horizon: 7.14 km | Max LOS: 34.79 km"
    ));
}

#[test]
fn horizon_invalid_and_missing_flags() {
    for (tx, rx, k) in [
        ("-0.1", "2", "1.3333"),
        ("NaN", "2", "1.3333"),
        ("inf", "2", "1.3333"),
        ("bad", "2", "1.3333"),
        ("30", "-0.1", "1.3333"),
        ("30", "NaN", "1.3333"),
        ("30", "-inf", "1.3333"),
        ("30", "bad", "1.3333"),
        ("30", "2", "0"),
        ("30", "2", "-1"),
        ("30", "2", "NaN"),
        ("30", "2", "inf"),
        ("30", "2", "bad"),
    ] {
        assert!(!run(&[
            "horizon",
            "--tx-height-m",
            tx,
            "--rx-height-m",
            rx,
            "--k-factor",
            k,
        ])
        .status
        .success());
    }
    for missing in [
        &["horizon"][..],
        &["horizon", "--tx-height-m", "30"][..],
        &["horizon", "--rx-height-m", "2"][..],
        &["horizon", "--tx-height-m", "30", "--rx-height-m"][..],
        &[
            "horizon",
            "--tx-height-m",
            "30",
            "--rx-height-m",
            "2",
            "--k-factor",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn eirp_json_outputs() {
    let default_loss = run(&["eirp", "--tx-dbm", "20", "--gain-dbi", "10", "--json"]);
    assert!(default_loss.status.success());
    let djs = String::from_utf8_lossy(&default_loss.stdout);
    assert!(djs.contains("\"eirp_dbm\":30.0000") && djs.contains("\"eirp_watts\":1.000000"));
    assert!(djs.contains("\"erp_dbm\":27.8500"));

    let with_loss = run(&[
        "eirp",
        "--tx-dbm",
        "20",
        "--loss-db",
        "2",
        "--gain-dbi",
        "6",
        "--json",
    ]);
    assert!(with_loss.status.success());
    let wjs = String::from_utf8_lossy(&with_loss.stdout);
    assert!(wjs.contains("\"eirp_dbm\":24.0000") && wjs.contains("\"eirp_watts\":0.251189"));
    assert!(wjs.contains("\"erp_dbm\":21.8500"));
}

#[test]
fn eirp_text_outputs() {
    let one_watt = run(&["eirp", "--tx-dbm", "20", "--gain-dbi", "10"]);
    assert!(one_watt.status.success());
    let ots = String::from_utf8_lossy(&one_watt.stdout);
    assert!(ots.contains("EIRP: 30.00 dBm (1.0000 W) | ERP: 27.85 dBm"));

    let low_power = run(&[
        "eirp",
        "--tx-dbm",
        "10",
        "--loss-db",
        "3",
        "--gain-dbi",
        "-2",
    ]);
    assert!(low_power.status.success());
    let lts = String::from_utf8_lossy(&low_power.stdout);
    assert!(lts.contains("EIRP: 5.00 dBm (0.0032 W) | ERP: 2.85 dBm"));
}

#[test]
fn eirp_invalid_and_missing_flags() {
    for (p, l, g) in [
        ("NaN", "0", "10"),
        ("inf", "0", "10"),
        ("-inf", "0", "10"),
        ("bad", "0", "10"),
        ("20", "-0.1", "10"),
        ("20", "NaN", "10"),
        ("20", "inf", "10"),
        ("20", "bad", "10"),
        ("20", "0", "NaN"),
        ("20", "0", "inf"),
        ("20", "0", "-inf"),
        ("20", "0", "bad"),
    ] {
        assert!(
            !run(&["eirp", "--tx-dbm", p, "--loss-db", l, "--gain-dbi", g])
                .status
                .success()
        );
    }
    for missing in [
        &["eirp"][..],
        &["eirp", "--tx-dbm", "20"][..],
        &["eirp", "--gain-dbi", "10"][..],
        &["eirp", "--tx-dbm", "20", "--gain-dbi"][..],
        &["eirp", "--tx-dbm", "20", "--gain-dbi", "10", "--loss-db"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn band_json_outputs() {
    let wifi = run(&["band", "--freq-ghz", "2.4", "--json"]);
    assert!(wifi.status.success());
    let wjs = String::from_utf8_lossy(&wifi.stdout);
    assert!(wjs.contains("\"wavelength_m\":0.124914") && wjs.contains("\"period_ns\":0.416667"));
    assert!(wjs.contains("\"ieee_band\":\"S\"") && wjs.contains("\"itu_band\":\"UHF\""));

    let mmw = run(&["band", "--freq-ghz", "60", "--json"]);
    assert!(mmw.status.success());
    let mjs = String::from_utf8_lossy(&mmw.stdout);
    assert!(mjs.contains("\"wavelength_m\":0.004997") && mjs.contains("\"period_ns\":0.016667"));
    assert!(mjs.contains("\"ieee_band\":\"V\"") && mjs.contains("\"itu_band\":\"EHF\""));
}

#[test]
fn band_text_outputs() {
    let x_band = run(&["band", "--freq-ghz", "10"]);
    assert!(x_band.status.success());
    let xts = String::from_utf8_lossy(&x_band.stdout);
    assert!(xts.contains("Wavelength: 0.0300 m | Period: 0.1000 ns | IEEE Band: X | ITU Band: SHF"));

    let vhf = run(&["band", "--freq-ghz", "0.144"]);
    assert!(vhf.status.success());
    let vts = String::from_utf8_lossy(&vhf.stdout);
    assert!(
        vts.contains("Wavelength: 2.0819 m | Period: 6.9444 ns | IEEE Band: VHF | ITU Band: VHF")
    );
}

#[test]
fn band_invalid_and_missing_flags() {
    for bad in ["0", "-2.4", "NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["band", "--freq-ghz", bad]).status.success());
    }
    for missing in [&["band"][..], &["band", "--freq-ghz"][..]] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn noise_json_outputs() {
    let ref_hz = run(&["noise", "--bw-hz", "1", "--json"]);
    assert!(ref_hz.status.success());
    let rjs = String::from_utf8_lossy(&ref_hz.stdout);
    assert!(
        rjs.contains("\"thermal_noise_watts\":4.003882e-21")
            && rjs.contains("\"thermal_noise_dbm\":-173.9752")
            && rjs.contains("\"effective_noise_dbm\":-173.9752")
    );

    let rx = run(&[
        "noise", "--bw-hz", "1e6", "--temp-k", "300", "--nf-db", "3", "--json",
    ]);
    assert!(rx.status.success());
    let xjs = String::from_utf8_lossy(&rx.stdout);
    assert!(
        xjs.contains("\"thermal_noise_watts\":4.141947e-15")
            && xjs.contains("\"thermal_noise_dbm\":-113.8280")
            && xjs.contains("\"effective_noise_dbm\":-110.8280")
    );
}

#[test]
fn noise_text_outputs() {
    let ref_hz = run(&["noise", "--bw-hz", "1"]);
    assert!(ref_hz.status.success());
    let rts = String::from_utf8_lossy(&ref_hz.stdout);
    assert!(
        rts.contains("Thermal Noise: -173.98 dBm (4.003882e-21 W) | Effective Noise: -173.98 dBm")
    );

    let wifi = run(&["noise", "--bw-hz", "20e6", "--nf-db", "5"]);
    assert!(wifi.status.success());
    let wts = String::from_utf8_lossy(&wifi.stdout);
    assert!(
        wts.contains("Thermal Noise: -100.96 dBm (8.007764e-14 W) | Effective Noise: -95.96 dBm")
    );
}

#[test]
fn noise_invalid_and_missing_flags() {
    for (bw, t, nf) in [
        ("0", "290", "0"),
        ("-1e6", "290", "0"),
        ("NaN", "290", "0"),
        ("inf", "290", "0"),
        ("bad", "290", "0"),
        ("1e6", "0", "0"),
        ("1e6", "-290", "0"),
        ("1e6", "NaN", "0"),
        ("1e6", "inf", "0"),
        ("1e6", "bad", "0"),
        ("1e6", "290", "-0.1"),
        ("1e6", "290", "NaN"),
        ("1e6", "290", "inf"),
        ("1e6", "290", "bad"),
    ] {
        assert!(
            !run(&["noise", "--bw-hz", bw, "--temp-k", t, "--nf-db", nf])
                .status
                .success()
        );
    }
    for missing in [
        &["noise"][..],
        &["noise", "--bw-hz"][..],
        &["noise", "--bw-hz", "1e6", "--temp-k"][..],
        &["noise", "--bw-hz", "1e6", "--nf-db"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn waveguide_json_outputs() {
    let prop = run(&[
        "waveguide",
        "--width-mm",
        "22.86",
        "--freq-ghz",
        "10",
        "--json",
    ]);
    assert!(prop.status.success());
    let pjs = String::from_utf8_lossy(&prop.stdout);
    assert!(
        pjs.contains("\"cutoff_freq_ghz\":6.5571")
            && pjs.contains("\"propagating\":true")
            && pjs.contains("\"guide_wavelength_mm\":39.7071")
            && pjs.contains("\"wave_impedance_ohm\":498.9744")
    );

    let cut = run(&[
        "waveguide",
        "--width-mm",
        "22.86",
        "--freq-ghz",
        "5",
        "--json",
    ]);
    assert!(cut.status.success());
    let cjs = String::from_utf8_lossy(&cut.stdout);
    assert!(
        cjs.contains("\"cutoff_freq_ghz\":6.5571")
            && cjs.contains("\"propagating\":false")
            && cjs.contains("\"guide_wavelength_mm\":null")
            && cjs.contains("\"wave_impedance_ohm\":null")
    );
}

#[test]
fn waveguide_text_outputs() {
    let prop = run(&["waveguide", "--width-mm", "22.86", "--freq-ghz", "10"]);
    assert!(prop.status.success());
    let pts = String::from_utf8_lossy(&prop.stdout);
    assert!(pts.contains(
        "Cutoff: 6.5571 GHz | Propagating: true | Guide Wavelength: 39.7071 mm | Wave Impedance: 498.97 Ohm"
    ));

    let cut = run(&["waveguide", "--width-mm", "22.86", "--freq-ghz", "5"]);
    assert!(cut.status.success());
    let cts = String::from_utf8_lossy(&cut.stdout);
    assert!(cts.contains(
        "Cutoff: 6.5571 GHz | Propagating: false | Guide Wavelength: n/a | Wave Impedance: n/a"
    ));
}

#[test]
fn waveguide_invalid_and_missing_flags() {
    for (w, f) in [
        ("0", "10"),
        ("-22.86", "10"),
        ("NaN", "10"),
        ("inf", "10"),
        ("bad", "10"),
        ("22.86", "0"),
        ("22.86", "-10"),
        ("22.86", "NaN"),
        ("22.86", "inf"),
        ("22.86", "bad"),
    ] {
        assert!(!run(&["waveguide", "--width-mm", w, "--freq-ghz", f])
            .status
            .success());
    }
    for missing in [
        &["waveguide"][..],
        &["waveguide", "--width-mm"][..],
        &["waveguide", "--width-mm", "22.86"][..],
        &["waveguide", "--freq-ghz", "10"][..],
        &["waveguide", "--width-mm", "22.86", "--freq-ghz"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn coax_json_outputs() {
    let ptfe = run(&["coax", "--inner-mm", "0.9", "--outer-mm", "2.95", "--json"]);
    assert!(ptfe.status.success());
    let pjs = String::from_utf8_lossy(&ptfe.stdout);
    assert!(
        pjs.contains("\"impedance_ohm\":49.1193")
            && pjs.contains("\"velocity_factor\":0.690066")
            && pjs.contains("\"delay_ns_per_m\":4.8338")
            && pjs.contains("\"te11_cutoff_ghz\":34.2082")
    );

    let air = run(&[
        "coax",
        "--inner-mm",
        "3.04",
        "--outer-mm",
        "7.0",
        "--er",
        "1.0",
        "--json",
    ]);
    assert!(air.status.success());
    let ajs = String::from_utf8_lossy(&air.stdout);
    assert!(
        ajs.contains("\"impedance_ohm\":50.0085")
            && ajs.contains("\"velocity_factor\":1.000000")
            && ajs.contains("\"delay_ns_per_m\":3.3356")
            && ajs.contains("\"te11_cutoff_ghz\":19.0093")
    );
}

#[test]
fn coax_text_outputs() {
    let ptfe = run(&["coax", "--inner-mm", "0.9", "--outer-mm", "2.95"]);
    assert!(ptfe.status.success());
    let pts = String::from_utf8_lossy(&ptfe.stdout);
    assert!(pts.contains(
        "Impedance: 49.12 Ohm | Velocity Factor: 0.6901 | Delay: 4.8338 ns/m | TE11 Cutoff: 34.2082 GHz"
    ));

    let air = run(&[
        "coax",
        "--inner-mm",
        "3.04",
        "--outer-mm",
        "7.0",
        "--er",
        "1.0",
    ]);
    assert!(air.status.success());
    let ats = String::from_utf8_lossy(&air.stdout);
    assert!(ats.contains(
        "Impedance: 50.01 Ohm | Velocity Factor: 1.0000 | Delay: 3.3356 ns/m | TE11 Cutoff: 19.0093 GHz"
    ));
}

#[test]
fn coax_invalid_and_missing_flags() {
    for (i, o, e) in [
        ("0", "2.95", "2.1"),
        ("-0.9", "2.95", "2.1"),
        ("NaN", "2.95", "2.1"),
        ("bad", "2.95", "2.1"),
        ("0.9", "0.9", "2.1"),
        ("0.9", "0.5", "2.1"),
        ("0.9", "inf", "2.1"),
        ("0.9", "bad", "2.1"),
        ("0.9", "2.95", "0.99"),
        ("0.9", "2.95", "NaN"),
        ("0.9", "2.95", "inf"),
        ("0.9", "2.95", "bad"),
    ] {
        assert!(!run(&["coax", "--inner-mm", i, "--outer-mm", o, "--er", e])
            .status
            .success());
    }
    for missing in [
        &["coax"][..],
        &["coax", "--inner-mm"][..],
        &["coax", "--inner-mm", "0.9"][..],
        &["coax", "--outer-mm", "2.95"][..],
        &["coax", "--inner-mm", "0.9", "--outer-mm"][..],
        &["coax", "--inner-mm", "0.9", "--outer-mm", "2.95", "--er"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn microstrip_json_outputs() {
    let fr4 = run(&[
        "microstrip",
        "--width-mm",
        "3.0",
        "--height-mm",
        "1.6",
        "--json",
    ]);
    assert!(fr4.status.success());
    let fjs = String::from_utf8_lossy(&fr4.stdout);
    assert!(
        fjs.contains("\"effective_permittivity\":3.3249")
            && fjs.contains("\"impedance_ohm\":50.8206")
            && fjs.contains("\"velocity_factor\":0.548414")
            && fjs.contains("\"delay_ns_per_m\":6.0823")
    );

    let rogers = run(&[
        "microstrip",
        "--width-mm",
        "0.5",
        "--height-mm",
        "0.762",
        "--er",
        "3.48",
        "--json",
    ]);
    assert!(rogers.status.success());
    let rjs = String::from_utf8_lossy(&rogers.stdout);
    assert!(
        rjs.contains("\"effective_permittivity\":2.5282")
            && rjs.contains("\"impedance_ohm\":94.8714")
            && rjs.contains("\"velocity_factor\":0.628917")
            && rjs.contains("\"delay_ns_per_m\":5.3038")
    );
}

#[test]
fn microstrip_text_outputs() {
    let fr4 = run(&["microstrip", "--width-mm", "3.0", "--height-mm", "1.6"]);
    assert!(fr4.status.success());
    let fts = String::from_utf8_lossy(&fr4.stdout);
    assert!(fts.contains(
        "Effective Permittivity: 3.3249 | Impedance: 50.82 Ohm | Velocity Factor: 0.5484 | Delay: 6.0823 ns/m"
    ));

    let narrow = run(&[
        "microstrip",
        "--width-mm",
        "0.8",
        "--height-mm",
        "1.6",
        "--er",
        "4.4",
    ]);
    assert!(narrow.status.success());
    let nts = String::from_utf8_lossy(&narrow.stdout);
    assert!(nts.contains(
        "Effective Permittivity: 3.0570 | Impedance: 95.41 Ohm | Velocity Factor: 0.5719 | Delay: 5.8321 ns/m"
    ));
}

#[test]
fn microstrip_invalid_and_missing_flags() {
    for (w, h, e) in [
        ("0", "1.6", "4.4"),
        ("-3.0", "1.6", "4.4"),
        ("NaN", "1.6", "4.4"),
        ("bad", "1.6", "4.4"),
        ("3.0", "0", "4.4"),
        ("3.0", "-1.6", "4.4"),
        ("3.0", "inf", "4.4"),
        ("3.0", "bad", "4.4"),
        ("3.0", "1.6", "0.99"),
        ("3.0", "1.6", "NaN"),
        ("3.0", "1.6", "inf"),
        ("3.0", "1.6", "bad"),
    ] {
        assert!(
            !run(&["microstrip", "--width-mm", w, "--height-mm", h, "--er", e])
                .status
                .success()
        );
    }
    for missing in [
        &["microstrip"][..],
        &["microstrip", "--width-mm"][..],
        &["microstrip", "--width-mm", "3.0"][..],
        &["microstrip", "--height-mm", "1.6"][..],
        &["microstrip", "--width-mm", "3.0", "--height-mm"][..],
        &[
            "microstrip",
            "--width-mm",
            "3.0",
            "--height-mm",
            "1.6",
            "--er",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn qwave_json_outputs() {
    let air = run(&[
        "qwave",
        "--z-source",
        "50",
        "--z-load",
        "100",
        "--freq-ghz",
        "2.4",
        "--json",
    ]);
    assert!(air.status.success());
    let ajs = String::from_utf8_lossy(&air.stdout);
    assert!(
        ajs.contains("\"z_quarter_ohm\":70.7107")
            && ajs.contains("\"quarter_wavelength_mm\":31.2284")
            && ajs.contains("\"swr_1_5_bandwidth_pct\":78.3653")
    );

    let diel = run(&[
        "qwave",
        "--z-source",
        "50",
        "--z-load",
        "200",
        "--freq-ghz",
        "10",
        "--er",
        "4.0",
        "--json",
    ]);
    assert!(diel.status.success());
    let djs = String::from_utf8_lossy(&diel.stdout);
    assert!(
        djs.contains("\"z_quarter_ohm\":100.0000")
            && djs.contains("\"quarter_wavelength_mm\":3.7474")
            && djs.contains("\"swr_1_5_bandwidth_pct\":35.0959")
    );
}

#[test]
fn qwave_text_outputs() {
    let air = run(&[
        "qwave",
        "--z-source",
        "50",
        "--z-load",
        "100",
        "--freq-ghz",
        "2.4",
    ]);
    assert!(air.status.success());
    let ats = String::from_utf8_lossy(&air.stdout);
    assert!(ats.contains("Quarter-Wave Zq: 70.71 Ohm | Length: 31.2284 mm | SWR<=1.5 BW: 78.37%"));

    let matched = run(&[
        "qwave",
        "--z-source",
        "50",
        "--z-load",
        "50",
        "--freq-ghz",
        "2.4",
        "--er",
        "2.2",
    ]);
    assert!(matched.status.success());
    let mts = String::from_utf8_lossy(&matched.stdout);
    assert!(mts.contains("Quarter-Wave Zq: 50.00 Ohm | Length: 21.0542 mm | SWR<=1.5 BW: 0.00%"));
}

#[test]
fn qwave_invalid_flags() {
    for (zs, zl, f, e) in [
        ("0", "100", "2.4", "1"),
        ("-50", "100", "2.4", "1"),
        ("NaN", "100", "2.4", "1"),
        ("bad", "100", "2.4", "1"),
        ("50", "0", "2.4", "1"),
        ("50", "-100", "2.4", "1"),
        ("50", "inf", "2.4", "1"),
        ("50", "bad", "2.4", "1"),
        ("50", "100", "0", "1"),
        ("50", "100", "-2.4", "1"),
        ("50", "100", "NaN", "1"),
        ("50", "100", "bad", "1"),
        ("50", "100", "2.4", "0.99"),
        ("50", "100", "2.4", "NaN"),
        ("50", "100", "2.4", "inf"),
        ("50", "100", "2.4", "bad"),
    ] {
        let out = run(&[
            "qwave",
            "--z-source",
            zs,
            "--z-load",
            zl,
            "--freq-ghz",
            f,
            "--er",
            e,
        ]);
        assert!(!out.status.success());
    }
}

#[test]
fn qwave_missing_flags() {
    for missing in [
        &["qwave"][..],
        &["qwave", "--z-source", "50"][..],
        &["qwave", "--z-load", "100"][..],
        &["qwave", "--freq-ghz", "2.4"][..],
        &["qwave", "--z-source", "50", "--z-load", "100"][..],
        &["qwave", "--z-source", "50", "--z-load", "100", "--freq-ghz"][..],
        &[
            "qwave",
            "--z-source",
            "50",
            "--z-load",
            "100",
            "--freq-ghz",
            "2.4",
            "--er",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn brewster_json_outputs() {
    let air_glass = run(&["brewster", "--er1", "1", "--er2", "2.25", "--json"]);
    assert!(air_glass.status.success());
    let ags = String::from_utf8_lossy(&air_glass.stdout);
    assert!(
        ags.contains("\"brewster_deg\":56.3099")
            && ags.contains("\"refractive_index_1\":1.0000")
            && ags.contains("\"refractive_index_2\":1.5000")
            && ags.contains("\"critical_deg\":null")
    );

    let glass_air = run(&["brewster", "--er1", "2.25", "--er2", "1", "--json"]);
    assert!(glass_air.status.success());
    let gas = String::from_utf8_lossy(&glass_air.stdout);
    assert!(
        gas.contains("\"brewster_deg\":33.6901")
            && gas.contains("\"refractive_index_1\":1.5000")
            && gas.contains("\"refractive_index_2\":1.0000")
            && gas.contains("\"critical_deg\":41.8103")
    );
}

#[test]
fn brewster_text_outputs() {
    let air_glass = run(&["brewster", "--er1", "1", "--er2", "2.25"]);
    assert!(air_glass.status.success());
    let ags = String::from_utf8_lossy(&air_glass.stdout);
    assert!(
        ags.contains("Brewster Angle: 56.3099 deg | n1: 1.0000 | n2: 1.5000 | Critical Angle: n/a")
    );

    let glass_air = run(&["brewster", "--er1", "2.25", "--er2", "1"]);
    assert!(glass_air.status.success());
    let gas = String::from_utf8_lossy(&glass_air.stdout);
    assert!(gas.contains(
        "Brewster Angle: 33.6901 deg | n1: 1.5000 | n2: 1.0000 | Critical Angle: 41.8103 deg"
    ));
}

#[test]
fn brewster_invalid_flags() {
    for (e1, e2) in [
        ("0.99", "2.25"),
        ("0", "2.25"),
        ("-1", "2.25"),
        ("NaN", "2.25"),
        ("inf", "2.25"),
        ("bad", "2.25"),
        ("2.25", "0.99"),
        ("2.25", "0"),
        ("2.25", "-1"),
        ("2.25", "NaN"),
        ("2.25", "inf"),
        ("2.25", "bad"),
    ] {
        assert!(!run(&["brewster", "--er1", e1, "--er2", e2])
            .status
            .success());
    }
}

#[test]
fn brewster_missing_flags() {
    for missing in [
        &["brewster"][..],
        &["brewster", "--er1"][..],
        &["brewster", "--er1", "1.0"][..],
        &["brewster", "--er2", "2.25"][..],
        &["brewster", "--er1", "1.0", "--er2"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn snell_json_outputs() {
    let refract = run(&[
        "snell",
        "--er1",
        "1",
        "--er2",
        "2.25",
        "--incident-deg",
        "30",
        "--json",
    ]);
    assert!(refract.status.success());
    let rjs = String::from_utf8_lossy(&refract.stdout);
    assert!(
        rjs.contains("\"transmitted_deg\":19.4712")
            && rjs.contains("\"total_internal_reflection\":false")
            && rjs.contains("\"gamma_te_mag\":0.240408")
            && rjs.contains("\"gamma_tm_mag\":0.158900")
    );

    let tir = run(&[
        "snell",
        "--er1",
        "2.25",
        "--er2",
        "1",
        "--incident-deg",
        "45",
        "--json",
    ]);
    assert!(tir.status.success());
    let tjs = String::from_utf8_lossy(&tir.stdout);
    assert!(
        tjs.contains("\"transmitted_deg\":null")
            && tjs.contains("\"total_internal_reflection\":true")
            && tjs.contains("\"gamma_te_mag\":1.000000")
            && tjs.contains("\"gamma_tm_mag\":1.000000")
    );
}

#[test]
fn snell_text_outputs() {
    let refract = run(&[
        "snell",
        "--er1",
        "1",
        "--er2",
        "2.25",
        "--incident-deg",
        "30",
    ]);
    assert!(refract.status.success());
    let rts = String::from_utf8_lossy(&refract.stdout);
    assert!(rts.contains(
        "Transmitted Angle: 19.4712 deg | TIR: false | |Gamma_TE|: 0.2404 | |Gamma_TM|: 0.1589"
    ));

    let tir = run(&[
        "snell",
        "--er1",
        "2.25",
        "--er2",
        "1",
        "--incident-deg",
        "45",
    ]);
    assert!(tir.status.success());
    let tts = String::from_utf8_lossy(&tir.stdout);
    assert!(tts
        .contains("Transmitted Angle: n/a | TIR: true | |Gamma_TE|: 1.0000 | |Gamma_TM|: 1.0000"));
}

#[test]
fn snell_invalid_flags() {
    for (e1, e2, a) in [
        ("0.99", "2.25", "30"),
        ("-1", "2.25", "30"),
        ("NaN", "2.25", "30"),
        ("bad", "2.25", "30"),
        ("1", "0.99", "30"),
        ("1", "inf", "30"),
        ("1", "bad", "30"),
        ("1", "2.25", "-0.1"),
        ("1", "2.25", "90.1"),
        ("1", "2.25", "NaN"),
        ("1", "2.25", "inf"),
        ("1", "2.25", "bad"),
    ] {
        assert!(
            !run(&["snell", "--er1", e1, "--er2", e2, "--incident-deg", a])
                .status
                .success()
        );
    }
}

#[test]
fn snell_missing_flags() {
    for missing in [
        &["snell"][..],
        &["snell", "--er1", "1"][..],
        &["snell", "--er1", "1", "--er2", "2.25"][..],
        &["snell", "--er2", "2.25", "--incident-deg", "30"][..],
        &["snell", "--er1", "1", "--er2", "2.25", "--incident-deg"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn pad_json_outputs() {
    let pi = run(&["pad", "--topology", "pi", "--atten-db", "20", "--json"]);
    assert!(pi.status.success());
    let pjs = String::from_utf8_lossy(&pi.stdout);
    assert!(pjs.contains("\"r_series_ohm\":247.5000") && pjs.contains("\"r_shunt_ohm\":61.1111"));

    let tee = run(&[
        "pad",
        "--topology",
        "tee",
        "--atten-db",
        "20",
        "--z0-ohm",
        "75",
        "--json",
    ]);
    assert!(tee.status.success());
    let tjs = String::from_utf8_lossy(&tee.stdout);
    assert!(tjs.contains("\"r_series_ohm\":61.3636") && tjs.contains("\"r_shunt_ohm\":15.1515"));
}

#[test]
fn pad_text_outputs() {
    let pi = run(&["pad", "--topology", "pi", "--atten-db", "20"]);
    assert!(pi.status.success());
    let pts = String::from_utf8_lossy(&pi.stdout);
    assert!(pts.contains("Topology: pi | Series R: 247.5000 Ohm | Shunt R: 61.1111 Ohm"));

    let tee = run(&[
        "pad",
        "--topology",
        "tee",
        "--atten-db",
        "20",
        "--z0-ohm",
        "75",
    ]);
    assert!(tee.status.success());
    let tts = String::from_utf8_lossy(&tee.stdout);
    assert!(tts.contains("Topology: tee | Series R: 61.3636 Ohm | Shunt R: 15.1515 Ohm"));
}

#[test]
fn pad_invalid_flags() {
    for (topo, a, z) in [
        ("l", "20", "50"),
        ("bad", "20", "50"),
        ("", "20", "50"),
        ("pi", "0", "50"),
        ("pi", "-6", "50"),
        ("pi", "NaN", "50"),
        ("pi", "inf", "50"),
        ("pi", "bad", "50"),
        ("tee", "20", "0"),
        ("tee", "20", "-50"),
        ("tee", "20", "NaN"),
        ("tee", "20", "inf"),
        ("tee", "20", "bad"),
    ] {
        assert!(
            !run(&["pad", "--topology", topo, "--atten-db", a, "--z0-ohm", z])
                .status
                .success()
        );
    }
}

#[test]
fn pad_missing_flags() {
    for missing in [
        &["pad"][..],
        &["pad", "--topology"][..],
        &["pad", "--topology", "pi"][..],
        &["pad", "--atten-db", "20"][..],
        &["pad", "--topology", "pi", "--atten-db"][..],
        &["pad", "--topology", "pi", "--atten-db", "20", "--z0-ohm"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn lmatch_json_outputs() {
    let up = run(&[
        "lmatch",
        "--r-source",
        "50",
        "--r-load",
        "100",
        "--freq-ghz",
        "2.4",
        "--json",
    ]);
    assert!(up.status.success());
    let ujs = String::from_utf8_lossy(&up.stdout);
    assert!(
        ujs.contains("\"q_factor\":1.0000")
            && ujs.contains("\"shunt_across_load\":true")
            && ujs.contains("\"x_series_ohm\":50.0000")
            && ujs.contains("\"b_shunt_siemens\":0.010000")
            && ujs.contains("\"series_inductance_nh\":3.3157")
            && ujs.contains("\"shunt_capacitance_pf\":0.6631")
    );

    let down = run(&[
        "lmatch",
        "--r-source",
        "450",
        "--r-load",
        "50",
        "--freq-ghz",
        "0.915",
        "--json",
    ]);
    assert!(down.status.success());
    let djs = String::from_utf8_lossy(&down.stdout);
    assert!(
        djs.contains("\"q_factor\":2.8284")
            && djs.contains("\"shunt_across_load\":false")
            && djs.contains("\"x_series_ohm\":141.4214")
            && djs.contains("\"b_shunt_siemens\":0.006285")
            && djs.contains("\"series_inductance_nh\":24.5988")
            && djs.contains("\"shunt_capacitance_pf\":1.0933")
    );
}

#[test]
fn lmatch_text_outputs() {
    let up = run(&[
        "lmatch",
        "--r-source",
        "50",
        "--r-load",
        "100",
        "--freq-ghz",
        "2.4",
    ]);
    assert!(up.status.success());
    let uts = String::from_utf8_lossy(&up.stdout);
    assert!(uts.contains(
        "Q: 1.0000 | Shunt: load | Series X: 50.0000 Ohm (3.3157 nH) | Shunt B: 0.010000 S (0.6631 pF)"
    ));

    let down = run(&[
        "lmatch",
        "--r-source",
        "450",
        "--r-load",
        "50",
        "--freq-ghz",
        "0.915",
    ]);
    assert!(down.status.success());
    let dts = String::from_utf8_lossy(&down.stdout);
    assert!(dts.contains(
        "Q: 2.8284 | Shunt: source | Series X: 141.4214 Ohm (24.5988 nH) | Shunt B: 0.006285 S (1.0933 pF)"
    ));

    let matched = run(&[
        "lmatch",
        "--r-source",
        "50",
        "--r-load",
        "50",
        "--freq-ghz",
        "2.4",
    ]);
    assert!(matched.status.success());
    let mts = String::from_utf8_lossy(&matched.stdout);
    assert!(mts.contains(
        "Q: 0.0000 | Shunt: load | Series X: 0.0000 Ohm (0.0000 nH) | Shunt B: 0.000000 S (0.0000 pF)"
    ));
}

#[test]
fn lmatch_invalid_flags() {
    for (rs, rl, f) in [
        ("0", "100", "2.4"),
        ("-50", "100", "2.4"),
        ("NaN", "100", "2.4"),
        ("inf", "100", "2.4"),
        ("bad", "100", "2.4"),
        ("50", "0", "2.4"),
        ("50", "-100", "2.4"),
        ("50", "NaN", "2.4"),
        ("50", "inf", "2.4"),
        ("50", "bad", "2.4"),
        ("50", "100", "0"),
        ("50", "100", "-2.4"),
        ("50", "100", "NaN"),
        ("50", "100", "inf"),
        ("50", "100", "bad"),
    ] {
        assert!(
            !run(&["lmatch", "--r-source", rs, "--r-load", rl, "--freq-ghz", f])
                .status
                .success()
        );
    }
}

#[test]
fn lmatch_missing_flags() {
    for missing in [
        &["lmatch"][..],
        &["lmatch", "--r-source"][..],
        &["lmatch", "--r-source", "50"][..],
        &["lmatch", "--r-load", "100"][..],
        &["lmatch", "--freq-ghz", "2.4"][..],
        &["lmatch", "--r-source", "50", "--r-load", "100"][..],
        &[
            "lmatch",
            "--r-source",
            "50",
            "--r-load",
            "100",
            "--freq-ghz",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn g_over_t_json_outputs() {
    let std_rx = run(&["g-over-t", "--gain-dbi", "30", "--nf-db", "10", "--json"]);
    assert!(std_rx.status.success());
    let sjs = String::from_utf8_lossy(&std_rx.stdout);
    assert!(
        sjs.contains("\"receiver_temp_k\":2610.0000")
            && sjs.contains("\"system_temp_k\":2900.0000")
            && sjs.contains("\"g_over_t_db_per_k\":-4.6240")
    );

    let dish = run(&[
        "g-over-t",
        "--gain-dbi",
        "40",
        "--nf-db",
        "1",
        "--ant-temp-k",
        "50",
        "--json",
    ]);
    assert!(dish.status.success());
    let djs = String::from_utf8_lossy(&dish.stdout);
    assert!(
        djs.contains("\"receiver_temp_k\":75.0884")
            && djs.contains("\"system_temp_k\":125.0884")
            && djs.contains("\"g_over_t_db_per_k\":19.0278")
    );
}

#[test]
fn g_over_t_text_outputs() {
    let std_rx = run(&["g-over-t", "--gain-dbi", "30", "--nf-db", "10"]);
    assert!(std_rx.status.success());
    let sts = String::from_utf8_lossy(&std_rx.stdout);
    assert!(sts.contains("Receiver Temp: 2610.00 K | System Temp: 2900.00 K | G/T: -4.62 dB/K"));

    let dish = run(&[
        "g-over-t",
        "--gain-dbi",
        "40",
        "--nf-db",
        "1",
        "--ant-temp-k",
        "50",
    ]);
    assert!(dish.status.success());
    let dts = String::from_utf8_lossy(&dish.stdout);
    assert!(dts.contains("Receiver Temp: 75.09 K | System Temp: 125.09 K | G/T: 19.03 dB/K"));

    let ideal = run(&["g-over-t", "--gain-dbi", "20", "--nf-db", "0"]);
    assert!(ideal.status.success());
    let its = String::from_utf8_lossy(&ideal.stdout);
    assert!(its.contains("Receiver Temp: 0.00 K | System Temp: 290.00 K | G/T: -4.62 dB/K"));
}

#[test]
fn g_over_t_invalid_flags() {
    for (g, nf, ta) in [
        ("NaN", "1", "290"),
        ("inf", "1", "290"),
        ("-inf", "1", "290"),
        ("bad", "1", "290"),
        ("30", "-0.1", "290"),
        ("30", "NaN", "290"),
        ("30", "inf", "290"),
        ("30", "bad", "290"),
        ("30", "1", "0"),
        ("30", "1", "-290"),
        ("30", "1", "NaN"),
        ("30", "1", "inf"),
        ("30", "1", "bad"),
    ] {
        assert!(!run(&[
            "g-over-t",
            "--gain-dbi",
            g,
            "--nf-db",
            nf,
            "--ant-temp-k",
            ta
        ])
        .status
        .success());
    }
}

#[test]
fn g_over_t_missing_flags() {
    for missing in [
        &["g-over-t"][..],
        &["g-over-t", "--gain-dbi"][..],
        &["g-over-t", "--gain-dbi", "30"][..],
        &["g-over-t", "--nf-db", "1"][..],
        &["g-over-t", "--gain-dbi", "30", "--nf-db"][..],
        &[
            "g-over-t",
            "--gain-dbi",
            "30",
            "--nf-db",
            "1",
            "--ant-temp-k",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn stub_json_outputs() {
    let pozar = run(&["stub", "--r-load", "60", "--x-load", "-80", "--json"]);
    assert!(pozar.status.success());
    let pjs = String::from_utf8_lossy(&pozar.stdout);
    assert!(pjs.contains("\"d_lambda\":0.110423") && pjs.contains("\"open_stub_lambda\":0.344975"));

    let z75 = run(&[
        "stub", "--r-load", "150", "--x-load", "75", "--z0-ohm", "75", "--json",
    ]);
    assert!(z75.status.success());
    let zjs = String::from_utf8_lossy(&z75.stdout);
    assert!(zjs.contains("\"d_lambda\":0.198792") && zjs.contains("\"open_stub_lambda\":0.375000"));
}

#[test]
fn stub_text_outputs() {
    let pozar = run(&["stub", "--r-load", "60", "--x-load", "-80"]);
    assert!(pozar.status.success());
    let pts = String::from_utf8_lossy(&pozar.stdout);
    assert!(pts.contains("Stub Distance: 0.1104 lambda | Open Stub Length: 0.3450 lambda"));

    let g1 = run(&["stub", "--r-load", "25", "--x-load", "25"]);
    assert!(g1.status.success());
    let gts = String::from_utf8_lossy(&g1.stdout);
    assert!(gts.contains("Stub Distance: 0.0000 lambda | Open Stub Length: 0.1250 lambda"));

    let matched = run(&["stub", "--r-load", "75", "--x-load", "0", "--z0-ohm", "75"]);
    assert!(matched.status.success());
    let mts = String::from_utf8_lossy(&matched.stdout);
    assert!(mts.contains("Stub Distance: 0.0000 lambda | Open Stub Length: 0.0000 lambda"));
}

#[test]
fn stub_invalid_flags() {
    for (r, x, z) in [
        ("0", "0", "50"),
        ("-50", "0", "50"),
        ("NaN", "0", "50"),
        ("inf", "0", "50"),
        ("bad", "0", "50"),
        ("50", "NaN", "50"),
        ("50", "inf", "50"),
        ("50", "-inf", "50"),
        ("50", "bad", "50"),
        ("50", "0", "0"),
        ("50", "0", "-50"),
        ("50", "0", "NaN"),
        ("50", "0", "inf"),
        ("50", "0", "bad"),
    ] {
        assert!(!run(&["stub", "--r-load", r, "--x-load", x, "--z0-ohm", z])
            .status
            .success());
    }
}

#[test]
fn stub_missing_flags() {
    for missing in [
        &["stub"][..],
        &["stub", "--r-load"][..],
        &["stub", "--r-load", "60"][..],
        &["stub", "--x-load", "-80"][..],
        &["stub", "--r-load", "60", "--x-load"][..],
        &["stub", "--r-load", "60", "--x-load", "-80", "--z0-ohm"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn s11_json_outputs() {
    let open = run(&["s11", "--s11-db", "0", "--json"]);
    assert!(open.status.success());
    let ojs = String::from_utf8_lossy(&open.stdout);
    assert!(
        ojs.contains("\"reflection_coeff\":1.000000")
            && ojs.contains("\"vswr\":null")
            && ojs.contains("\"reflected_power_pct\":100.0000")
            && ojs.contains("\"transmitted_power_pct\":0.0000")
            && ojs.contains("\"return_loss_db\":0.0000")
    );

    let r20 = run(&["s11", "--s11-db", "-20", "--json"]);
    assert!(r20.status.success());
    let rjs = String::from_utf8_lossy(&r20.stdout);
    assert!(
        rjs.contains("\"reflection_coeff\":0.100000")
            && rjs.contains("\"vswr\":1.2222")
            && rjs.contains("\"reflected_power_pct\":1.0000")
            && rjs.contains("\"transmitted_power_pct\":99.0000")
            && rjs.contains("\"return_loss_db\":20.0000")
    );
}

#[test]
fn s11_text_outputs() {
    let open = run(&["s11", "--s11-db", "0"]);
    assert!(open.status.success());
    let ots = String::from_utf8_lossy(&open.stdout);
    assert!(ots.contains(
        "|Gamma|: 1.0000 | VSWR: inf | Reflected Power: 100.00% | Transmitted Power: 0.00% | Return Loss: 0.00 dB"
    ));

    let r10 = run(&["s11", "--s11-db", "-10"]);
    assert!(r10.status.success());
    let rts = String::from_utf8_lossy(&r10.stdout);
    assert!(rts.contains(
        "|Gamma|: 0.3162 | VSWR: 1.9250 | Reflected Power: 10.00% | Transmitted Power: 90.00% | Return Loss: 10.00 dB"
    ));
}

#[test]
fn s11_invalid_and_missing_flags() {
    for bad in ["0.001", "1", "NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["s11", "--s11-db", bad]).status.success());
    }
    for missing in [&["s11"][..], &["s11", "--s11-db"][..]] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn power_json_outputs() {
    let w1 = run(&["power", "--dbm", "30", "--json"]);
    assert!(w1.status.success());
    let s1 = String::from_utf8_lossy(&w1.stdout);
    assert!(
        s1.contains("\"watts\":1.000000e0")
            && s1.contains("\"dbw\":0.0000")
            && s1.contains("\"vrms\":7.071068e0")
            && s1.contains("\"dbv\":16.9897")
    );

    let z75 = run(&["power", "--dbm", "0", "--z0-ohm", "75", "--json"]);
    assert!(z75.status.success());
    let s75 = String::from_utf8_lossy(&z75.stdout);
    assert!(
        s75.contains("\"watts\":1.000000e-3")
            && s75.contains("\"dbw\":-30.0000")
            && s75.contains("\"vrms\":2.738613e-1")
            && s75.contains("\"dbv\":-11.2494")
    );

    let under = run(&["power", "--dbm", "-4000", "--json"]);
    assert!(under.status.success());
    let su = String::from_utf8_lossy(&under.stdout);
    assert!(su.contains("\"vrms\":0.000000e0") && su.contains("\"dbv\":null"));
}

#[test]
fn power_text_outputs() {
    let w1 = run(&["power", "--dbm", "30"]);
    assert!(w1.status.success());
    let s1 = String::from_utf8_lossy(&w1.stdout);
    assert!(s1.contains("Power: 1.000000e0 W (0.00 dBW) | Vrms: 7.071068e0 V | dBV: 16.99 dBV"));

    let under = run(&["power", "--dbm", "-4000"]);
    assert!(under.status.success());
    let su = String::from_utf8_lossy(&under.stdout);
    assert!(su.contains("Power: 0.000000e0 W (-4030.00 dBW) | Vrms: 0.000000e0 V | dBV: n/a"));
}

#[test]
fn power_invalid_and_missing_flags() {
    for bad in ["NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["power", "--dbm", bad]).status.success());
    }
    for bad_z in ["0", "-0", "-50", "NaN", "inf", "-inf", "bad", ""] {
        assert!(!run(&["power", "--dbm", "0", "--z0-ohm", bad_z])
            .status
            .success());
    }
    for missing in [
        &["power"][..],
        &["power", "--dbm"][..],
        &["power", "--z0-ohm", "50"][..],
        &["power", "--dbm", "0", "--z0-ohm"][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn fresnel_zone_json_outputs() {
    let def = run(&[
        "fresnel-zone",
        "--freq-ghz",
        "6",
        "--d1-km",
        "10",
        "--d2-km",
        "10",
        "--json",
    ]);
    assert!(def.status.success());
    let s1 = String::from_utf8_lossy(&def.stdout);
    assert!(
        s1.contains("\"radius_m\":15.8059")
            && s1.contains("\"clearance_60_m\":9.4836")
            && s1.contains("\"earth_bulge_m\":5.8860")
    );

    let custom = run(&[
        "fresnel-zone",
        "--freq-ghz",
        "11",
        "--d1-km",
        "5",
        "--d2-km",
        "15",
        "--zone",
        "2",
        "--k-factor",
        "1",
        "--json",
    ]);
    assert!(custom.status.success());
    let s2 = String::from_utf8_lossy(&custom.stdout);
    assert!(
        s2.contains("\"radius_m\":14.2970")
            && s2.contains("\"clearance_60_m\":8.5782")
            && s2.contains("\"earth_bulge_m\":5.8860")
    );
}

#[test]
fn fresnel_zone_text_outputs() {
    let def = run(&[
        "fresnel-zone",
        "--freq-ghz",
        "6",
        "--d1-km",
        "10",
        "--d2-km",
        "10",
    ]);
    assert!(def.status.success());
    let s1 = String::from_utf8_lossy(&def.stdout);
    assert!(s1.contains("Fresnel Radius: 15.81 m | 60% Clearance: 9.48 m | Earth Bulge: 5.89 m"));

    let z4 = run(&[
        "fresnel-zone",
        "--freq-ghz",
        "6",
        "--d1-km",
        "10",
        "--d2-km",
        "10",
        "--zone",
        "4",
    ]);
    assert!(z4.status.success());
    let s2 = String::from_utf8_lossy(&z4.stdout);
    assert!(s2.contains("Fresnel Radius: 31.61 m | 60% Clearance: 18.97 m | Earth Bulge: 5.89 m"));
}

#[test]
fn fresnel_zone_invalid_flags() {
    for (f, d1, d2, z, k) in [
        ("0", "10", "10", "1", "1.3333"),
        ("-1", "10", "10", "1", "1.3333"),
        ("NaN", "10", "10", "1", "1.3333"),
        ("bad", "10", "10", "1", "1.3333"),
        ("6", "0", "10", "1", "1.3333"),
        ("6", "inf", "10", "1", "1.3333"),
        ("6", "10", "-1", "1", "1.3333"),
        ("6", "10", "bad", "1", "1.3333"),
        ("6", "10", "10", "0", "1.3333"),
        ("6", "10", "10", "1.5", "1.3333"),
        ("6", "10", "10", "1", "0"),
        ("6", "10", "10", "1", "-inf"),
        ("6", "10", "10", "1", "bad"),
    ] {
        let args = [
            "fresnel-zone",
            "--freq-ghz",
            f,
            "--d1-km",
            d1,
            "--d2-km",
            d2,
            "--zone",
            z,
            "--k-factor",
            k,
        ];
        assert!(!run(&args).status.success());
    }
}

#[test]
fn fresnel_zone_missing_flags() {
    for missing in [
        &["fresnel-zone"][..],
        &["fresnel-zone", "--freq-ghz", "6"][..],
        &["fresnel-zone", "--freq-ghz", "6", "--d1-km", "10"][..],
        &[
            "fresnel-zone",
            "--freq-ghz",
            "6",
            "--d1-km",
            "10",
            "--d2-km",
        ][..],
        &[
            "fresnel-zone",
            "--freq-ghz",
            "6",
            "--d1-km",
            "10",
            "--d2-km",
            "10",
            "--zone",
        ][..],
        &[
            "fresnel-zone",
            "--freq-ghz",
            "6",
            "--d1-km",
            "10",
            "--d2-km",
            "10",
            "--k-factor",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}

#[test]
fn pulse_radar_json_outputs() {
    let xband = run(&[
        "pulse-radar",
        "--freq-ghz",
        "10",
        "--prf-hz",
        "1000",
        "--pulse-us",
        "10",
        "--peak-w",
        "100000",
        "--json",
    ]);
    assert!(xband.status.success());
    let xs = String::from_utf8_lossy(&xband.stdout);
    assert!(
        xs.contains("\"wavelength_m\":0.029979")
            && xs.contains("\"pri_us\":1000.0000")
            && xs.contains("\"unambiguous_range_km\":149.8962")
            && xs.contains("\"unambiguous_velocity_mps\":7.4948")
            && xs.contains("\"duty_cycle\":0.010000")
            && xs.contains("\"avg_power_w\":1000.0000")
    );

    let sband = run(&[
        "pulse-radar",
        "--freq-ghz",
        "3",
        "--prf-hz",
        "2500",
        "--pulse-us",
        "2",
        "--peak-w",
        "50000",
        "--json",
    ]);
    assert!(sband.status.success());
    let ss = String::from_utf8_lossy(&sband.stdout);
    assert!(
        ss.contains("\"wavelength_m\":0.099931")
            && ss.contains("\"pri_us\":400.0000")
            && ss.contains("\"unambiguous_range_km\":59.9585")
            && ss.contains("\"unambiguous_velocity_mps\":62.4568")
            && ss.contains("\"duty_cycle\":0.005000")
            && ss.contains("\"avg_power_w\":250.0000")
    );
}

#[test]
fn pulse_radar_text_outputs() {
    let xband = run(&[
        "pulse-radar",
        "--freq-ghz",
        "10",
        "--prf-hz",
        "1000",
        "--pulse-us",
        "10",
        "--peak-w",
        "100000",
    ]);
    assert!(xband.status.success());
    let xs = String::from_utf8_lossy(&xband.stdout);
    assert!(xs.contains(
        "Wavelength: 0.0300 m | PRI: 1000.00 us | Unambiguous Range: 149.90 km | Unambiguous Velocity: 7.49 m/s | Duty Cycle: 0.0100 | Avg Power: 1000.00 W"
    ));

    let sband = run(&[
        "pulse-radar",
        "--freq-ghz",
        "3",
        "--prf-hz",
        "2500",
        "--pulse-us",
        "2",
        "--peak-w",
        "50000",
    ]);
    assert!(sband.status.success());
    let ss = String::from_utf8_lossy(&sband.stdout);
    assert!(ss.contains(
        "Wavelength: 0.0999 m | PRI: 400.00 us | Unambiguous Range: 59.96 km | Unambiguous Velocity: 62.46 m/s | Duty Cycle: 0.0050 | Avg Power: 250.00 W"
    ));
}

#[test]
fn pulse_radar_invalid_flags() {
    for (f, p, w, pw) in [
        ("0", "1000", "10", "100000"),
        ("-10", "1000", "10", "100000"),
        ("NaN", "1000", "10", "100000"),
        ("bad", "1000", "10", "100000"),
        ("10", "0", "10", "100000"),
        ("10", "inf", "10", "100000"),
        ("10", "1000", "0", "100000"),
        ("10", "1000", "-1", "100000"),
        ("10", "1000", "10", "0"),
        ("10", "1000", "10", "-inf"),
        ("10", "1000", "1001", "100000"),
        ("10", "1000", "10", "bad"),
    ] {
        let args = [
            "pulse-radar",
            "--freq-ghz",
            f,
            "--prf-hz",
            p,
            "--pulse-us",
            w,
            "--peak-w",
            pw,
        ];
        assert!(!run(&args).status.success());
    }
}

#[test]
fn pulse_radar_missing_flags() {
    for missing in [
        &["pulse-radar"][..],
        &["pulse-radar", "--freq-ghz", "10"][..],
        &["pulse-radar", "--freq-ghz", "10", "--prf-hz", "1000"][..],
        &[
            "pulse-radar",
            "--freq-ghz",
            "10",
            "--prf-hz",
            "1000",
            "--pulse-us",
            "10",
        ][..],
        &[
            "pulse-radar",
            "--freq-ghz",
            "10",
            "--prf-hz",
            "1000",
            "--pulse-us",
            "10",
            "--peak-w",
        ][..],
    ] {
        assert!(!run(missing).status.success());
    }
}
