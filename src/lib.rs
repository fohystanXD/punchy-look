use horizon_mod_sdk::{
    Mod, Registration,
    input::{self, Event},
    render::{self, HandAnimations},
    storage,
    ui::{self, ButtonWidget, SliderWidget, WidgetV2 as Widget},
};

const KEY: &str = "toggle";
const FILE: &str = "punchy_look.txt";
const STEPS: u32 = 40;
const ENABLED: u32 = 0;
const RESET: u32 = 1;
const FIRST_SLIDER: u32 = 10;

/// One setting: its name in the file, its label, its default and its range.
struct Setting {
    key: &'static str,
    label: &'static str,
    default: f32,
    min: f32,
    max: f32,
    /// What the label shows after the name.
    unit: Unit,
}

#[derive(Clone, Copy)]
enum Unit {
    Percent,
    Blocks,
    Degrees,
}

// The look of the Punchy remake: a short stub of arm in the bottom corner, a big item held
// upright and leaning in. These are a first guess; tune them in the settings.
const SETTINGS: [Setting; 10] = [
    Setting { key: "size", label: "Arm and item size", default: 1.0, min: 0.5, max: 2.0, unit: Unit::Percent },
    Setting { key: "x", label: "Arms to the side", default: 0.45, min: -1.0, max: 1.0, unit: Unit::Blocks },
    Setting { key: "y", label: "Arms height", default: -0.30, min: -1.0, max: 1.0, unit: Unit::Blocks },
    Setting { key: "z", label: "Arms back", default: 0.0, min: -1.0, max: 1.0, unit: Unit::Blocks },
    Setting { key: "pitch", label: "Arms raise", default: 0.0, min: -60.0, max: 60.0, unit: Unit::Degrees },
    Setting { key: "yaw", label: "Arms open (minus brings in)", default: -15.0, min: -60.0, max: 60.0, unit: Unit::Degrees },
    Setting { key: "roll", label: "Arms twist (minus leans in)", default: -10.0, min: -60.0, max: 60.0, unit: Unit::Degrees },
    Setting { key: "sway", label: "Turn sway", default: 0.5, min: 0.0, max: 1.0, unit: Unit::Percent },
    Setting { key: "bob", label: "Walk bob", default: 0.75, min: 0.0, max: 1.0, unit: Unit::Percent },
    Setting { key: "swing", label: "Swing strength", default: 1.5, min: 0.0, max: 2.0, unit: Unit::Percent },
];
const SIZE: usize = 0;
const X: usize = 1;
const Y: usize = 2;
const Z: usize = 3;
const PITCH: usize = 4;
const YAW: usize = 5;
const ROLL: usize = 6;
const SWAY: usize = 7;
const BOB: usize = 8;
const SWING: usize = 9;

struct Look {
    enabled: bool,
    values: [f32; SETTINGS.len()],
}

impl Look {
    fn defaults() -> Self {
        Look { enabled: true, values: SETTINGS.map(|s| s.default) }
    }

