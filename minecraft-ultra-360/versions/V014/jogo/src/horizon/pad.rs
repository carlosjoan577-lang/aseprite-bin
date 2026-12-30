// GERADO por tools/importa_horizon.py. Não editar.
// Horizon, commit ec103f73863e7c82b0de8d8499a990bf75b0d7a1, LGPL-3.0-or-later.
#![allow(dead_code, unused_imports)]
use crate::config::PadSettings;
use crate::mat::Mat;
use alloc::{vec, vec::Vec};

// --- crates/horizon-client-input/src/gamepad.rs
/// The widest dead zone a stick takes, from the file and from its slider alike.
pub const DEADZONE_MAX: f32 = 0.9;

/// A button by its position on the pad (gilrs' and SDL's layout): `South`
/// is Xbox A, PlayStation ✕, Nintendo B.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Button {
    South,
    East,
    West,
    North,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Select,
    Start,
    LeftStick,
    RightStick,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    L4,
    L5,
    R4,
    R5,
    C,
    GL,
    GR,
}

impl Button {
    pub const ALL: [Button; 23] = [
        Button::South,
        Button::East,
        Button::West,
        Button::North,
        Button::LeftBumper,
        Button::RightBumper,
        Button::LeftTrigger,
        Button::RightTrigger,
        Button::Select,
        Button::Start,
        Button::LeftStick,
        Button::RightStick,
        Button::DPadUp,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadRight,
        Button::L4,
        Button::L5,
        Button::R4,
        Button::R5,
        Button::C,
        Button::GL,
        Button::GR,
    ];
    /// The name in `horizon-controller.txt` and `horizon-ctl pad`.
    pub fn name(self) -> &'static str {
        match self {
            Button::South => "south",
            Button::East => "east",
            Button::West => "west",
            Button::North => "north",
            Button::LeftBumper => "lb",
            Button::RightBumper => "rb",
            Button::LeftTrigger => "lt",
            Button::RightTrigger => "rt",
            Button::Select => "select",
            Button::Start => "start",
            Button::LeftStick => "ls",
            Button::RightStick => "rs",
            Button::DPadUp => "up",
            Button::DPadDown => "down",
            Button::DPadLeft => "left",
            Button::DPadRight => "right",
            Button::L4 => "l4",
            Button::L5 => "l5",
            Button::R4 => "r4",
            Button::R5 => "r5",
            Button::C => "c",
            Button::GL => "gl",
            Button::GR => "gr",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.name() == name)
    }
    fn bit(self) -> u32 {
        1 << self as u32
    }
    /// The face button that plays this one's part on a Nintendo pad going by its letters
    /// (`PadSettings::nintendo_letters`): the A it prints on the right is South, which confirms
    /// and jumps as A does on a Switch; B (bottom) is East, X (top) West, Y (left) North. It is
    /// its own inverse, so it turns a part into the button playing it and back.
    pub fn by_letter(self) -> Button {
        match self {
            Button::South => Button::East,
            Button::East => Button::South,
            Button::West => Button::North,
            Button::North => Button::West,
            other => other,
        }
    }
}

/// A pad's inputs at one moment. Sticks are `[x, y]` with right and up
/// positive; triggers run 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    /// Digital buttons as a bit set (triggers are in `triggers`).
    pub buttons: u32,
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub triggers: [f32; 2],
}

