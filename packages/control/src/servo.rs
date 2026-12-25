//! A servo that turns at a commanded speed and otherwise holds its angle.

/// How many units of angle make a degree. At [`FULL_POWER`] a servo turns
/// about 4 degrees per control step, or 200 degrees per second.
///
/// [`FULL_POWER`]: crate::drive::FULL_POWER
pub const UNITS_PER_DEGREE: u16 = 64;

/// The smallest angle a servo turns to.
pub const MIN_ANGLE: u16 = 10 * UNITS_PER_DEGREE;

/// The largest angle a servo turns to.
pub const MAX_ANGLE: u16 = 170 * UNITS_PER_DEGREE;

/// A servo's angle, in [`UNITS_PER_DEGREE`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Servo {
    angle: u16,
}

impl Servo {
    /// A servo at `angle`.
    #[must_use]
    pub const fn at(angle: u16) -> Self {
        Self { angle }
    }

    /// The current angle.
    #[must_use]
    pub const fn angle(self) -> u16 {
        self.angle
    }

    /// The servo one control step later, turned by `speed` units within its
    /// limits.
    #[must_use]
    pub fn update(self, speed: i16) -> Self {
        Self {
            angle: self
                .angle
                .saturating_add_signed(speed)
                .clamp(MIN_ANGLE, MAX_ANGLE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(from: u16, speed: i16) -> u16 {
        Servo::at(from).update(speed).angle()
    }

    #[test]
    fn it_turns_by_its_speed() {
        assert_eq!(turned(5000, 255), 5255);
        assert_eq!(turned(5000, -1), 4999);
        assert_eq!(turned(5000, 0), 5000);
    }

    #[test]
    fn it_stops_at_both_limits() {
        assert_eq!(turned(10879, 255), 10880);
        assert_eq!(turned(641, -255), 640);
        assert_eq!(turned(100, -255), 640);
    }
}
