use prism_protocol::AppConfig;
use prism_sim_harness::{
    DEFAULT_SOAK_SEED, MAX_SIM_DURATION_MS, MAX_SIM_TICKS, SOAK_12H_DURATION_MS, SimError,
    SimScenario, SoakConfig, run_chaos_soak, run_named_scenario,
};

fn resolve_soak_seed() -> u64 {
    match std::env::var("PRISM_SOAK_SEED") {
        Ok(raw) => {
            let trimmed = raw.trim();
            if let Some(hex) = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
            {
                u64::from_str_radix(hex, 16).unwrap_or(DEFAULT_SOAK_SEED)
            } else {
                trimmed.parse::<u64>().unwrap_or(DEFAULT_SOAK_SEED)
            }
        }
        Err(_) => DEFAULT_SOAK_SEED,
    }
}

#[test]
fn soak_12h_full_chaos_matrix_zero_stuck_keys() {
    let seed = resolve_soak_seed();
    let report = run_chaos_soak(SoakConfig {
        seed,
        duration_ms: SOAK_12H_DURATION_MS,
        ..SoakConfig::default()
    })
    .unwrap_or_else(|err| panic!("12h chaos soak failed (seed={seed}): {err}"));

    assert!(
        report.final_virtual_ms >= SOAK_12H_DURATION_MS,
        "soak stopped early (seed={seed}): final_virtual_ms={} < target={SOAK_12H_DURATION_MS}",
        report.final_virtual_ms
    );
    assert_eq!(
        report.final_held_keys, 0,
        "stuck keys remained at soak end (seed={seed})"
    );
    assert_eq!(
        report.stuck_key_violations, 0,
        "stuck key violations detected during soak (seed={seed})"
    );
    assert!(
        report.fault_counts.stop >= 10,
        "expected >= 10 mid-hold Stop faults (seed={seed}), got {}",
        report.fault_counts.stop
    );
    assert!(
        report.fault_counts.pause >= 10,
        "expected >= 10 mid-hold Pause faults (seed={seed}), got {}",
        report.fault_counts.pause
    );
    assert!(
        report.fault_counts.focus_loss >= 10,
        "expected >= 10 mid-hold FocusLost faults (seed={seed}), got {}",
        report.fault_counts.focus_loss
    );
    assert!(
        report.fault_counts.simulated_panic >= 10,
        "expected >= 10 caught SimulatedPanic unwinds (seed={seed}), got {}",
        report.fault_counts.simulated_panic
    );
    assert!(
        report.peak_held_keys <= 1,
        "expected peak_held_keys <= 1 (seed={seed}), got {}",
        report.peak_held_keys
    );
    assert!(
        report.tick_count > 0 && report.tick_count <= MAX_SIM_TICKS,
        "tick_count out of bounds (seed={seed}): {}",
        report.tick_count
    );
    assert!(
        report.total_events > 0,
        "expected non-zero input events during 12h soak (seed={seed})"
    );
    assert_eq!(
        report.trace_sha256.len(),
        64,
        "expected 64-hex-char SHA-256 digest (seed={seed}), got '{}'",
        report.trace_sha256
    );
}

#[test]
fn soak_same_seed_produces_bit_exact_trace_sha256_and_counts() {
    let seed_a: u64 = 0x00C0_FFEE_2026_0001;
    let seed_b: u64 = 0x00C0_FFEE_2026_0002;
    let window_ms: u64 = 7_200_000; // 2 virtual hours

    let run_one = run_chaos_soak(SoakConfig {
        seed: seed_a,
        duration_ms: window_ms,
        ..SoakConfig::default()
    })
    .unwrap_or_else(|err| panic!("first deterministic soak failed (seed={seed_a}): {err}"));

    let run_two = run_chaos_soak(SoakConfig {
        seed: seed_a,
        duration_ms: window_ms,
        ..SoakConfig::default()
    })
    .unwrap_or_else(|err| panic!("second deterministic soak failed (seed={seed_a}): {err}"));

    assert_eq!(
        run_one.trace_sha256, run_two.trace_sha256,
        "identical seeds produced divergent trace hashes (seed={seed_a})"
    );
    assert_eq!(
        run_one.tick_count, run_two.tick_count,
        "identical seeds produced divergent tick counts (seed={seed_a})"
    );
    assert_eq!(
        run_one.total_events, run_two.total_events,
        "identical seeds produced divergent event counts (seed={seed_a})"
    );
    assert_eq!(
        run_one.final_virtual_ms, run_two.final_virtual_ms,
        "identical seeds produced divergent final timestamps (seed={seed_a})"
    );
    assert_eq!(
        run_one.fault_counts, run_two.fault_counts,
        "identical seeds produced divergent fault counts (seed={seed_a})"
    );

    let run_diff = run_chaos_soak(SoakConfig {
        seed: seed_b,
        duration_ms: window_ms,
        ..SoakConfig::default()
    })
    .unwrap_or_else(|err| panic!("alternate seed soak failed (seed={seed_b}): {err}"));

    assert_ne!(
        run_one.trace_sha256, run_diff.trace_sha256,
        "distinct seeds ({seed_a} vs {seed_b}) unexpectedly yielded identical trace hashes"
    );
}

#[test]
fn soak_rejects_excessive_duration_and_cli_chaos_soak_smoke() {
    let err_too_long = run_chaos_soak(SoakConfig {
        duration_ms: MAX_SIM_DURATION_MS + 1,
        ..SoakConfig::default()
    });
    assert!(
        matches!(err_too_long, Err(SimError::InvalidDuration { .. })),
        "expected InvalidDuration for duration_ms > MAX_SIM_DURATION_MS"
    );

    let err_zero_duration = run_chaos_soak(SoakConfig {
        duration_ms: 0,
        ..SoakConfig::default()
    });
    assert!(
        matches!(err_zero_duration, Err(SimError::InvalidDuration { .. })),
        "expected InvalidDuration for duration_ms == 0"
    );

    let err_too_many_ticks = run_chaos_soak(SoakConfig {
        max_ticks: MAX_SIM_TICKS + 1,
        ..SoakConfig::default()
    });
    assert!(
        matches!(err_too_many_ticks, Err(SimError::InvalidMaxTicks { .. })),
        "expected InvalidMaxTicks for max_ticks > MAX_SIM_TICKS"
    );

    let err_zero_ticks = run_chaos_soak(SoakConfig {
        max_ticks: 0,
        ..SoakConfig::default()
    });
    assert!(
        matches!(err_zero_ticks, Err(SimError::InvalidMaxTicks { .. })),
        "expected InvalidMaxTicks for max_ticks == 0"
    );

    let report = run_named_scenario(
        SimScenario::ChaosSoak,
        AppConfig::default(),
        DEFAULT_SOAK_SEED,
        Some(60_000),
    )
    .expect("chaos-soak named scenario should succeed for 60s window");

    assert_eq!(report.scenario, SimScenario::ChaosSoak);
    assert_eq!(report.final_held_keys, 0);
    assert_eq!(report.trace_sha256.len(), 64);
    assert!(report.final_virtual_ms >= 60_000);
    assert!(
        report.timeline.is_empty(),
        "chaos-soak ScenarioReport should omit raw timeline entries to keep CLI JSON compact"
    );
}
