//! Color schemes for the Matrix rain effect

use serde::{Deserialize, Serialize};

/// Available color schemes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorScheme {
    /// Classic Matrix green
    #[default]
    MatrixGreen,
    /// Dark blue
    DarkBlue,
    /// Purple/Violet
    Purple,
    /// Orange/Amber
    Orange,
    /// Red
    Red,
    /// Cyan/Aqua
    Cyan,
    /// Yellow/Gold
    Yellow,
    /// Pink/Magenta
    Pink,
    /// White/Silver
    White,
    /// Lime Green
    LimeGreen,
    /// Teal
    Teal,
}

impl ColorScheme {
    /// Get the primary color RGB values (0-255)
    /// Returns (r, g, b) for the brightest/newest character
    pub fn get_primary_color(&self) -> (u8, u8, u8) {
        match self {
            ColorScheme::MatrixGreen => (0, 255, 70),
            ColorScheme::DarkBlue => (0, 150, 255),
            ColorScheme::Purple => (200, 100, 255),
            ColorScheme::Orange => (255, 165, 0),
            ColorScheme::Red => (255, 50, 50),
            ColorScheme::Cyan => (0, 255, 255),
            ColorScheme::Yellow => (255, 255, 0),
            ColorScheme::Pink => (255, 105, 180),
            ColorScheme::White => (255, 255, 255),
            ColorScheme::LimeGreen => (50, 255, 50),
            ColorScheme::Teal => (0, 200, 200),
        }
    }

    /// Get the secondary color RGB values (0-255)
    /// Returns (r, g, b) for mid-trail characters
    pub fn get_secondary_color(&self) -> (u8, u8, u8) {
        let (r, g, b) = self.get_primary_color();
        // Darken by about 40%
        (
            (r as f32 * 0.6) as u8,
            (g as f32 * 0.6) as u8,
            (b as f32 * 0.6) as u8,
        )
    }

    /// Get the tertiary color RGB values (0-255)
    /// Returns (r, g, b) for oldest/fading characters
    pub fn get_tertiary_color(&self) -> (u8, u8, u8) {
        let (r, g, b) = self.get_primary_color();
        // Darken by about 70%
        (
            (r as f32 * 0.3) as u8,
            (g as f32 * 0.3) as u8,
            (b as f32 * 0.3) as u8,
        )
    }

    /// Get color with alpha transparency (0.0 = transparent, 1.0 = opaque)
    /// Returns (r, g, b, a) with RGB in 0-255 range and alpha in 0.0-1.0 range
    ///
    /// Classic Matrix effect:
    /// - Leading characters (0.0-0.15): Bright primary color
    /// - Mid trail (0.15-0.5): Medium brightness
    /// - Tail (0.5-1.0): Fading to black
    pub fn get_color_with_alpha(&self, position_in_trail: f32) -> (u8, u8, u8, f32) {
        let (r, g, b) = if position_in_trail < 0.15 {
            // Leading characters use the scheme's brightest color
            self.get_primary_color()
        } else if position_in_trail < 0.5 {
            // Medium brightness in mid-trail
            self.get_secondary_color()
        } else {
            // Fading tail
            self.get_tertiary_color()
        };

        // Alpha decreases more gradually for a longer visible trail
        let alpha = if position_in_trail < 0.1 {
            1.0 // Leading characters fully opaque
        } else {
            // Smooth fade from 1.0 to 0.0
            (1.0 - (position_in_trail - 0.1) / 0.9).clamp(0.0, 1.0)
        };

        (r, g, b, alpha)
    }

    /// Get all available color schemes
    pub fn all_schemes() -> Vec<ColorScheme> {
        vec![
            ColorScheme::MatrixGreen,
            ColorScheme::DarkBlue,
            ColorScheme::Purple,
            ColorScheme::Orange,
            ColorScheme::Red,
            ColorScheme::Cyan,
            ColorScheme::Yellow,
            ColorScheme::Pink,
            ColorScheme::White,
            ColorScheme::LimeGreen,
            ColorScheme::Teal,
        ]
    }
}

/// How brightness falls off along each rain trail
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Shading {
    /// Three color steps with a gentle, linear fade
    #[default]
    Classic,
    /// High contrast: bright heads with a fast drop-off into dark tails
    Punchy,
    /// Classic brightness, but one smooth gradient instead of color steps
    Smooth,
    /// Brighter overall: long, slowly fading trails and a stronger background
    Glowing,
    /// Low contrast and darker overall: dim trails and a faint background
    Moody,
}

impl Shading {
    /// Opacity multiplier for the dim background rain layer
    pub fn background_alpha(&self) -> f32 {
        match self {
            Shading::Classic => 0.3,
            Shading::Punchy => 0.2,
            Shading::Smooth => 0.3,
            Shading::Glowing => 0.45,
            Shading::Moody => 0.15,
        }
    }
}

