//! The boundary between the control logic and the C code that owns the
//! hardware. `cbindgen` generates `control.h` from this file.
//!
//! Structs cross by pointer, so LLVM and GCC need not agree on how to pass them
//! by value.
#![cfg_attr(target_os = "none", no_std)]

use control::{
    battery,
    controller::{Controller, Outputs, Report},
    lights::Buttons,
    servo,
};

/// The controller's state, as Bluepad32 reports it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// The current time on a millisecond clock that may wrap.
    pub now_ms: u32,
    /// When the latest report arrived, on the same clock.
    pub received_ms: u32,
    /// The left stick, positive to the right.
    pub axis_x: i32,
    /// The left stick, positive toward the player.
    pub axis_y: i32,
    /// The right stick, positive toward the player.
    pub axis_ry: i32,
    /// Whether a controller is connected and has reported.
    pub connected: bool,
    /// Whether the button that switches the lights is held.
    pub toggle_lights: bool,
    /// Whether the button that brightens the lights is held.
    pub brighten_lights: bool,
    /// Whether the button that dims the lights is held.
    pub dim_lights: bool,
    /// Whether the button that raises the bucket is held.
    pub raise_bucket: bool,
    /// Whether the button that lowers the bucket is held.
    pub lower_bucket: bool,
    /// Whether the button that raises the claw is held.
    pub raise_claw: bool,
    /// Whether the button that lowers the claw is held.
    pub lower_claw: bool,
}

/// What to send to each output: duty cycles out of 255 for the motors and
/// lights, and pulse widths in microseconds for the servos.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Duties {
    /// The left motor's forward input.
    pub left_forward: u8,
    /// The left motor's reverse input.
    pub left_reverse: u8,
    /// The right motor's forward input.
    pub right_forward: u8,
    /// The right motor's reverse input.
    pub right_reverse: u8,
    /// The arm motor's raising input.
    pub arm_raise: u8,
    /// The arm motor's lowering input.
    pub arm_lower: u8,
    /// The auxiliary lights.
    pub lights: u8,
    /// The bucket servo's pulse width.
    pub bucket_us: u32,
    /// The claw servo's pulse width.
    pub claw_us: u32,
}

/// A light bar color.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    /// Red intensity.
    pub red: u8,
    /// Green intensity.
    pub green: u8,
    /// Blue intensity.
    pub blue: u8,
}

/// Sets `color` to the light bar color for a battery level from 1 to 255, or 0
/// if unknown.
#[unsafe(no_mangle)]
pub const extern "C" fn battery_color(level: u8, color: &mut Color) {
    let battery::Color { red, green, blue } = battery::color(level);
    *color = Color { red, green, blue };
}

impl Input {
    /// The report to act on, if a controller is connected.
    const fn report(self) -> Option<Report> {
        if self.connected {
            Some(Report {
                received_ms: self.received_ms,
                stick_x: self.axis_x,
                stick_y: self.axis_y.saturating_neg(),
                arm: self.axis_ry.saturating_neg(),
                bucket: servo::Buttons {
                    raise: self.raise_bucket,
                    lower: self.lower_bucket,
                },
                claw: servo::Buttons {
                    raise: self.raise_claw,
                    lower: self.lower_claw,
                },
                lights: Buttons {
                    toggle: self.toggle_lights,
                    brighter: self.brighten_lights,
                    dimmer: self.dim_lights,
                },
            })
        } else {
            None
        }
    }
}

impl From<Outputs> for Duties {
    fn from(
        Outputs {
            tracks,
            arm,
            bucket,
            claw,
            lights,
        }: Outputs,
    ) -> Self {
        Self {
            left_forward: duty(tracks.left),
            left_reverse: duty(tracks.left.saturating_neg()),
            right_forward: duty(tracks.right),
            right_reverse: duty(tracks.right.saturating_neg()),
            arm_raise: duty(arm),
            arm_lower: duty(arm.saturating_neg()),
            lights,
            bucket_us: pulse_us(bucket),
            claw_us: pulse_us(claw),
        }
    }
}

/// A servo's pulse width at 0 degrees.
const PULSE_MIN_US: u32 = 544;

/// A servo's pulse width at 180 degrees.
const PULSE_MAX_US: u32 = 2400;

/// The pulse width that moves a servo to `angle` degrees.
fn pulse_us(angle: u8) -> u32 {
    u32::from(angle)
        .saturating_mul(PULSE_MAX_US - PULSE_MIN_US)
        .saturating_div(180)
        .saturating_add(PULSE_MIN_US)
}

/// The duty cycle for the input that `power` drives when positive.
fn duty(power: i16) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_sign_loss,
        reason = "clamped to a u8's range"
    )]
    let duty = power.clamp(0, control::drive::FULL_POWER) as u8;
    duty
}

/// The hardware the control loop drives.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Hardware {
    /// Blocks until the next control step is due, and feeds the watchdog.
    pub wait_for_next_step: extern "C" fn(),
    /// Reads the controller's latest state.
    pub read_input: extern "C" fn(&mut Input),
    /// Applies duty cycles and servo pulses to the outputs.
    pub set_duties: extern "C" fn(&Duties),
}