impl PadState {
    pub fn set(&mut self, button: Button, down: bool) {
        if down {
            self.buttons |= button.bit();
        } else {
            self.buttons &= !button.bit();
        }
    }
    pub fn held(&self, button: Button) -> bool {
        self.buttons & button.bit() != 0
    }
    /// A Nintendo pad's buttons read by their letters (`Button::by_letter`).
    pub fn by_letter(&self) -> PadState {
        let mut state = *self;
        for part in [Button::South, Button::East, Button::West, Button::North] {
            state.set(part, self.held(part.by_letter()));
        }
        state
    }
    /// Two sources at once (a real pad and `horizon-ctl pad`): buttons held on
    /// either, sticks and triggers added.
    pub fn merge(&self, other: &PadState) -> PadState {
        let add = |a: [f32; 2], b: [f32; 2]| {
            [
                (a[0] + b[0]).clamp(-1.0, 1.0),
                (a[1] + b[1]).clamp(-1.0, 1.0),
            ]
        };
        PadState {
            buttons: self.buttons | other.buttons,
            left: add(self.left, other.left),
            right: add(self.right, other.right),
            triggers: [
                (self.triggers[0] + other.triggers[0]).clamp(0.0, 1.0),
                (self.triggers[1] + other.triggers[1]).clamp(0.0, 1.0),
            ],
        }
    }
    /// Anything pushed past the deadzones (the pad is in use).
    pub fn active(&self, settings: &PadSettings) -> bool {
        self.buttons != 0
            || length(self.left) > settings.move_deadzone
            || length(self.right) > settings.look_deadzone
            || self
                .triggers
                .iter()
                .any(|t| *t >= settings.trigger_threshold)
    }
}

/// Button presses and releases between successive states. Triggers count as
/// buttons past `threshold`, with a little hysteresis so a trigger resting
/// near the threshold doesn't chatter.
#[derive(Clone, Debug, Default)]
pub struct Edges {
    held: u32,
    suppressed: u32,
}

impl Edges {
    pub fn update(&mut self, state: &PadState, threshold: f32) -> Vec<(Button, bool)> {
        let mut now = state.buttons;
        for (trigger, button) in [(0, Button::LeftTrigger), (1, Button::RightTrigger)] {
            let was = (self.held | self.suppressed) & button.bit() != 0;
            let value = state.triggers[trigger];
            let on = if was {
                value >= (threshold - 0.1).max(0.05)
            } else {
                value >= threshold
            };
            if on {
                now |= button.bit();
            } else {
                now &= !button.bit();
            }
        }
        self.suppressed &= now;
        now &= !self.suppressed;
        let changed = now ^ self.held;
        self.held = now;
        Button::ALL
            .into_iter()
            .filter(|b| changed & b.bit() != 0)
            .map(|b| (b, now & b.bit() != 0))
            .collect()
    }
    /// Release everything (the pad was unplugged or turned off).
    pub fn release_all(&mut self) -> Vec<(Button, bool)> {
        let held = core::mem::take(&mut self.held);
        Button::ALL
            .into_iter()
            .filter(|b| held & b.bit() != 0)
            .map(|b| (b, false))
            .collect()
    }
    pub fn is_held(&self, button: Button) -> bool {
        self.held & button.bit() != 0
    }
    /// Cancel a context without turning its still-held buttons into new presses.
    pub fn cancel(&mut self) -> Vec<(Button, bool)> {
        self.suppressed |= self.held;
        self.release_all()
    }
}

/// Horizon's pad-only actions (no vanilla key mapping).
pub const HOTBAR_PREVIOUS: &str = "pad.hotbarPrevious";

pub const HOTBAR_NEXT: &str = "pad.hotbarNext";

/// Held, opens the radial menu (`radial.rs`).
pub const RADIAL: &str = "pad.radial";

/// Bindable actions and their default buttons: vanilla key mappings (the
/// game acts as their default key) and Horizon's pad-only actions. Start is
/// always pause / back and isn't listed.
pub const ACTIONS: &[(&str, Option<Button>)] = &[
    ("key.jump", Some(Button::South)),
    ("key.drop", Some(Button::DPadDown)),
    ("key.swapOffhand", Some(Button::West)),
    ("key.inventory", Some(Button::North)),
    (HOTBAR_PREVIOUS, Some(Button::LeftBumper)),
    (HOTBAR_NEXT, Some(Button::RightBumper)),
    ("key.use", Some(Button::LeftTrigger)),
    ("key.attack", Some(Button::RightTrigger)),
    ("key.sprint", Some(Button::LeftStick)),
    ("key.sneak", Some(Button::RightStick)),
    ("key.togglePerspective", Some(Button::Select)),
    ("key.pickItem", Some(Button::DPadLeft)),
    ("key.chat", Some(Button::DPadUp)),
    (RADIAL, Some(Button::DPadRight)),
    ("key.advancements", None),
    ("key.playerlist", None),
    ("key.command", None),
    ("key.screenshot", None),
    ("key.toggleGui", None),
    ("key.smoothCamera", None),
    // Horizon's emote wheel: no button is free by default; the stick's cursor picks.
    ("key.emote", None),
    ("key.fullscreen", None),
    ("key.otherPlayers", None),
    ("key.quickActions", None),
    ("key.saveToolbarActivator", None),
    ("key.loadToolbarActivator", None),
    ("key.hotbar.1", None),
    ("key.hotbar.2", None),
    ("key.hotbar.3", None),
    ("key.hotbar.4", None),
    ("key.hotbar.5", None),
    ("key.hotbar.6", None),
    ("key.hotbar.7", None),
    ("key.hotbar.8", None),
    ("key.hotbar.9", None),
];

