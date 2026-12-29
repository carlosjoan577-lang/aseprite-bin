// GERADO por tools/importa_horizon.py. Não editar.
// Horizon, commit ec103f73863e7c82b0de8d8499a990bf75b0d7a1, LGPL-3.0-or-later.
use super::*;

// --- crates/horizon-client-input/src/gamepad/tests.rs
#[test]
fn cancelled_holds_stay_released_until_neutral_then_press_again() {
    let mut edges = Edges::default();
    let mut state = PadState::default();
    state.set(Button::South, true);
    state.triggers[1] = 0.8;
    assert_eq!(
        edges.update(&state, 0.4),
        vec![(Button::South, true), (Button::RightTrigger, true)]
    );
    assert_eq!(
        edges.cancel(),
        vec![(Button::South, false), (Button::RightTrigger, false)]
    );
    assert!(edges.update(&state, 0.4).is_empty());
    state.triggers[1] = 0.35;
    assert!(edges.update(&state, 0.4).is_empty());
    assert!(edges.update(&PadState::default(), 0.4).is_empty());
    assert_eq!(edges.update(&state, 0.4), vec![(Button::South, true)]);
    state.triggers[1] = 0.7;
    assert_eq!(
        edges.update(&state, 0.4),
        vec![(Button::RightTrigger, true)]
    );
}

#[test]
fn a_stick_holds_the_keys_of_its_nearest_heading() {
    // Forward, backward, left, right, by the heading counted from forward toward left.
    let headings = [
        [true, false, false, false],
        [true, false, true, false],
        [false, false, true, false],
        [false, true, true, false],
        [false, true, false, false],
        [false, true, false, true],
        [false, false, false, true],
        [true, false, false, true],
    ];
    for tenth in 0..3600 {
        let degrees = tenth as f32 / 10.0;
        if degrees % 45.0 == 22.5 {
            continue;
        }
        for tilt in [0.31, 0.5, 1.0] {
            let (s, c) = degrees.to_radians().sin_cos();
            let keys = eight_direction_keys([tilt * s, tilt * c]);
            let sector = ((degrees / 45.0).round() as usize) % 8;
            assert_eq!(keys, headings[sector], "{degrees} at {tilt}");
            let [left, forward] =
                keyboard_direction(keys[0], keys[1], keys[2], keys[3]);
            let off = (left.atan2(forward).to_degrees() - degrees).rem_euclid(360.0);
            assert!(off.min(360.0 - off) <= 22.5 + 1e-3, "{degrees}: {off}");
        }
    }
}

#[test]
fn a_sector_edge_goes_to_the_straight_heading() {
    assert_eq!(
        eight_direction_keys([0.414_213_57, 1.0]),
        [true, false, false, false]
    );
    assert_eq!(
        eight_direction_keys([0.4143, 1.0]),
        [true, false, true, false]
    );
    assert_eq!(
        eight_direction_keys([1.0, 0.414_213_57]),
        [false, false, true, false]
    );
}

/// A stick `degrees` from forward, towards the left.
fn at(degrees: f32, tilt: f32) -> [f32; 2] {
    let (s, c) = degrees.to_radians().sin_cos();
    [tilt * s, tilt * c]
}

#[test]
fn a_stick_resting_on_a_sector_edge_or_the_key_tilt_keeps_its_keys() {
    // Each edge from either side: 2 degrees across it the keys stay, 4 across they change.
    for edge in (0..8).map(|i| 22.5 + 45.0 * i as f32) {
        for side in [-1.0, 1.0] {
            let start = eight_direction_keys(at(edge + side * 10.0, 1.0));
            assert_eq!(
                eight_direction_keys_held(at(edge - side * 2.0, 1.0), start),
                start,
                "{edge} from {side}"
            );
            assert_ne!(
                eight_direction_keys_held(at(edge - side * 4.0, 1.0), start),
                start,
                "{edge} from {side}"
            );
        }
    }
    // Around the tilt that starts walking: on at 0.31, kept at 0.29, off at 0.24.
    let walking = eight_direction_keys_held(at(0.0, 0.31), [false; 4]);
    assert_eq!(walking, [true, false, false, false]);
    assert_eq!(eight_direction_keys_held(at(0.0, 0.29), walking), walking);
    assert_eq!(
        eight_direction_keys_held(at(0.0, 0.24), walking),
        [false; 4]
    );
    assert_eq!(
        eight_direction_keys_held(at(0.0, 0.29), [false; 4]),
        [false; 4]
    );
}