    fn load() -> Self {
        let text = storage::get(FILE).and_then(|v| String::from_utf8(v).ok()).unwrap_or_default();
        let get = |key: &str| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim().to_owned())
        };
        let mut look = Look::defaults();
        look.enabled = get("enabled").is_none_or(|v| v == "1");
        for (i, s) in SETTINGS.iter().enumerate() {
            if let Some(v) = get(s.key).and_then(|v| v.parse::<f32>().ok()) {
                look.values[i] = v.clamp(s.min, s.max);
            }
        }
        look
    }

    fn save(&self) {
        let mut text = format!("enabled={}\n", u32::from(self.enabled));
        for (s, v) in SETTINGS.iter().zip(self.values) {
            text.push_str(&format!("{}={v:.2}\n", s.key));
        }
        let _ = storage::set(FILE, text.as_bytes());
    }

    /// Hands the values to the game.
    fn apply(&self) {
        let v = &self.values;
        render::set_hand_size(v[SIZE]);
        render::set_hand_offset(v[X], v[Y], v[Z]);
        render::set_hand_rotation(v[PITCH], v[YAW], v[ROLL]);
        render::set_hand_animations(HandAnimations {
            enabled: self.enabled,
            arm_holds_items: true,
            sway: v[SWAY],
            bob: v[BOB],
            breathe: 1.0,
            swing: v[SWING],
            equip: 2.0,
        });
    }

    fn label(&self, i: usize) -> String {
        let s = &SETTINGS[i];
        let v = self.values[i];
        match s.unit {
            Unit::Percent => format!("{}: {}%", s.label, (v * 100.0).round() as i32),
            Unit::Blocks => format!("{}: {v:+.2}", s.label),
            Unit::Degrees => format!("{}: {:+}°", s.label, v.round() as i32),
        }
    }

    fn row(i: usize, value: f32) -> u32 {
        let s = &SETTINGS[i];
        ((value - s.min) / (s.max - s.min) * STEPS as f32).round() as u32
    }

    fn value(i: usize, row: u32) -> f32 {
        let s = &SETTINGS[i];
        s.min + row.min(STEPS) as f32 / STEPS as f32 * (s.max - s.min)
    }

    fn page(&self) {
        let mut widgets = vec![
            Widget::Button(ButtonWidget {
                id: ENABLED,
                label: format!("Punchy Look: {}", if self.enabled { "On" } else { "Off" }),
            }),
        ];
        for i in 0..SETTINGS.len() {
            widgets.push(Widget::Slider(SliderWidget {
                id: FIRST_SLIDER + i as u32,
                label: self.label(i),
                steps: STEPS,
                position: Self::row(i, self.values[i]),
            }));
        }
        widgets.push(Widget::Button(ButtonWidget { id: RESET, label: "Reset to the Punchy look".into() }));
        ui::set_settings_v2(&widgets);
        let mut resets = vec![ENABLED];
        resets.extend((0..SETTINGS.len() as u32).map(|i| FIRST_SLIDER + i));
        ui::set_resets(&resets);
    }
}

impl Mod for Look {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(KEY, "Punchy Look", "key.keyboard.f9")?;
        let look = Look::load();
        look.apply();
        look.page();
        Ok((look, Registration::new().on_frame()))
    }

    fn frame(&mut self, _seconds: f32) {
        let presses = input::poll()
            .into_iter()
            .filter(|e| matches!(e, Event::KeyDown(k) if k == KEY))
            .count();
        if presses % 2 == 1 {
            self.enabled = !self.enabled;
            self.save();
            self.apply();
            self.page();
        }
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        let reset = row == u32::MAX;
        match id {
            ENABLED => self.enabled = reset || !self.enabled,
            RESET => *self = Look::defaults(),
            _ if (FIRST_SLIDER..FIRST_SLIDER + SETTINGS.len() as u32).contains(&id) => {
                let i = (id - FIRST_SLIDER) as usize;
                self.values[i] = if reset { SETTINGS[i].default } else { Look::value(i, row) };
                self.save();
                self.apply();
                if reset {
                    self.page();
                } else {
                    ui::set_slider(id, row.min(STEPS), &self.label(i));
                }
                return;
            }
            _ => return,
        }
        self.save();
        self.apply();
        self.page();
    }

    fn ui_settings_opened(&mut self) {
        self.page();
    }
}

horizon_mod_sdk::export_mod!(Look);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_rows_round_trip() {
        for i in 0..SETTINGS.len() {
            for row in [0, 7, 20, 40] {
                assert_eq!(Look::row(i, Look::value(i, row)), row);
            }
        }
    }

    #[test]
    fn defaults_are_inside_their_ranges() {
        for s in &SETTINGS {
            assert!(s.default >= s.min && s.default <= s.max, "{}", s.key);
        }
    }
}