fn length(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

/// The tilt from which a stick holds a key in [`eight_direction_keys`]: holding one is full speed,
/// so the small tilts past the deadzone stay still.
const KEY_TILT: f32 = 0.3;

/// tan(22.5 degrees): where one of the 8 sectors meets the next.
const SECTOR_EDGE: f32 = 0.414_213_57;

/// The movement keys (forward, backward, left, right) a move vector (`[left, forward]`) holds: the
/// one of the 8 headings it is nearest, so it is at most 22.5 degrees off. An edge goes to the
/// straight heading.
pub fn eight_direction_keys(v: [f32; 2]) -> [bool; 4] {
    if length(v) < KEY_TILT {
        return [false; 4];
    }
    sector_keys(v)
}

/// The keys of the one of the 8 headings `[left, forward]` is nearest, whatever its tilt.
fn sector_keys([left, forward]: [f32; 2]) -> [bool; 4] {
    let along = forward.abs() > SECTOR_EDGE * left.abs();
    let across = left.abs() > SECTOR_EDGE * forward.abs();
    [
        along && forward > 0.0,
        along && forward < 0.0,
        across && left > 0.0,
        across && left < 0.0,
    ]
}

/// How far below [`KEY_TILT`] a stick already holding keys keeps them, so a tilt resting near it
/// doesn't pulse between standing still and full speed.
const KEY_TILT_MARGIN: f32 = 0.05;

/// cos(25.5 degrees): how far off a heading a stick keeps that heading's keys, the 22.5 degrees to
/// its sector's edge and a margin of 3, so a stick resting on an edge doesn't flicker a key (two
/// rising edges of forward are vanilla's double-tap sprint, `sprint.rs`).
const SECTOR_KEEP_COS: f32 = 0.902_585_3;

/// [`eight_direction_keys`] for a stick that held `previous` last tick (`[false; 4]` from rest):
/// within the margins above it keeps them, so a stick resting on a threshold or a sector's edge
/// doesn't flicker a key. A held stick lets go only under the lower tilt, also when it turns into
/// another sector, so a light turn never drops every key for a tick (and then presses forward
/// again, a double-tap).
pub fn eight_direction_keys_held(v: [f32; 2], previous: [bool; 4]) -> [bool; 4] {
    let tilt = length(v);
    if previous == [false; 4] {
        return eight_direction_keys(v);
    }
    if tilt < KEY_TILT - KEY_TILT_MARGIN {
        return [false; 4];
    }
    let Some(heading) = heading(previous) else {
        return eight_direction_keys(v);
    };
    let along = (v[0] * heading[0] + v[1] * heading[1]) / tilt;
    if along >= SECTOR_KEEP_COS {
        return previous;
    }
    // Past the margin in angle: the keys of the sector it is in.
    sector_keys(v)
}

/// The unit move vector (`[left, forward]`) of the heading movement keys hold, as
/// `KeyboardInput` turns them into one; none when they cancel out.
pub fn heading([forward, backward, left, right]: [bool; 4]) -> Option<[f32; 2]> {
    let v = keyboard_direction(forward, backward, left, right);
    let len = length(v);
    (len > 0.0).then(|| [v[0] / len, v[1] / len])
}

/// A radial deadzone: inside it the stick is centred; beyond it the rest of
/// the travel is rescaled to 0..1 in the same direction, so diagonals aren't
/// clipped and the first movement past the deadzone is small.
pub fn radial(v: [f32; 2], deadzone: f32) -> [f32; 2] {
    let len = length(v);
    if !len.is_finite() || len <= deadzone || len == 0.0 {
        return [0.0, 0.0];
    }
    let scaled = ((len - deadzone) / (1.0 - deadzone)).min(1.0);
    [v[0] / len * scaled, v[1] / len * scaled]
}

/// The left stick as the player's move vector, in `KeyboardInput`'s layout
/// (`[left, forward]`, length at most 1); `None` inside the deadzone.
pub fn move_vector(stick: [f32; 2], deadzone: f32) -> Option<[f32; 2]> {
    let v = radial(stick, deadzone);
    (v != [0.0, 0.0]).then_some([-v[0], v[1]])
}

/// Degrees per second at full tilt and the default sensitivity.
pub const YAW_SPEED: f32 = 200.0;

pub const PITCH_SPEED: f32 = 140.0;

/// The view turn from the right stick over `seconds`: `(yaw, pitch)` in
/// degrees, pitch positive looking down as in `Entity.turn`. A squared
/// curve keeps small tilts precise; a spyglass slows it down.
pub fn look_delta(
    stick: [f32; 2],
    settings: &PadSettings,
    seconds: f32,
    scoping: bool,
) -> (f32, f32) {
    let v = radial(stick, settings.look_deadzone);
    let len = length(v);
    if len == 0.0 {
        return (0.0, 0.0);
    }
    // The vector already has length `len`: scaling by it squares the tilt.
    let curve = len;
    let speed = settings.look_sensitivity * 2.0 * if scoping { 0.25 } else { 1.0 };
    let x = v[0] * curve * if settings.invert_x { -1.0 } else { 1.0 };
    let y = v[1] * curve * if settings.invert_y { -1.0 } else { 1.0 };
    (
        x * YAW_SPEED * speed * seconds,
        -y * PITCH_SPEED * speed * seconds,
    )
}

/// The right stick under the cinematic camera (`Options.smoothCamera`): the
/// turn `look_delta` gives is spread over the following frames by a
/// `SmoothDouble` per axis, as `MouseHandler.turnPlayer` does the mouse's.
#[derive(Clone, Debug, Default)]
pub struct SmoothLook {
    yaw: SmoothDouble,
    pitch: SmoothDouble,
}

impl SmoothLook {
    /// The `(yaw, pitch)` to turn this frame, in degrees: `turn` itself
    /// without the cinematic camera, or with it the part of what the stick
    /// gave that is due now. Call it every frame the stick turns the view,
    /// centred too, so a turn keeps easing out after the stick is let go.
    /// `seconds` paces the easing as the frame time does the mouse's at the
    /// default sensitivity.
    pub fn turn(&mut self, turn: (f32, f32), seconds: f32, smooth: bool) -> (f64, f64) {
        if !smooth {
            self.yaw.reset();
            self.pitch.reset();
            return (f64::from(turn.0), f64::from(turn.1));
        }
        let seconds = f64::from(seconds);
        (
            self.yaw.get_new_delta_value(f64::from(turn.0), seconds),
            self.pitch.get_new_delta_value(f64::from(turn.1), seconds),
        )
    }
}

/// What makes the pad vibrate (Bedrock-like: short, light pulses).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rumble {
    /// The player lost this much health.
    Hurt(f32),
    BlockBroken,
    /// An explosion this far away (blocks) with this power.
    Explosion {
        distance: f64,
        radius: f32,
    },
    Totem,
    /// The player split a stack into the carried one: a short confirmation tick.
    ItemStackSplit,
    /// The radial menu's stick reached a slot that would run: a tick.
    RadialSlot,
    /// The radial menu's page turned: a shorter tick.
    RadialPage,
    /// The page turn went round an end: a second tick after the first.
    RadialWrap,
    /// A release ran nothing after something had been selected: a soft buzz.
    RadialNothing,
}

