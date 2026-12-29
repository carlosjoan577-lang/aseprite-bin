//! Ajustes do controle. Nomes, padrões e limites são os do `horizon-controller.txt`; linhas desconhecidas são preservadas.
use crate::horizon::pad::DEADZONE_MAX;
use alloc::{format, string::{String, ToString}, vec::Vec};

#[derive(Clone, Debug, PartialEq)]
pub struct PadSettings {
    pub vibration: bool,
    pub vibration_strength: f32,
    pub look_sensitivity: f32,
    pub invert_x: bool,
    pub invert_y: bool,
    pub move_deadzone: f32,
    pub look_deadzone: f32,
    pub trigger_threshold: f32,
    pub toggle_sneak: bool,
    pub repeat_delay: f32,
    pub repeat_interval: f32,
    pub extra: Vec<(String, String)>,
}
impl Default for PadSettings {
    fn default() -> Self {
        Self {
            vibration: true, vibration_strength: 1.0, look_sensitivity: 0.5, invert_x: false, invert_y: false, move_deadzone: 0.15, look_deadzone: 0.12,
            trigger_threshold: 0.4, toggle_sneak: true, repeat_delay: 0.35, repeat_interval: 0.09, extra: Vec::new(),
        }
    }
}
impl PadSettings {
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once(':')) {
            let v = v.trim();
            let logico = |d| match v { "true" => true, "false" => false, _ => d };
            let entre = |d: f32, a: f32, b: f32| v.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(d, |v| v.clamp(a, b));
            match k.trim() {
                "vibration" => s.vibration = logico(s.vibration),
                "vibrationStrength" => s.vibration_strength = entre(s.vibration_strength, 0.0, 1.0),
                "lookSensitivity" => s.look_sensitivity = entre(s.look_sensitivity, 0.0, 1.0),
                "invertX" => s.invert_x = logico(s.invert_x),
                "invertY" => s.invert_y = logico(s.invert_y),
                "moveDeadzone" => s.move_deadzone = entre(s.move_deadzone, 0.0, DEADZONE_MAX),
                "lookDeadzone" => s.look_deadzone = entre(s.look_deadzone, 0.0, DEADZONE_MAX),
                "triggerThreshold" => s.trigger_threshold = entre(s.trigger_threshold, 0.1, 0.9),
                "toggleSneak" => s.toggle_sneak = logico(s.toggle_sneak),
                "repeatDelay" => s.repeat_delay = entre(s.repeat_delay, 0.1, 1.0),
                "repeatInterval" => s.repeat_interval = entre(s.repeat_interval, 0.03, 0.3),
                k => s.extra.push((k.to_string(), v.to_string())),
            }
        }
        s
    }
    pub fn serialize(&self) -> String {
        let mut t = format!(
            "vibration:{}\nvibrationStrength:{}\nlookSensitivity:{}\ninvertX:{}\ninvertY:{}\nmoveDeadzone:{}\nlookDeadzone:{}\ntriggerThreshold:{}\ntoggleSneak:{}\nrepeatDelay:{}\nrepeatInterval:{}\n",
            self.vibration, self.vibration_strength, self.look_sensitivity, self.invert_x, self.invert_y, self.move_deadzone, self.look_deadzone, self.trigger_threshold, self.toggle_sneak, self.repeat_delay, self.repeat_interval);
        for (k, v) in &self.extra { t += &format!("{k}:{v}\n"); }
        t
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn ida_e_volta() {
        let s = PadSettings { look_sensitivity: 0.7, invert_y: true, vibration: false, extra: vec![("bind_key.jump".into(), "east".into())], ..Default::default() };
        assert_eq!(PadSettings::parse(&s.serialize()), s);
    }
    #[test]
    fn valores_ruins_nao_quebram() {
        let s = PadSettings::parse("lookSensitivity:NaN\nmoveDeadzone:9\nvibration:talvez\nsem dois pontos\nrepeatDelay:-1\n:\n");
        assert_eq!((s.look_sensitivity, s.move_deadzone, s.vibration, s.repeat_delay), (0.5, 0.9, true, 0.1));
    }
}