/// Runs the skid steer. Never returns.
#[unsafe(no_mangle)]
pub extern "C" fn run_control_loop(hardware: &Hardware) -> ! {
    let mut controller = Controller::default();
    loop {
        (hardware.wait_for_next_step)();
        let mut input = Input::default();
        (hardware.read_input)(&mut input);
        (hardware.set_duties)(&controller.step(input.now_ms, input.report()).into());
    }
}

/// Resets the chip through ESP-IDF, which leaves the motors unpowered.
#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe extern "C" {
        safe fn abort() -> !;
    }
    abort()
}

#[cfg(test)]
mod tests {
    use super::*;
    use control::drive::Tracks;

    #[test]
    fn a_disconnected_controller_has_no_report() {
        assert_eq!(Input::default().report(), None);
    }

    #[test]
    fn a_report_points_the_vertical_axis_forward() {
        let input = Input {
            now_ms: 9,
            received_ms: 7,
            axis_x: 3,
            axis_y: -5,
            connected: true,
            ..Input::default()
        };
        assert_eq!(
            input.report(),
            Some(Report {
                received_ms: 7,
                stick_x: 3,
                stick_y: 5,
                ..Report::default()
            })
        );
    }

    #[test]
    fn each_light_button_maps_to_its_own_action() {
        let connected = Input {
            connected: true,
            ..Input::default()
        };
        let lights = |input: Input| input.report().unwrap().lights;
        assert_eq!(
            lights(Input {
                toggle_lights: true,
                ..connected
            }),
            Buttons {
                toggle: true,
                ..Buttons::default()
            }
        );
        assert_eq!(
            lights(Input {
                brighten_lights: true,
                ..connected
            }),
            Buttons {
                brighter: true,
                ..Buttons::default()
            }
        );
        assert_eq!(
            lights(Input {
                dim_lights: true,
                ..connected
            }),
            Buttons {
                dimmer: true,
                ..Buttons::default()
            }
        );
    }

    #[test]
    fn the_right_stick_moves_the_arm_up_when_pushed_away() {
        let input = Input {
            connected: true,
            axis_ry: -5,
            ..Input::default()
        };
        assert_eq!(input.report().unwrap().arm, 5);
    }

    #[test]
    fn each_servo_button_maps_to_its_own_action() {
        let connected = Input {
            connected: true,
            ..Input::default()
        };
        let servos = |input: Input| {
            let report = input.report().unwrap();
            (report.bucket, report.claw)
        };
        let still = servo::Buttons::default();
        let raise = servo::Buttons {
            raise: true,
            ..still
        };
        let lower = servo::Buttons {
            lower: true,
            ..still
        };
        assert_eq!(
            servos(Input {
                raise_bucket: true,
                ..connected
            }),
            (raise, still)
        );
        assert_eq!(
            servos(Input {
                lower_bucket: true,
                ..connected
            }),
            (lower, still)
        );
        assert_eq!(
            servos(Input {
                raise_claw: true,
                ..connected
            }),
            (still, raise)
        );
        assert_eq!(
            servos(Input {
                lower_claw: true,
                ..connected
            }),
            (still, lower)
        );
    }

    const STOPPED: Outputs = Outputs {
        tracks: Tracks { left: 0, right: 0 },
        arm: 0,
        bucket: 0,
        claw: 180,
        lights: 0,
    };

    #[test]
    fn stopped_motors_have_no_duty_and_servos_keep_their_pulses() {
        assert_eq!(
            Duties::from(STOPPED),
            Duties {
                bucket_us: 544,
                claw_us: 2400,
                ..Duties::default()
            }
        );
    }

    #[test]
    fn power_drives_only_the_input_for_its_direction() {
        let stopped = Duties::from(STOPPED);
        let tracks = Tracks {
            left: 255,
            right: -12,
        };
        assert_eq!(
            Duties::from(Outputs {
                tracks,
                arm: 34,
                lights: 50,
                ..STOPPED
            }),
            Duties {
                left_forward: 255,
                right_reverse: 12,
                arm_raise: 34,
                lights: 50,
                ..stopped
            }
        );
        let tracks = Tracks {
            left: -255,
            right: 12,
        };
        assert_eq!(
            Duties::from(Outputs {
                tracks,
                arm: -34,
                ..STOPPED
            }),
            Duties {
                left_reverse: 255,
                right_forward: 12,
                arm_lower: 34,
                ..stopped
            }
        );
    }

    #[test]
    fn the_battery_color_keeps_its_channels() {
        let shown = |level| {
            let mut color = Color::default();
            battery_color(level, &mut color);
            color
        };
        assert_eq!(
            shown(1),
            Color {
                red: 254,
                green: 1,
                blue: 0
            }
        );
        assert_eq!(
            shown(0),
            Color {
                red: 0,
                green: 0,
                blue: 255
            }
        );
    }
}