/// A vibration: the heavy (low-frequency) and light motors, 0..1, and how
/// long it lasts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    pub strong: f32,
    pub weak: f32,
    /// The impulse-trigger motors (left, right), 0..1: an Xbox One pad's, which a DualSense
    /// leaves alone.
    pub triggers: [f32; 2],
    pub millis: u32,
}

impl Pulse {
    /// The same pulse at the player's strengths, 0..1 each: `vibration` scales both handles and
    /// `impulse` the trigger motors, so one setting fits every pad without changing a pulse's
    /// shape.
    ///
    /// A strength is applied squared, not as the raw fraction. A motor doesn't answer its level
    /// evenly: at half the level it still spins at well over half its speed and is felt near the
    /// full force, which is why a slider at 50% played like 100%. Squared, the slider's middle is
    /// a quarter of the level and is felt as a quarter, while 1 stays the full pulse.
    pub fn scaled(self, vibration: f32, impulse: f32) -> Pulse {
        let scale = |v: f32, strength: f32| v * strength.clamp(0.0, 1.0).powi(2);
        Pulse {
            strong: scale(self.strong, vibration),
            weak: scale(self.weak, vibration),
            triggers: [
                scale(self.triggers[0], impulse),
                scale(self.triggers[1], impulse),
            ],
            millis: self.millis,
        }
    }
}

