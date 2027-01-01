use prism_protocol::{AppConfig, LifecycleState};
use prism_sim_harness::{
    DEFAULT_SOAK_SEED, RecordedAction, RecordedInputEvent, SimScenario, run_named_scenario,
};

#[test]
fn snapshot_quick_gather_trace() {
    let report = run_named_scenario(
        SimScenario::QuickGather,
        AppConfig::default(),
        DEFAULT_SOAK_SEED,
        None,
    )
    .expect("quick-gather scenario should succeed");

    assert_eq!(report.final_held_keys, 0);
    assert_eq!(report.final_virtual_ms, 1800);
    assert_eq!(report.tick_count, 10);
    assert_eq!(report.final_lifecycle, LifecycleState::Idle);

    insta::assert_json_snapshot!("quick_gather", report);
}

#[test]
fn snapshot_pause_resume_trace() {
    let report = run_named_scenario(
        SimScenario::PauseResume,
        AppConfig::default(),
        DEFAULT_SOAK_SEED,
        None,
    )
    .expect("pause-resume scenario should succeed");

    assert_eq!(report.final_held_keys, 0);
    assert!(
        report.timeline.contains(&RecordedInputEvent {
            virtual_ms: 300,
            action: RecordedAction::KeyUp {
                key: "D".to_owned(),
            },
        }),
        "expected mid-hold Pause to release D at 300ms"
    );
    assert!(
        report.timeline.contains(&RecordedInputEvent {
            virtual_ms: 550,
            action: RecordedAction::KeyDown {
                key: "S".to_owned(),
            },
        }),
        "expected input to resume cleanly at 550ms after 250ms paused dwell"
    );

    insta::assert_json_snapshot!("pause_resume", report);
}

#[test]
fn snapshot_focus_loss_trace() {
    let report = run_named_scenario(
        SimScenario::FocusLoss,
        AppConfig::default(),
        DEFAULT_SOAK_SEED,
        None,
    )
    .expect("focus-loss scenario should succeed");

    assert_eq!(report.final_held_keys, 0);
    assert!(
        report.timeline.contains(&RecordedInputEvent {
            virtual_ms: 500,
            action: RecordedAction::KeyUp {
                key: "S".to_owned(),
            },
        }),
        "expected mid-hold FocusLost to release S at 500ms"
    );

    insta::assert_json_snapshot!("focus_loss", report);
}

#[test]
fn snapshot_mid_hold_stop_trace() {
    let report = run_named_scenario(
        SimScenario::MidHoldStop,
        AppConfig::default(),
        DEFAULT_SOAK_SEED,
        None,
    )
    .expect("mid-hold-stop scenario should succeed");

    assert_eq!(report.final_held_keys, 0);
    assert_eq!(report.final_lifecycle, LifecycleState::Idle);
    assert_eq!(
        report.timeline,
        vec![
            RecordedInputEvent {
                virtual_ms: 0,
                action: RecordedAction::KeyDown {
                    key: "W".to_owned(),
                },
            },
            RecordedInputEvent {
                virtual_ms: 120,
                action: RecordedAction::KeyUp {
                    key: "W".to_owned(),
                },
            },
        ]
    );

    insta::assert_json_snapshot!("mid_hold_stop", report);
}
