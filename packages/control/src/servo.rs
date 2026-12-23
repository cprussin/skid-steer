//! A servo that moves while a button is held, and holds its angle otherwise.

/// The smallest angle a servo moves to, in degrees.
pub const MIN_ANGLE: u8 = 10;

/// The largest angle a servo moves to, in degrees.
pub const MAX_ANGLE: u8 = 170;

/// The buttons that move a servo, true while held.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Buttons {
    /// Increases the angle.
    pub raise: bool,
    /// Decreases the angle.
    pub lower: bool,
}

/// A servo's angle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Servo {
    angle: u8,
}

impl Servo {
    /// A servo at `angle` degrees.
    #[must_use]
    pub const fn at(angle: u8) -> Self {
        Self { angle }
    }

    /// The angle in degrees.
    #[must_use]
    pub const fn angle(self) -> u8 {
        self.angle
    }

    /// The servo one control step later: one degree further if one button is
    /// held.
    #[must_use]
    pub const fn update(self, buttons: Buttons) -> Self {
        let angle = match (buttons.raise, buttons.lower) {
            (true, false) if self.angle < MAX_ANGLE => self.angle.saturating_add(1),
            (false, true) if self.angle > MIN_ANGLE => self.angle.saturating_sub(1),
            _ => self.angle,
        };
        Self { angle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAISE: Buttons = Buttons {
        raise: true,
        lower: false,
    };
    const LOWER: Buttons = Buttons {
        raise: false,
        lower: true,
    };

    fn moved(from: u8, buttons: Buttons) -> u8 {
        Servo::at(from).update(buttons).angle()
    }

    #[test]
    fn a_held_button_moves_one_degree_per_step() {
        assert_eq!(moved(90, RAISE), 91);
        assert_eq!(moved(90, LOWER), 89);
    }

    #[test]
    fn it_holds_its_angle_with_no_button_or_both() {
        assert_eq!(moved(90, Buttons::default()), 90);
        assert_eq!(
            moved(
                90,
                Buttons {
                    raise: true,
                    lower: true
                }
            ),
            90
        );
    }

    #[test]
    fn it_stops_at_both_limits() {
        assert_eq!(moved(169, RAISE), 170);
        assert_eq!(moved(170, RAISE), 170);
        assert_eq!(moved(11, LOWER), 10);
        assert_eq!(moved(10, LOWER), 10);
    }
}
