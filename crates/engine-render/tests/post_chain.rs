use engine_render::{ChainStep, plan_chain};

#[test]
fn no_effects_means_the_tonemap_reads_the_scene_target() {
    let (steps, final_src) = plan_chain(&[]);
    assert!(steps.is_empty());
    assert_eq!(final_src, 0);
}

#[test]
fn disabled_effects_are_skipped() {
    let (steps, final_src) = plan_chain(&[false, false]);
    assert!(steps.is_empty());
    assert_eq!(final_src, 0);
}

#[test]
fn enabled_effects_ping_pong_between_the_two_targets() {
    let (steps, final_src) = plan_chain(&[true, false, true, true]);
    assert_eq!(
        steps,
        [
            ChainStep {
                effect: 0,
                src: 0,
                dst: 1
            },
            ChainStep {
                effect: 2,
                src: 1,
                dst: 0
            },
            ChainStep {
                effect: 3,
                src: 0,
                dst: 1
            },
        ]
    );
    assert_eq!(final_src, 1);
}

#[test]
fn every_step_reads_the_previous_output_and_never_aliases() {
    for mask in 0..64u32 {
        let enabled: Vec<bool> = (0..6).map(|i| (mask >> i) & 1 == 1).collect();
        let (steps, final_src) = plan_chain(&enabled);

        let mut expected_src = 0;
        for s in &steps {
            assert_eq!(s.src, expected_src);
            assert_ne!(s.src, s.dst);
            expected_src = s.dst;
        }
        assert_eq!(final_src, expected_src);
    }
}
