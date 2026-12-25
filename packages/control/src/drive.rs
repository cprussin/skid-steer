//! Turns stick positions into power for the tracks and the arm.

/// Stick travel around the center, out of [`AXIS_MAX`], that counts as
/// centered.
pub const DEAD_ZONE: i32 = 60;

/// The furthest a controller axis travels from center.
pub const AXIS_MAX: i32 = 512;

/// A motor at full power.
pub const FULL_POWER: i16 = 255;

/// Signed power for each track. Positive drives forward.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Tracks {
    /// The left track's power, within ±[`FULL_POWER`].
    pub left: i16,
    /// The right track's power, within ±[`FULL_POWER`].
    pub right: i16,
}

impl Tracks {
    /// Mixes a stick position into track power. `x` is positive to the right
    /// and `y` is positive forward.
    #[must_use]
    pub fn from_stick(x: i32, y: i32) -> Self {
        let x = power(x);
        let y = power(y);
        let strongest = x.saturating_abs().max(y.saturating_abs());
        let sum = x.saturating_add(y);
        let difference = y.saturating_sub(x);
        match (y >= 0, x >= 0) {
            (true, true) => Self {
                left: strongest,
                right: difference,
            },
            (true, false) => Self {
                left: sum,
                right: strongest,
            },
            (false, true) => Self {
                left: sum,
                right: strongest.saturating_neg(),
            },
            (false, false) => Self {
                left: strongest.saturating_neg(),
                right: difference,
            },
        }
    }
}

/// Scales an axis to motor power, within ±[`FULL_POWER`]. Power starts at 0 at
/// the edge of the dead zone.
#[must_use]
pub fn power(axis: i32) -> i16 {
    power_beyond(DEAD_ZONE, axis)
}

/// Like [`power`], for an axis that should ignore accidental movement while
/// `other`, the same stick's other axis, is in use. The dead zone grows to half
/// of `other`'s travel, so only a clear diagonal moves both.
#[must_use]
pub fn secondary_power(axis: i32, other: i32) -> i16 {
    let half_other = other.saturating_abs().min(AXIS_MAX).saturating_div(2);
    power_beyond(half_other.max(DEAD_ZONE), axis)
}

/// Scales an axis to power that starts at 0 at the edge of `dead_zone`, which
/// must be less than [`AXIS_MAX`].
fn power_beyond(dead_zone: i32, axis: i32) -> i16 {
    let past_dead_zone = axis
        .saturating_abs()
        .min(AXIS_MAX)
        .saturating_sub(dead_zone)
        .max(0);
    let scaled = past_dead_zone
        .saturating_mul(i32::from(FULL_POWER))
        .checked_div(AXIS_MAX.saturating_sub(dead_zone))
        .unwrap_or(0)
        .saturating_mul(axis.signum());
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "`scaled` is within ±FULL_POWER, which is an i16"
    )]
    let power = scaled as i16;
    power
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGE: std::ops::RangeInclusive<i32> = -512..=512;

    fn drive(x: i32, y: i32) -> (i16, i16) {
        let Tracks { left, right } = Tracks::from_stick(x, y);
        (left, right)
    }

    #[test]
    fn a_secondary_axis_matches_a_primary_one_while_the_other_is_idle() {
        for axis in RANGE {
            assert_eq!(secondary_power(axis, 0), power(axis));
            assert_eq!(secondary_power(axis, -120), power(axis));
        }
    }

    #[test]
    fn a_secondary_axis_ignores_drift_while_the_other_moves() {
        for other in [512, -512, i32::MIN] {
            assert_eq!(secondary_power(256, other), 0);
            assert_eq!(secondary_power(-256, other), 0);
            assert_eq!(secondary_power(384, other), 127);
            assert_eq!(secondary_power(-512, other), -255);
        }
        assert_eq!(secondary_power(150, 300), 0);
        assert_eq!(secondary_power(153, 300), 2);
    }

    #[test]
    fn full_deflection_reaches_full_power() {
        assert_eq!(drive(0, 512), (255, 255));
        assert_eq!(drive(0, -512), (-255, -255));
        assert_eq!(drive(512, 0), (255, -255));
        assert_eq!(drive(-512, 0), (-255, 255));
    }

    #[test]
    fn a_forward_diagonal_pivots_around_the_inner_track() {
        assert_eq!(drive(512, 512), (255, 0));
        assert_eq!(drive(-512, 512), (0, 255));
    }

    #[test]
    fn a_reverse_diagonal_pivots_around_the_inner_track() {
        assert_eq!(drive(512, -512), (0, -255));
        assert_eq!(drive(-512, -512), (-255, 0));
    }

    #[test]
    fn power_rises_linearly_from_the_edge_of_the_dead_zone() {
        assert_eq!(drive(0, 60), (0, 0));
        assert_eq!(drive(0, 62), (1, 1));
        assert_eq!(drive(0, 286), (127, 127));
        assert_eq!(drive(0, -286), (-127, -127));
    }

    #[test]
    fn readings_past_the_axis_range_are_full_power() {
        assert_eq!(drive(0, i32::MAX), (255, 255));
        assert_eq!(drive(0, i32::MIN), (-255, -255));
    }

    #[test]
    fn every_position_stays_in_range_and_turns_the_way_the_stick_points() {
        for x in RANGE {
            for y in RANGE {
                let (left, right) = drive(x, y);
                assert!(left.abs() <= 255 && right.abs() <= 255, "({x}, {y})");
                let turn = i32::from(left) - i32::from(right);
                let travel = i32::from(left) + i32::from(right);
                assert!(turn * x >= 0, "({x}, {y}) turned the wrong way");
                assert!(travel * y >= 0, "({x}, {y}) traveled the wrong way");
            }
        }
    }

    #[test]
    fn a_small_stick_movement_never_jumps_the_power() {
        for x in -511..=511 {
            for y in -511..=511 {
                let here = drive(x, y);
                for next in [drive(x + 1, y), drive(x, y + 1)] {
                    assert!((here.0 - next.0).abs() <= 2, "({x}, {y})");
                    assert!((here.1 - next.1).abs() <= 2, "({x}, {y})");
                }
            }
        }
    }
}
