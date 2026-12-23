//! The auxiliary lights' brightness, stepped by button presses.

/// How much one press of brighter or dimmer changes the brightness.
pub const STEP: u8 = 50;

/// The buttons that control the lights, true while held.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Buttons {
    /// Switches between off and full brightness.
    pub toggle: bool,
    /// Raises the brightness by [`STEP`].
    pub brighter: bool,
    /// Lowers the brightness by [`STEP`].
    pub dimmer: bool,
}

/// The lights' brightness, and the buttons held at the last update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lights {
    brightness: u8,
    held: Buttons,
}

impl Lights {
    /// Lights that are off. Buttons in `held` do nothing until released and
    /// pressed again.
    #[must_use]
    pub const fn off(held: Buttons) -> Self {
        Self {
            brightness: 0,
            held,
        }
    }

    /// The current brightness.
    #[must_use]
    pub const fn brightness(self) -> u8 {
        self.brightness
    }

    /// The lights after `buttons` are read. Each press acts once, however long
    /// it is held.
    #[must_use]
    pub const fn update(self, buttons: Buttons) -> Self {
        let brightness = if buttons.toggle && !self.held.toggle {
            if self.brightness == 0 { u8::MAX } else { 0 }
        } else if buttons.brighter && !self.held.brighter {
            self.brightness.saturating_add(STEP)
        } else if buttons.dimmer && !self.held.dimmer {
            self.brightness.saturating_sub(STEP)
        } else {
            self.brightness
        };
        Self {
            brightness,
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

    /// The brightness after each button is pressed and released in turn.
    fn press(buttons: &[Buttons]) -> u8 {
        buttons
            .iter()
            .fold(Lights::off(NONE), |lights, &button| {
                lights.update(button).update(NONE)
            })
            .brightness()
    }

    #[test]
    fn lights_start_off() {
        assert_eq!(press(&[]), 0);
    }

    #[test]
    fn toggle_switches_between_off_and_full() {
        assert_eq!(press(&[TOGGLE]), 255);
        assert_eq!(press(&[TOGGLE, TOGGLE]), 0);
    }

    #[test]
    fn toggle_turns_dimmed_lights_off() {
        assert_eq!(press(&[BRIGHTER, TOGGLE]), 0);
    }

    #[test]
    fn brighter_and_dimmer_step_the_brightness() {
        assert_eq!(press(&[BRIGHTER, BRIGHTER]), 100);
        assert_eq!(press(&[BRIGHTER, BRIGHTER, DIMMER]), 50);
    }

    #[test]
    fn brightness_stops_at_both_ends() {
        assert_eq!(press(&[TOGGLE, BRIGHTER]), 255);
        assert_eq!(press(&[DIMMER]), 0);
    }

    #[test]
    fn holding_a_button_acts_once() {
        for (button, brightness) in [(TOGGLE, 255), (BRIGHTER, 50)] {
            let once = Lights::off(NONE).update(button);
            assert_eq!(once.brightness(), brightness);
            assert_eq!(once.update(button), once);
        }
        let full = Lights::off(NONE).update(TOGGLE);
        assert_eq!(full.update(DIMMER).update(DIMMER).brightness(), 205);
    }

    #[test]
    fn a_button_already_held_at_the_start_does_nothing() {
        assert_eq!(Lights::off(TOGGLE).update(TOGGLE).brightness(), 0);
    }
}