impl ColorScheme {
    /// Color and opacity at `position_in_trail` (0.0 head, 1.0 tail) for `shading`
    pub fn shade(&self, position_in_trail: f32, shading: Shading) -> (u8, u8, u8, f32) {
        match shading {
            Shading::Classic => self.get_color_with_alpha(position_in_trail),
            Shading::Punchy => self.punchy_shade(position_in_trail),
            Shading::Smooth => self.smooth_shade(position_in_trail),
            Shading::Glowing => self.glowing_shade(position_in_trail),
            Shading::Moody => self.moody_shade(position_in_trail),
        }
    }

    /// Smooth primary-to-tertiary gradient with a cubic (fast) opacity drop-off
    fn punchy_shade(&self, position_in_trail: f32) -> (u8, u8, u8, f32) {
        let pos = position_in_trail.clamp(0.0, 1.0);
        let (r, g, b) = blend(
            self.get_primary_color(),
            self.get_tertiary_color(),
            pos / 0.4,
        );
        (r, g, b, (1.0 - pos).powi(3))
    }

    /// Classic opacity, with color blended smoothly through all three shades
    fn smooth_shade(&self, position_in_trail: f32) -> (u8, u8, u8, f32) {
        let pos = position_in_trail.clamp(0.0, 1.0);
        let (r, g, b) = self.three_shade_gradient(pos, 0.5);
        let alpha = if pos < 0.1 {
            1.0
        } else {
            1.0 - (pos - 0.1) / 0.9
        };
        (r, g, b, alpha)
    }

    /// Bright color held longer, with a slow quadratic opacity fade
    fn glowing_shade(&self, position_in_trail: f32) -> (u8, u8, u8, f32) {
        let pos = position_in_trail.clamp(0.0, 1.0);
        let (r, g, b) = self.three_shade_gradient(pos, 0.6);
        let fade = ((pos - 0.1) / 0.9).max(0.0);
        (r, g, b, 1.0 - fade * fade)
    }

    /// Starts at the medium shade and stays dim throughout
    fn moody_shade(&self, position_in_trail: f32) -> (u8, u8, u8, f32) {
        let pos = position_in_trail.clamp(0.0, 1.0);
        let (r, g, b) = blend(self.get_secondary_color(), self.get_tertiary_color(), pos);
        (r, g, b, 0.7 * (1.0 - pos).powf(1.5))
    }

    /// Primary to secondary until `midpoint`, then secondary to tertiary
    fn three_shade_gradient(&self, pos: f32, midpoint: f32) -> (u8, u8, u8) {
        if pos < midpoint {
            blend(
                self.get_primary_color(),
                self.get_secondary_color(),
                pos / midpoint,
            )
        } else {
            let t = (pos - midpoint) / (1.0 - midpoint);
            blend(self.get_secondary_color(), self.get_tertiary_color(), t)
        }
    }
}