#[test]
fn a_diagonal_tilt_past_the_key_tilt_holds_both_keys() {
    // Per axis each part of 0.41 at 45 degrees is 0.29, under 0.3: it used to stand still.
    assert_eq!(
        eight_direction_keys_held(at(45.0, 0.41), [false; 4]),
        [true, false, true, false]
    );
    let [left, forward] = heading([true, false, true, false]).unwrap();
    assert!((left - forward).abs() < 1e-6 && (left * left + forward * forward - 1.0).abs() < 1e-5);
    assert_eq!(heading([true, true, false, false]), None);
}

#[test]
fn a_light_turn_keeps_moving_through_a_sector_change() {
    // (degrees from forward, tilt) a tick apart: forward, then past the edge's margin under
    // the starting tilt, then back above it. No tick drops every key.
    let mut keys = [false; 4];
    let mut seen = Vec::new();
    for (degrees, tilt) in [(20.0, 0.31), (27.0, 0.29), (27.0, 0.31)] {
        keys = eight_direction_keys_held(at(degrees, tilt), keys);
        seen.push(keys);
    }
    let forward_left = [true, false, true, false];
    assert_eq!(
        seen,
        [[true, false, false, false], forward_left, forward_left]
    );
    // A strafe that swings near the forward-left edge keeps one heading: 60, 71, 67 degrees.
    let mut keys = [false; 4];
    let mut forward = Vec::new();
    for degrees in [60.0, 71.0, 67.0] {
        keys = eight_direction_keys_held(at(degrees, 0.6), keys);
        forward.push(keys[0]);
    }
    assert_eq!(forward, [true, false, false]);
}

#[test]
fn a_small_tilt_holds_no_key() {
    assert_eq!(eight_direction_keys([0.0, 0.0]), [false; 4]);
    assert_eq!(eight_direction_keys([0.2, 0.2]), [false; 4]);
    assert_eq!(
        eight_direction_keys([0.0, 0.31]),
        [true, false, false, false]
    );
}

#[test]
fn radial_deadzone_rescales() {
    assert_eq!(radial([0.1, 0.05], 0.15), [0.0, 0.0]);
    let full = radial([1.0, 0.0], 0.15);
    assert!((full[0] - 1.0).abs() < 1e-6);
    let half = radial([0.0, 0.575], 0.15);
    assert!((half[1] - 0.5).abs() < 1e-6);
    // A worn stick reporting more than 1 still caps at 1.
    let over = radial([1.0, 1.0], 0.15);
    assert!((length(over) - 1.0).abs() < 1e-6);
    assert_eq!(move_vector([0.0, 0.0], 0.15), None);
    let m = move_vector([1.0, 0.0], 0.15).unwrap();
    assert!(m[0] < -0.99 && m[1] == 0.0, "right is negative left");
}

#[test]
fn look_turns_right_and_up() {
    let s = PadSettings::default();
    let (yaw, pitch) = look_delta([1.0, 0.0], &s, 1.0, false);
    assert!((yaw - YAW_SPEED).abs() < 1e-3 && pitch == 0.0);
    let (_, pitch) = look_delta([0.0, 1.0], &s, 0.5, false);
    assert!((pitch + PITCH_SPEED * 0.5).abs() < 1e-3, "up looks up");
    let inverted = PadSettings {
        invert_y: true,
        ..PadSettings::default()
    };
    assert!(look_delta([0.0, 1.0], &inverted, 1.0, false).1 > 0.0);
    let (small, _) = look_delta([0.5, 0.0], &s, 1.0, false);
    assert!(
        small < YAW_SPEED * 0.5,
        "the curve is gentler near the centre"
    );
    assert_eq!(look_delta([0.05, 0.05], &s, 1.0, false), (0.0, 0.0));
    assert!(look_delta([1.0, 0.0], &s, 1.0, true).0 < YAW_SPEED * 0.5);
}

