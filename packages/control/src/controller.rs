//! Turns controller reports into outputs, and stops when reports stop.

use crate::{
    drive::{self, Tracks},
    lights::{Buttons, Lights},
    servo::{self, Servo},
};

/// The bucket's angle at power-up, in degrees.
pub const BUCKET_START: u8 = 140;

/// The claw's angle at power-up, in degrees.
pub const CLAW_START: u8 = 150;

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
    /// The buttons that move the bucket.
    pub bucket: servo::Buttons,
    /// The buttons that move the claw.
    pub claw: servo::Buttons,
    /// The buttons that control the lights.
    pub lights: Buttons,
}

/// Power for everything the skid steer drives.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Outputs {
    /// Power for the two tracks.
    pub tracks: Tracks,
    /// Power for the arm. Positive raises it.
    pub arm: i16,
    /// The bucket's angle in degrees.
    pub bucket: u8,
    /// The claw's angle in degrees.
    pub claw: u8,
    /// Brightness of the auxiliary lights.
    pub lights: u8,
}

/// The state carried between control steps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Controller {
    /// `None` until the first report after the link comes up.
    lights: Option<Lights>,
    bucket: Servo,
    claw: Servo,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            lights: None,
            bucket: Servo::at(BUCKET_START),
            claw: Servo::at(CLAW_START),
        }
    }
}

impl Controller {
    /// Computes the outputs at `now_ms`. `report` is `None` while no
    /// controller is connected. Without a fresh report the motors and lights are
    /// off, and the servos hold their angles.
    pub fn step(&mut self, now_ms: u32, report: Option<Report>) -> Outputs {
        let fresh =
            report.filter(|report| now_ms.wrapping_sub(report.received_ms) <= REPORT_TIMEOUT_MS);
        self.lights = fresh.map(|report| {
            self.lights
                .unwrap_or_else(|| Lights::off(report.lights))
                .update(report.lights)
        });
        if let Some(report) = fresh {
            self.bucket = self.bucket.update(report.bucket);
            self.claw = self.claw.update(report.claw);
        }
        Outputs {
            tracks: fresh.map_or_else(Tracks::default, |report| {
                Tracks::from_stick(report.stick_x, report.stick_y)
            }),
            arm: fresh.map_or(0, |report| drive::power(report.arm)),
            bucket: self.bucket.angle(),
            claw: self.claw.angle(),
            lights: self.lights.map_or(0, Lights::brightness),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const OFF: Outputs = Outputs {
        tracks: Tracks { left: 0, right: 0 },
        arm: 0,
        bucket: 140,
        claw: 150,
        lights: 0,
    };

    const STILL: servo::Buttons = servo::Buttons {
        raise: false,
        lower: false,
    };
    const RAISE: servo::Buttons = servo::Buttons {
        raise: true,
        lower: false,
    };

    const FORWARD: Report = Report {
        received_ms: 1000,
        stick_x: 0,
        stick_y: 512,
        arm: 0,
        bucket: STILL,
        claw: STILL,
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
        assert_eq!(arm(512), 255);
        assert_eq!(arm(-512), -255);
        assert_eq!(arm(60), 0);
    }

    #[test]
    fn each_servo_follows_its_own_buttons() {
        let angles = |report| {
            let outputs = Controller::default().step(1000, Some(report));
            (outputs.bucket, outputs.claw)
        };
        assert_eq!(angles(FORWARD), (140, 150));
        assert_eq!(
            angles(Report {
                bucket: RAISE,
                ..FORWARD
            }),
            (141, 150)
        );
        assert_eq!(
            angles(Report {
                claw: RAISE,
                ..FORWARD
            }),
            (140, 151)
        );
    }

    #[test]
    fn servos_hold_their_angles_without_a_fresh_report() {
        let mut controller = Controller::default();
        let raising = Report {
            bucket: RAISE,
            claw: RAISE,
            ..FORWARD
        };
        controller.step(1000, Some(raising));
        let moved = Outputs {
            bucket: 141,
            claw: 151,
            ..OFF
        };
        assert_eq!(controller.step(1251, Some(raising)), moved);
        assert_eq!(controller.step(1251, None), moved);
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
        (any::<u32>(), any::<[i32; 3]>(), any::<[bool; 7]>()).prop_map(
            |(received_ms, [stick_x, stick_y, arm], [toggle, brighter, dimmer, a, b, c, d])| {
                Report {
                    received_ms,
                    stick_x,
                    stick_y,
                    arm,
                    bucket: servo::Buttons { raise: a, lower: b },
                    claw: servo::Buttons { raise: c, lower: d },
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
                bucket: controller.bucket.angle(),
                claw: controller.claw.angle(),
                ..OFF
            };
            prop_assert_eq!(controller.step(now, Some(last)), stopped);
            prop_assert_eq!(controller.step(now, None), stopped);
        }
    }
}