/// Linear blend between two colors; `t` is clamped to 0.0..=1.0
fn blend(from: (u8, u8, u8), to: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matrix_green_colors() {
        let scheme = ColorScheme::MatrixGreen;
        let primary = scheme.get_primary_color();
        let secondary = scheme.get_secondary_color();
        let tertiary = scheme.get_tertiary_color();

        assert_eq!(primary, (0, 255, 70));
        assert!(secondary.1 < primary.1); // Green channel should be darker
        assert!(tertiary.1 < secondary.1); // Even darker
    }

    #[test]
    fn test_all_color_schemes() {
        let schemes = ColorScheme::all_schemes();
        assert_eq!(schemes.len(), 11);

        for scheme in schemes {
            let (r, g, b) = scheme.get_primary_color();
            // At least one channel should be fairly bright
            assert!(r > 0 || g > 0 || b > 0);
        }
    }

    #[test]
    fn test_color_with_alpha() {
        let scheme = ColorScheme::MatrixGreen;

        // Test head of trail (bright)
        let (r, g, b, a) = scheme.get_color_with_alpha(0.1);
        assert!(a > 0.8);
        assert_eq!((r, g, b), scheme.get_primary_color());

        // Test middle of trail
        let (_, _, _, a) = scheme.get_color_with_alpha(0.5);
        assert!(a > 0.3 && a < 0.7);

        // Test end of trail (faded)
        let (_, _, _, a) = scheme.get_color_with_alpha(0.9);
        assert!(a < 0.2);
    }

    #[test]
    fn test_leading_character_uses_scheme_color() {
        for scheme in ColorScheme::all_schemes() {
            let (r, g, b, a) = scheme.get_color_with_alpha(0.0);
            assert_eq!((r, g, b), scheme.get_primary_color(), "{:?}", scheme);
            assert_eq!(a, 1.0);
        }
    }

    #[test]
    fn test_classic_shading_matches_original_curve() {
        let scheme = ColorScheme::MatrixGreen;
        for i in 0..=20 {
            let pos = i as f32 / 20.0;
            assert_eq!(
                scheme.shade(pos, Shading::Classic),
                scheme.get_color_with_alpha(pos)
            );
        }
    }

    #[test]
    fn test_punchy_head_is_full_primary() {
        for scheme in ColorScheme::all_schemes() {
            let (r, g, b, a) = scheme.shade(0.0, Shading::Punchy);
            assert_eq!((r, g, b), scheme.get_primary_color());
            assert_eq!(a, 1.0);
        }
    }

    #[test]
    fn test_punchy_drops_off_faster_than_classic() {
        let scheme = ColorScheme::MatrixGreen;
        let (_, _, _, classic) = scheme.shade(0.3, Shading::Classic);
        let (_, _, _, punchy) = scheme.shade(0.3, Shading::Punchy);
        assert!(punchy < classic * 0.6, "punchy {punchy}, classic {classic}");

        let (_, _, _, tail) = scheme.shade(0.9, Shading::Punchy);
        assert!(tail < 0.05);
    }

    /// Every shading except Classic, which has deliberate color steps
    const GRADIENT_SHADINGS: [Shading; 4] = [
        Shading::Punchy,
        Shading::Smooth,
        Shading::Glowing,
        Shading::Moody,
    ];

    #[test]
    fn test_gradient_shadings_fade_smoothly() {
        let scheme = ColorScheme::MatrixGreen;
        for shading in GRADIENT_SHADINGS {
            let mut previous = scheme.shade(0.0, shading);
            for i in 1..=100 {
                let current = scheme.shade(i as f32 / 100.0, shading);
                assert!(
                    current.3 <= previous.3,
                    "{:?} alpha must never rise",
                    shading
                );
                // No visible color bands: green changes gradually
                assert!(
                    (previous.1 as i32 - current.1 as i32).abs() <= 8,
                    "{:?} has a color band",
                    shading
                );
                previous = current;
            }
            assert!(
                current_tail_alpha(scheme, shading) < 0.05,
                "{:?} tail",
                shading
            );
        }
    }

    fn current_tail_alpha(scheme: ColorScheme, shading: Shading) -> f32 {
        scheme.shade(1.0, shading).3
    }

    #[test]
    fn test_smooth_keeps_classic_brightness() {
        let scheme = ColorScheme::MatrixGreen;
        for i in 0..=20 {
            let pos = i as f32 / 20.0;
            let classic = scheme.shade(pos, Shading::Classic).3;
            let smooth = scheme.shade(pos, Shading::Smooth).3;
            assert!((classic - smooth).abs() < 1e-6, "alpha differs at {pos}");
        }
        assert_eq!(
            Shading::Smooth.background_alpha(),
            Shading::Classic.background_alpha()
        );
        let (r, g, b, _) = scheme.shade(0.0, Shading::Smooth);
        assert_eq!((r, g, b), scheme.get_primary_color());
    }

    #[test]
    fn test_glowing_is_brighter_than_classic() {
        let scheme = ColorScheme::MatrixGreen;
        for i in 0..20 {
            let pos = i as f32 / 20.0;
            let classic = scheme.shade(pos, Shading::Classic).3;
            let glowing = scheme.shade(pos, Shading::Glowing).3;
            assert!(glowing >= classic - 1e-6, "dimmer at {pos}");
        }
        assert!(
            scheme.shade(0.5, Shading::Glowing).3 > scheme.shade(0.5, Shading::Classic).3 + 0.15
        );
        assert!(Shading::Glowing.background_alpha() > Shading::Classic.background_alpha());
        let (r, g, b, a) = scheme.shade(0.0, Shading::Glowing);
        assert_eq!(((r, g, b), a), (scheme.get_primary_color(), 1.0));
    }

    #[test]
    fn test_moody_is_dim_and_low_contrast() {
        for scheme in ColorScheme::all_schemes() {
            let (_, g, _, a) = scheme.shade(0.0, Shading::Moody);
            assert!(a <= 0.75, "{:?} head too bright", scheme);
            if scheme == ColorScheme::MatrixGreen {
                assert!(
                    g < scheme.get_primary_color().1,
                    "head should not be full primary"
                );
            }
        }
        assert!(Shading::Moody.background_alpha() < Shading::Classic.background_alpha());
    }

    #[test]
    fn test_punchy_background_is_dimmer() {
        assert_eq!(Shading::Classic.background_alpha(), 0.3);
        assert!(Shading::Punchy.background_alpha() < Shading::Classic.background_alpha());
    }

    #[test]
    fn test_default_shading_is_classic() {
        assert_eq!(Shading::default(), Shading::Classic);
    }

    #[test]
    fn test_default_color_scheme() {
        assert_eq!(ColorScheme::default(), ColorScheme::MatrixGreen);
    }

    #[test]
    fn test_color_progression() {
        let scheme = ColorScheme::DarkBlue;
        let primary = scheme.get_primary_color();
        let secondary = scheme.get_secondary_color();
        let tertiary = scheme.get_tertiary_color();

        // Each level should be darker than the previous
        assert!(primary.0 >= secondary.0);
        assert!(primary.1 >= secondary.1);
        assert!(primary.2 >= secondary.2);
        assert!(secondary.0 >= tertiary.0);
        assert!(secondary.1 >= tertiary.1);
        assert!(secondary.2 >= tertiary.2);
    }
}
