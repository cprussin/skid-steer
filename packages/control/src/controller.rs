//! Turns controller reports into outputs, and stops when reports stop.

use crate::{
    drive::{self, Tracks},
    lights::{Buttons, Lights},
    servo::{Servo, UNITS_PER_DEGREE},
};

/// The bucket's angle at power-up.
pub const BUCKET_START: u16 = 140 * UNITS_PER_DEGREE;

/// The claw's angle at power-up.
pub const CLAW_START: u16 = 150 * UNITS_PER_DEGREE;

/// How many control steps the arm is driven down for at power-on. Nothing senses
/// its position, so it starts from the bottom to end at a known height.
pub const LOWER_STEPS: u8 = 38;

/// How many control steps the arm then falls freely for.
pub const FALL_STEPS: u8 = 25;

/// How many control steps the arm then lifts for, which sets its height.
pub const LIFT_STEPS: u8 = 24;

/// How many control steps are left once the arm starts to fall.
const FALL_THEN_LIFT_STEPS: u8 = FALL_STEPS + LIFT_STEPS;

/// Power for lowering the arm at power-on. Gentle, because the arm may already
/// be at the bottom.
const LOWER_POWER: i16 = -128;

/// How old the latest report may be before the skid steer stops. A `DualShock`
/// 4 reports continuously, even when nothing changes.
pub const REPORT_TIMEOUT_MS: u32 = 250;

/// The latest report from the controller.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Report {
    /// When the report arrived, on the same wrapping clock as
    /// [`Controller::step`]'s `now_ms`.
    pub received_ms: u32,
    /// The drive stick's horizontal position, positive to the right.
    pub stick_x: i32,
    /// The drive stick's vertical position, positive forward.
    pub stick_y: i32,
    /// The arm stick's vertical position, positive up.
    pub arm: i32,
    /// The arm stick's horizontal position, positive to the right. Right dumps
    /// the bucket.
    pub bucket: i32,
    /// How far the claw's triggers are pulled, positive to close.
    pub claw: i32,
    /// The buttons that control the lights.
    pub lights: Buttons,
}

/// Power for everything the skid steer drives.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Outputs {
    /// Power for the two tracks.
    pub tracks: Tracks,
    /// Power for the arm, where positive raises it and 0 brakes it, or `None`
    /// to let it fall.
    pub arm: Option<i16>,
    /// The bucket's angle, in [`UNITS_PER_DEGREE`], or `None` to leave it
    /// unpowered.
    pub bucket: Option<u16>,
    /// The claw's angle, in [`UNITS_PER_DEGREE`], or `None` to leave it
    /// unpowered.
    pub claw: Option<u16>,
    /// Brightness of the auxiliary lights.
    pub lights: u8,
}

/// The state carried between control steps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Controller {
    /// Control steps left in the power-on reset.
    reset_steps: u8,
    lights: Lights,
    bucket: Servo,
    claw: Servo,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            reset_steps: 0,
            lights: Lights::default(),
            bucket: Servo::at(BUCKET_START),
            claw: Servo::at(CLAW_START),
        }
    }
}

impl Controller {
    /// A controller that first lowers the arm and lifts it to its starting
    /// height, so the bucket clears the floor before it moves to its starting
    /// angle. Moving the arm ends the reset.
    #[must_use]
    pub fn resetting() -> Self {
        Self {
            reset_steps: LOWER_STEPS + FALL_THEN_LIFT_STEPS,
            ..Self::default()
        }
    }