#[test]
fn the_cinematic_camera_eases_the_sticks_turn_in_and_out() {
    let frame = 1.0 / 60.0;
    let mut look = SmoothLook::default();
    assert_eq!(
        look.turn((2.0, -1.0), frame, false),
        (2.0, -1.0),
        "without it the stick turns at once"
    );
    let first = look.turn((2.0, -1.0), frame, true);
    assert!(
        first.0 > 0.0 && first.0 < 2.0 && first.1 < 0.0 && first.1 > -1.0,
        "only part of the turn on its first frame: {first:?}"
    );
    let after = look.turn((0.0, 0.0), frame, true);
    assert!(after.0 > 0.0, "the turn goes on once the stick is centred");
    let mut total = (first.0 + after.0, first.1 + after.1);
    for _ in 0..3000 {
        let (yaw, pitch) = look.turn((0.0, 0.0), frame, true);
        total.0 += yaw;
        total.1 += pitch;
    }
    assert!(
        (total.0 - 2.0).abs() < 1e-6 && (total.1 + 1.0).abs() < 1e-6,
        "all of the turn in the end: {total:?}"
    );
}

#[test]
fn edges_with_trigger_hysteresis() {
    let mut edges = Edges::default();
    let mut state = PadState::default();
    state.set(Button::South, true);
    assert_eq!(edges.update(&state, 0.4), [(Button::South, true)]);
    assert!(edges.update(&state, 0.4).is_empty());
    state.triggers[1] = 0.45;
    assert_eq!(edges.update(&state, 0.4), [(Button::RightTrigger, true)]);
    state.triggers[1] = 0.35;
    assert!(
        edges.update(&state, 0.4).is_empty(),
        "inside the hysteresis"
    );
    state.triggers[1] = 0.2;
    state.set(Button::South, false);
    assert_eq!(
        edges.update(&state, 0.4),
        [(Button::South, false), (Button::RightTrigger, false)]
    );
    state.set(Button::DPadUp, true);
    edges.update(&state, 0.4);
    assert_eq!(edges.release_all(), [(Button::DPadUp, false)]);
}

#[test]
fn rumble_pulses() {
    let small = Rumble::Hurt(1.0).pulse().unwrap();
    let big = Rumble::Hurt(10.0).pulse().unwrap();
    assert_eq!([small.strong, small.weak], [1.0, 1.0]);
    assert!(big.millis > small.millis);
    assert_eq!(Rumble::Hurt(100.0).pulse().unwrap().strong, 1.0);
    assert_eq!(Rumble::Hurt(0.0).pulse(), None);
    let near = Rumble::Explosion {
        distance: 2.0,
        radius: 4.0,
    }
    .pulse()
    .unwrap();
    let far = Rumble::Explosion {
        distance: 12.0,
        radius: 4.0,
    }
    .pulse()
    .unwrap();
    assert!(near.strong > far.strong);
    assert_eq!(
        Rumble::Explosion {
            distance: 20.0,
            radius: 4.0
        }
        .pulse(),
        None
    );
    let broken = Rumble::BlockBroken.pulse().unwrap();
    // One fixed level, long enough for the grips to spin up.
    assert_eq!(
        (broken.strong, broken.weak, broken.triggers, broken.millis),
        (0.7, 0.65, [0.45, 0.45], 250)
    );
    // Shapes open at the pulse's strength and fade; nothing for what isn't felt.
    for rumble in [
        Rumble::Hurt(4.0),
        Rumble::Explosion {
            distance: 2.0,
            radius: 4.0,
        },
    ] {
        let (pulse, shape) = (rumble.pulse().unwrap(), rumble.shape());
        assert_eq!(shape[0].strong, pulse.strong);
        assert!(shape.windows(2).all(|w| w[1].strong < w[0].strong));
    }
    let hurt: u32 = Rumble::Hurt(4.0).shape().iter().map(|s| s.millis).sum();
    assert!(hurt.abs_diff(Rumble::Hurt(4.0).pulse().unwrap().millis) <= 1);
    assert_eq!(
        Rumble::Totem.shape().iter().map(|s| s.millis).sum::<u32>(),
        500
    );
    assert_eq!(
        Rumble::BlockBroken.shape()[0].millis,
        Rumble::BlockBroken.pulse().unwrap().millis
    );
    assert!(Rumble::Hurt(0.0).shape().is_empty());
}

