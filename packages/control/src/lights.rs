//! The auxiliary lights: one button switches them, two fade them.

/// How much a held button fades the lights each control step. A full fade takes
/// about 1.7 seconds.
pub const FADE_STEP: u8 = 3;

/// The dimmest the lights fade to. Only the toggle turns them off.
pub const MIN_BRIGHTNESS: u8 = 15;

/// The buttons that control the lights, true while held.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Buttons {
    /// Switches the lights on, at their last brightness, or off.
    pub toggle: bool,
    /// Fades the lights up while held. Turns them on dim if they are off.
    pub brighter: bool,
    /// Fades the lights down while held.
    pub dimmer: bool,
}

/// The lights, and the buttons held at the last update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lights {
    on: bool,
    /// The brightness while on.
    level: u8,
    held: Buttons,
}

impl Default for Lights {
    /// Lights that are off, and turn on at full brightness.
    fn default() -> Self {
        Self {
            on: false,
            level: u8::MAX,
            held: Buttons::default(),
        }
    }
}

impl Lights {
    /// The current brightness.
    #[must_use]
    pub const fn brightness(self) -> u8 {
        if self.on { self.level } else { 0 }
    }

    /// The lights turned off. They stay off until a button is released and
    /// pressed again.
    #[must_use]
    pub const fn off(self) -> Self {
        Self {
            on: false,
            level: self.level,
            held: Buttons {
                toggle: true,
                brighter: true,
                dimmer: true,
            },
        }
    }

    /// The lights one control step later, after `buttons` are read.
    #[must_use]
    pub fn update(self, buttons: Buttons) -> Self {
        let (on, level) = if buttons.toggle && !self.held.toggle {
            (!self.on, self.level)
        } else if self.on && buttons.brighter {
            (true, self.level.saturating_add(FADE_STEP))
        } else if self.on && buttons.dimmer {
            let level = self.level.saturating_sub(FADE_STEP);
            (true, level.max(MIN_BRIGHTNESS))
        } else if buttons.brighter && !self.held.brighter {
            (true, MIN_BRIGHTNESS)
        } else {
            (self.on, self.level)
        };
        Self {
            on,
            level,
            held: buttons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Buttons = Buttons {
        toggle: false,
        brighter: false,
        dimmer: false,
    };
    const TOGGLE: Buttons = Buttons {
        toggle: true,
        ..NONE
    };
    const BRIGHTER: Buttons = Buttons {
        brighter: true,
        ..NONE
    };
    const DIMMER: Buttons = Buttons {
        dimmer: true,
        ..NONE
    };

    fn hold(lights: Lights, buttons: Buttons, steps: usize) -> Lights {
        (0..steps).fold(lights, |lights, _| lights.update(buttons))
    }

    fn press(lights: Lights, buttons: Buttons) -> Lights {
        lights.update(buttons).update(NONE)
    }

    fn on() -> Lights {
        press(Lights::default(), TOGGLE)
    }

    #[test]
    fn toggle_switches_between_off_and_full() {
        assert_eq!(Lights::default().brightness(), 0);
        assert_eq!(on().brightness(), 255);
        assert_eq!(press(on(), TOGGLE).brightness(), 0);
    }

    #[test]
    fn holding_toggle_switches_once() {
        assert_eq!(hold(Lights::default(), TOGGLE, 5).brightness(), 255);
    }

    #[test]
    fn holding_a_fade_button_keeps_fading() {
        let dimmed = hold(on(), DIMMER, 20);
        assert_eq!(dimmed.brightness(), 195);
        assert_eq!(hold(dimmed, BRIGHTER, 10).brightness(), 225);
        assert_eq!(dimmed.update(NONE).brightness(), 195);
    }

    #[test]
    fn fading_stops_at_full_and_before_dark() {
        assert_eq!(hold(on(), BRIGHTER, 2).brightness(), 255);
        assert_eq!(hold(on(), DIMMER, 200).brightness(), 15);
    }

    #[test]
    fn toggle_restores_the_last_brightness() {
        let dimmed = hold(on(), DIMMER, 20).update(NONE);
        let off = press(dimmed, TOGGLE);
        assert_eq!(off.brightness(), 0);
        assert_eq!(press(off, TOGGLE).brightness(), 195);
    }

    #[test]
    fn brighter_fades_up_from_dark() {
        assert_eq!(Lights::default().update(BRIGHTER).brightness(), 15);
        assert_eq!(hold(Lights::default(), BRIGHTER, 3).brightness(), 21);
    }

    #[test]
    fn dimmer_leaves_dark_lights_alone() {
        let lights = hold(Lights::default(), DIMMER, 5).update(NONE);
        assert_eq!(lights.brightness(), 0);
        assert_eq!(press(lights, TOGGLE).brightness(), 255);
    }

    #[test]
    fn turned_off_lights_ignore_held_buttons_and_keep_their_brightness() {
        let dimmed = hold(on(), DIMMER, 20);
        for button in [TOGGLE, BRIGHTER] {
            assert_eq!(hold(dimmed.off(), button, 5).brightness(), 0);
        }
        let released = dimmed.off().update(NONE);
        assert_eq!(released.update(TOGGLE).brightness(), 195);
    }
}