impl Rumble {
    pub fn name(self) -> &'static str {
        match self {
            Rumble::Hurt(_) => "hurt",
            Rumble::BlockBroken => "block",
            Rumble::Explosion { .. } => "explosion",
            Rumble::Totem => "totem",
            Rumble::ItemStackSplit => "split",
            Rumble::RadialSlot => "radial",
            Rumble::RadialPage => "radial_page",
            Rumble::RadialWrap => "radial_wrap",
            Rumble::RadialNothing => "radial_nothing",
        }
    }
    /// The pulse, or `None` when it is too faint to feel.
    pub fn pulse(self) -> Option<Pulse> {
        match self {
            Rumble::Hurt(amount) if amount > 0.0 => Some(Pulse {
                // A hit is felt everywhere the pad can buzz: both handles and both trigger
                // motors together. The handles lead, so the trigger motors can't mask them.
                strong: 1.0,
                weak: 1.0,
                triggers: [0.65, 0.65],
                millis: (350.0 + 20.0 * amount).min(600.0) as u32,
            }),
            Rumble::Hurt(_) => None,
            // Attack is the right trigger by default, but both thumbs are on the pad: the broken
            // block buzzes all four motors. A wired Xbox pad proved that 120 ms can end while its
            // grips are still spinning up, making identical writes feel random. Hold one fixed,
            // moderate level for 250 ms so every motor reaches a perceptible speed and every block
            // feels the same.
            Rumble::BlockBroken => Some(Pulse {
                strong: 0.7,
                weak: 0.65,
                triggers: [0.45, 0.45],
                millis: 250,
            }),
            Rumble::Explosion { distance, radius } => {
                // Felt up to four times the blast radius, fading with distance.
                let reach = f64::from(radius.max(1.0)) * 4.0;
                let near = (1.0 - distance / reach) as f32;
                (near > 0.05).then_some(Pulse {
                    strong: 0.9 * near,
                    weak: 0.6 * near,
                    triggers: [0.9 * near, 0.9 * near],
                    millis: 350,
                })
            }
            Rumble::RadialSlot => Some(RADIAL_TICK),
            Rumble::RadialPage | Rumble::RadialWrap => Some(RADIAL_PAGE_TICK),
            Rumble::RadialNothing => Some(RADIAL_NOTHING),
            Rumble::Totem => Some(Pulse {
                strong: 0.7,
                weak: 0.7,
                triggers: [0.7, 0.7],
                millis: 500,
            }),
            // Bedrock's confirmation tick when a stack splits: lighter and shorter than a broken
            // block, but at a level and length the handle motors answer (as the block tick now
            // does), so the player feels it in both grips and both triggers.
            Rumble::ItemStackSplit => Some(Pulse {
                strong: 0.55,
                weak: 0.55,
                triggers: [0.3, 0.3],
                millis: 90,
            }),
        }
    }

    /// The pulse shaped, for a pad that plays steps (a DualSense): a hit starts at full
    /// strength and dies away, an explosion rolls on, a totem swells; a broken block is a tick.
    pub fn shape(self) -> Vec<Pulse> {
        let Some(p) = self.pulse() else {
            return Vec::new();
        };
        let step = |level: f32, millis: u32| Pulse {
            strong: p.strong * level,
            weak: p.weak * level,
            triggers: [p.triggers[0] * level, p.triggers[1] * level],
            millis,
        };
        match self {
            Rumble::BlockBroken => vec![p],
            Rumble::ItemStackSplit => vec![p],
            Rumble::RadialSlot
            | Rumble::RadialPage
            | Rumble::RadialWrap
            | Rumble::RadialNothing => vec![p],
            Rumble::Hurt(_) => {
                // The hit holds at full strength long enough to feel in all four motors, then
                // dies away.
                let tail = p.millis.saturating_sub(120) / 2;
                vec![step(1.0, 120), step(0.7, tail), step(0.4, tail)]
            }
            Rumble::Explosion { .. } => vec![
                step(1.0, 80),
                step(0.6, 150),
                step(0.35, 150),
                step(0.15, 150),
            ],
            Rumble::Totem => vec![
                step(0.4, 100),
                step(0.7, 100),
                step(1.0, 200),
                step(0.5, 100),
            ],
        }
    }
}