    /// Computes the outputs at `now_ms`. `report` is `None` while no
    /// controller is connected. Without a fresh report the motors and lights are
    /// off, except for the power-on reset, and the servos hold their angles.
    pub fn step(&mut self, now_ms: u32, report: Option<Report>) -> Outputs {
        let fresh =
            report.filter(|report| now_ms.wrapping_sub(report.received_ms) <= REPORT_TIMEOUT_MS);
        let stick = fresh.map_or(0, |report| drive::power(report.arm));
        let resetting = self.reset_steps > 0 && stick == 0;
        let arm = if !resetting {
            Some(stick)
        } else if self.reset_steps > FALL_THEN_LIFT_STEPS {
            Some(LOWER_POWER)
        } else if self.reset_steps > LIFT_STEPS {
            None
        } else {
            Some(drive::FULL_POWER)
        };
        self.reset_steps = if resetting {
            self.reset_steps.saturating_sub(1)
        } else {
            0
        };
        self.lights = fresh.map_or_else(
            || self.lights.off(),
            |report| self.lights.update(report.lights),
        );
        if let Some(report) = fresh {
            self.bucket = self
                .bucket
                .update(drive::secondary_power(report.bucket, report.arm).saturating_neg());
            self.claw = self.claw.update(drive::power(report.claw).saturating_neg());
        }
        Outputs {
            tracks: fresh.map_or_else(Tracks::default, |report| {
                Tracks::from_stick(report.stick_x, report.stick_y)
            }),
            arm,
            bucket: (!resetting).then_some(self.bucket.angle()),
            claw: (!resetting).then_some(self.claw.angle()),
            lights: self.lights.brightness(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const OFF: Outputs = Outputs {
        tracks: Tracks { left: 0, right: 0 },
        arm: Some(0),
        bucket: Some(8960),
        claw: Some(9600),
        lights: 0,
    };

    const FORWARD: Report = Report {
        received_ms: 1000,
        stick_x: 0,
        stick_y: 512,
        arm: 0,
        bucket: 0,
        claw: 0,
        lights: Buttons {
            toggle: false,
            brighter: false,
            dimmer: false,
        },
    };

    const TOGGLE: Buttons = Buttons {
        toggle: true,
        brighter: false,
        dimmer: false,
    };

    #[test]
    fn a_fresh_report_drives_the_tracks() {
        let outputs = Controller::default().step(1000, Some(FORWARD));
        assert_eq!(
            outputs.tracks,
            Tracks {
                left: 255,
                right: 255
            }
        );
    }

    #[test]
    fn the_arm_follows_its_stick() {
        let arm = |arm| {
            Controller::default()
                .step(1000, Some(Report { arm, ..FORWARD }))
                .arm
        };
        assert_eq!(arm(512), Some(255));
        assert_eq!(arm(-512), Some(-255));
        assert_eq!(arm(60), Some(0));
    }

    /// The bucket and claw angles after one step with `report`.
    fn angles(report: Report) -> (u16, u16) {
        let outputs = Controller::default().step(1000, Some(report));
        (outputs.bucket.unwrap(), outputs.claw.unwrap())
    }

    #[test]
    fn stick_and_trigger_travel_set_each_servos_speed() {
        assert_eq!(angles(FORWARD), (8960, 9600));
        assert_eq!(
            angles(Report {
                bucket: 512,
                ..FORWARD
            }),
            (8960 - 510, 9600)
        );
        assert_eq!(
            angles(Report {
                bucket: -286,
                ..FORWARD
            }),
            (8960 + 126, 9600)
        );
        assert_eq!(
            angles(Report {
                claw: 512,
                ..FORWARD
            }),
            (8960, 9600 - 510)
        );
        assert_eq!(
            angles(Report {
                claw: -286,
                ..FORWARD
            }),
            (8960, 9600 + 126)
        );
    }

    #[test]
    fn the_bucket_ignores_drift_while_the_arm_moves() {
        let lifting = Report {
            arm: 512,
            bucket: 200,
            ..FORWARD
        };
        assert_eq!(angles(lifting), (8960, 9600));
        assert_eq!(angles(Report { arm: 0, ..lifting }), (8960 - 47, 9600));
    }

    #[test]
    fn servos_hold_their_angles_without_a_fresh_report() {
        let mut controller = Controller::default();
        let moving = Report {
            bucket: 512,
            claw: 512,
            ..FORWARD
        };
        controller.step(1000, Some(moving));
        let moved = Outputs {
            bucket: Some(8450),
            claw: Some(9090),
            ..OFF
        };
        assert_eq!(controller.step(1251, Some(moving)), moved);
        assert_eq!(controller.step(1251, None), moved);
    }

    /// The outputs while the arm resets.
    fn resetting(arm: Option<i16>) -> Outputs {
        Outputs {
            arm,
            bucket: None,
            claw: None,
            ..OFF
        }
    }

    #[test]
    fn at_power_on_the_arm_lowers_falls_and_lifts_before_the_servos_move() {
        let mut controller = Controller::resetting();
        for (steps, arm) in [(38, Some(-128)), (25, None), (24, Some(255))] {
            for _ in 0..steps {
                assert_eq!(controller.step(0, None), resetting(arm));
            }
        }
        assert_eq!(controller.step(0, None), OFF);
        assert_eq!(controller.step(0, None), OFF);
    }

    #[test]
    fn moving_the_arm_ends_the_reset() {
        let mut controller = Controller::resetting();
        let raising = Report {
            arm: 512,
            ..FORWARD
        };
        assert_eq!(controller.step(1000, Some(FORWARD)).arm, Some(-128));
        assert_eq!(controller.step(1251, Some(raising)), resetting(Some(-128)));
        let outputs = controller.step(1000, Some(raising));
        assert_eq!((outputs.arm, outputs.bucket), (Some(255), Some(8960)));
        assert_eq!(controller.step(1000, None), OFF);
    }

    #[test]
    fn pressing_a_button_changes_the_lights() {
        let mut controller = Controller::default();
        assert_eq!(controller.step(1000, Some(FORWARD)).lights, 0);
        let pressed = Report {
            lights: TOGGLE,
            ..FORWARD
        };
        assert_eq!(controller.step(1000, Some(pressed)).lights, 255);
    }

    #[test]
    fn a_disconnect_turns_everything_off() {
        let mut controller = lit();
        assert_eq!(controller.step(1000, None), OFF);
    }

    #[test]
    fn silence_turns_everything_off_after_the_timeout() {
        let mut controller = lit();
        assert_ne!(controller.step(1250, Some(FORWARD)), OFF);
        assert_eq!(controller.step(1251, Some(FORWARD)), OFF);
    }

    #[test]
    fn a_wrapping_clock_does_not_look_like_silence() {
        let report = Report {
            received_ms: u32::MAX,
            ..FORWARD
        };
        assert_ne!(Controller::default().step(100, Some(report)), OFF);
    }

    #[test]
    fn lights_stay_off_when_the_link_returns() {
        let mut controller = lit();
        controller.step(1000, None);
        let held = Report {
            lights: TOGGLE,
            ..FORWARD
        };
        assert_eq!(controller.step(1000, Some(held)).lights, 0);
    }

    /// A controller that is driving forward with its lights on.
    fn lit() -> Controller {
        let mut controller = Controller::default();
        controller.step(1000, Some(FORWARD));
        controller.step(
            1000,
            Some(Report {
                lights: TOGGLE,
                ..FORWARD
            }),
        );
        controller
    }

    fn report() -> impl Strategy<Value = Report> {
        (any::<u32>(), any::<[i32; 5]>(), any::<[bool; 3]>()).prop_map(
            |(received_ms, [stick_x, stick_y, arm, bucket, claw], [toggle, brighter, dimmer])| {
                Report {
                    received_ms,
                    stick_x,
                    stick_y,
                    arm,
                    bucket,
                    claw,
                    lights: Buttons {
                        toggle,
                        brighter,
                        dimmer,
                    },
                }
            },
        )
    }

    proptest! {
        #[test]
        fn no_history_keeps_anything_moving_without_a_fresh_report(
            history in prop::collection::vec((any::<u32>(), prop::option::of(report())), 0..50),
            last in report(),
            age in 251..=u32::MAX,
        ) {
            let mut controller = Controller::default();
            for (now, report) in history {
                controller.step(now, report);
            }
            let now = last.received_ms.wrapping_add(age);
            let stopped = Outputs {
                bucket: Some(controller.bucket.angle()),
                claw: Some(controller.claw.angle()),
                ..OFF
            };
            prop_assert_eq!(controller.step(now, Some(last)), stopped);
            prop_assert_eq!(controller.step(now, None), stopped);
        }
    }
}
