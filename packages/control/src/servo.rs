//! A servo that turns at a commanded speed and otherwise holds its angle.

/// How many units of angle make a degree.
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

    /// The servo one control step later, turned within its limits.
    ///
    /// Speed rises with the square of `power`, for fine control at light
    /// pressure. At [`FULL_POWER`] it is about 400 degrees per second.
    #[must_use]
    pub fn update(self, power: i16) -> Self {
        let power = i32::from(power);
        let units = power
            .saturating_mul(power.saturating_abs())
            .saturating_mul(2)
            .saturating_div(255);
        Self {
            angle: self
                .angle
                .saturating_add_signed(i16::try_from(units).unwrap_or(0))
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
    fn it_turns_at_full_speed_in_both_directions() {
        assert_eq!(turned(5000, 255), 5510);
        assert_eq!(turned(5000, -255), 4490);
        assert_eq!(turned(5000, 0), 5000);
    }

    #[test]
    fn light_pressure_turns_it_slowly() {
        assert_eq!(turned(5000, 128), 5128);
        assert_eq!(turned(5000, -64), 4968);
        assert_eq!(turned(5000, 16), 5002);
    }

    #[test]
    fn it_stops_at_both_limits() {
        assert_eq!(turned(10879, 255), 10880);
        assert_eq!(turned(641, -255), 640);
        assert_eq!(turned(100, -255), 640);
    }
}
