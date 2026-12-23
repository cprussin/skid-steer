//! Shows the controller's battery level on its light bar.

/// A light bar color.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    /// Red intensity.
    pub red: u8,
    /// Green intensity.
    pub green: u8,
    /// Blue intensity.
    pub blue: u8,
}

/// The color for a battery level from 1 (empty, red) to 255 (full, green). 0
/// means the level is unknown, and is blue.
#[must_use]
pub const fn color(level: u8) -> Color {
    if level == 0 {
        Color {
            red: 0,
            green: 0,
            blue: u8::MAX,
        }
    } else {
        Color {
            red: u8::MAX.saturating_sub(level),
            green: level,
            blue: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_level_is_blue() {
        assert_eq!(
            color(0),
            Color {
                red: 0,
                green: 0,
                blue: 255
            }
        );
    }

    #[test]
    fn the_color_fades_from_red_to_green() {
        assert_eq!(
            color(1),
            Color {
                red: 254,
                green: 1,
                blue: 0
            }
        );
        assert_eq!(
            color(255),
            Color {
                red: 0,
                green: 255,
                blue: 0
            }
        );
    }
}