// --- crates/horizon-client-input/src/radial.rs
/// The tick as the stick reaches a slot: the light motor alone, briefly, felt rather than heard,
/// but firm enough to feel through a flick.
pub const RADIAL_TICK: Pulse = Pulse {
    strong: 0.0,
    weak: 0.3,
    triggers: [0.0, 0.0],
    millis: 45,
};

/// A page turn's tick: shorter than a slot's.
pub const RADIAL_PAGE_TICK: Pulse = Pulse {
    strong: 0.0,
    weak: 0.3,
    triggers: [0.0, 0.0],
    millis: 30,
};

/// A release that ran nothing: both motors, softly and a little longer, unlike any tick.
pub const RADIAL_NOTHING: Pulse = Pulse {
    strong: 0.15,
    weak: 0.1,
    triggers: [0.0, 0.0],
    millis: 110,
};

// --- crates/horizon-client-input/src/mouse.rs
/// `SmoothDouble`.
#[derive(Clone, Debug, Default)]
pub struct SmoothDouble {
    target_value: f64,
    remaining_value: f64,
    last_amount: f64,
}

impl SmoothDouble {
    pub fn get_new_delta_value(&mut self, target_delta: f64, time: f64) -> f64 {
        self.target_value += target_delta;
        let mut delta = self.target_value - self.remaining_value;
        let new_last_amount = self.last_amount + 0.5 * (delta - self.last_amount);
        let delta_sign = java_signum(delta);
        if delta_sign * delta > delta_sign * self.last_amount {
            delta = new_last_amount;
        }
        self.last_amount = new_last_amount;
        self.remaining_value += delta * time;
        delta * time
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// `Math.signum(double)`.
pub fn java_signum(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() {
        v
    } else {
        v.signum()
    }
}

// --- crates/horizon-client-input/src/input.rs
pub fn keyboard_direction(forward: bool, backward: bool, left: bool, right: bool) -> [f32; 2] {
    let impulse = |positive: bool, negative: bool| {
        if positive == negative {
            0.0
        } else if positive {
            1.0
        } else {
            -1.0
        }
    };
    let v = [impulse(left, right), impulse(forward, backward)];
    let magnitude = length(v);
    if magnitude < 1.0e-4 {
        [0.0, 0.0]
    } else {
        [v[0] / magnitude, v[1] / magnitude]
    }
}

#[cfg(test)]
#[path = "pad_testes.rs"]
mod testes;