/// One switch covers both Bedrock-like ticks (a broken block and a split); the split is
/// lighter and shorter than the block's.
#[test]
fn a_split_buzzes_lighter_and_shorter_than_a_block() {
    let split = Rumble::ItemStackSplit.pulse().unwrap();
    let broken = Rumble::BlockBroken.pulse().unwrap();
    assert!(split.millis < broken.millis);
    assert!(split.strong < broken.strong);
    assert!(split.weak > 0.0 && split.triggers.iter().all(|t| *t > 0.0));
    // One flat step: nothing to fade out of in 90 ms.
    assert_eq!(Rumble::ItemStackSplit.shape().len(), 1);
    assert_eq!(Rumble::ItemStackSplit.name(), "split");
}

#[test]
fn the_trigger_motors_buzz_where_the_action_is() {
    // The broken block is felt in each grip and in each trigger.
    let broken = Rumble::BlockBroken.pulse().unwrap();
    assert_eq!(broken.triggers, [0.45, 0.45]);
    assert!(broken.strong > 0.0 && broken.weak > 0.0);
    // A blast and a totem are felt in both.
    let blast = Rumble::Explosion {
        distance: 2.0,
        radius: 4.0,
    }
    .pulse()
    .unwrap();
    assert!(blast.triggers[0] > 0.0 && blast.triggers[1] > 0.0);
    assert!(Rumble::Totem.pulse().unwrap().triggers[0] > 0.0);
    // A hit is felt in all four motors, the handles strongly enough not to be masked by
    // the trigger motors, and it holds before fading.
    let hurt = Rumble::Hurt(4.0).pulse().unwrap();
    assert!(hurt.strong >= 0.6 && hurt.weak >= 0.5);
    assert_eq!(hurt.triggers, [0.65, 0.65]);
    assert!(Rumble::Hurt(4.0).shape()[0].millis >= 120);
    // The radial ticks are the handles' alone.
    assert_eq!(Rumble::RadialSlot.pulse().unwrap().triggers, [0.0, 0.0]);
    // The shaped steps keep them and fade as the handles do.
    let shape = Rumble::Explosion {
        distance: 2.0,
        radius: 4.0,
    }
    .shape();
    assert_eq!(shape[0].triggers, blast.triggers);
    assert!(
        shape
            .windows(2)
            .all(|w| w[1].triggers[0] < w[0].triggers[0])
    );
}

/// A strength scales its own motors along its curve; the other motors, the length and full
/// strength stay as they were.
#[test]
fn a_strength_scales_only_its_own_motors() {
    let pulse = Rumble::BlockBroken.pulse().unwrap();
    // The slider's middle is a quarter of the level, its quarter a sixteenth: a motor's
    // force trails its level, so the number the player picks is applied squared.
    let half = pulse.scaled(0.5, 0.25);
    assert_eq!(half.strong, pulse.strong * 0.25);
    assert_eq!(half.weak, pulse.weak * 0.25);
    assert_eq!(
        half.triggers,
        [pulse.triggers[0] * 0.0625, pulse.triggers[1] * 0.0625]
    );
    assert_eq!(half.millis, pulse.millis);
    assert_eq!(pulse.scaled(1.0, 1.0), pulse);
    // Zero silences that motor; beyond the sliders' range the clamp holds it at full or none.
    let silent = pulse.scaled(0.0, 0.0);
    assert_eq!((silent.strong, silent.weak), (0.0, 0.0));
    assert_eq!(silent.triggers, [0.0, 0.0]);
    assert_eq!(pulse.scaled(2.0, 1.0), pulse);
}
