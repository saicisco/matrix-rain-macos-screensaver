//! Main Matrix Rain engine

use crate::config::ScreenSaverConfig;
use crate::rendering::{Color, RenderChar, Renderer};
use rand::{rngs::StdRng, Rng, SeedableRng};

use super::RainColumn;

/// Trails are this much longer than the speed setting's base length
const TRAIL_LENGTH_SCALE: f32 = 1.6;
/// Every Nth column also carries a dim background drop
const BACKGROUND_COLUMN_STEP: usize = 2;
/// Background drops fall at this fraction of the foreground speed
const BACKGROUND_SPEED_FACTOR: f32 = 0.6;
/// The main Matrix Rain engine
pub struct MatrixRain {
    /// Configuration
    config: ScreenSaverConfig,
    /// Foreground rain columns (main bright rain)
    columns: Vec<RainColumn>,
    /// Background rain columns (subtle depth layer)
    background_columns: Vec<RainColumn>,
    /// Random number generator
    rng: StdRng,
    /// Character width in pixels
    char_width: f32,
    /// Character height in pixels
    char_height: f32,
    /// Font size
    font_size: f32,
}

impl MatrixRain {
    /// Create a new Matrix Rain engine
    pub fn new(config: ScreenSaverConfig) -> Self {
        let mut rng = StdRng::from_entropy();

        // Calculate character dimensions
        let font_size = 16.0;
        let char_width = font_size * 0.6; // Monospace font ratio
        let char_height = font_size * 1.2; // Include line spacing

        let (columns, background_columns) = build_columns(&config, char_width, &mut rng);

        Self {
            config,
            columns,
            background_columns,
            rng,
            char_width,
            char_height,
            font_size,
        }
    }

    /// Update the animation state
    pub fn update(&mut self) {
        let char_set = self.config.character_set;
        let screen_height = self.config.screen_height as f32;

        // Update foreground columns
        for column in &mut self.columns {
            column.update(&char_set, &mut self.rng);

            // Reset columns that have moved off screen
            if column.is_off_screen(screen_height, self.char_height) {
                // Random chance to start a new column or wait
                if self.rng.gen_bool(0.1) {
                    column.reset(&mut self.rng);
                } else {
                    column.active = false;
                }
            }
        }

        // Randomly activate inactive foreground columns
        for column in &mut self.columns {
            if !column.active && self.rng.gen_bool(0.01) {
                column.reset(&mut self.rng);
            }
        }

        // Update background columns (if enabled)
        if self.config.enable_background_layer {
            for column in &mut self.background_columns {
                column.update(&char_set, &mut self.rng);

                // Reset background columns with lower frequency
                if column.is_off_screen(screen_height, self.char_height) {
                    if self.rng.gen_bool(0.05) {
                        column.reset(&mut self.rng);
                    } else {
                        column.active = false;
                    }
                }
            }

            // Randomly activate inactive background columns (less frequent)
            for column in &mut self.background_columns {
                if !column.active && self.rng.gen_bool(0.005) {
                    column.reset(&mut self.rng);
                }
            }
        }
    }

    /// Render the current state
    pub fn render(&self, renderer: &mut impl Renderer) {
        renderer.clear(Color::BLACK);
        renderer.draw_chars(&self.get_render_data());
        renderer.present();
    }

    /// Get the current configuration
    pub fn config(&self) -> &ScreenSaverConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: ScreenSaverConfig) {
        // If screen dimensions changed, recreate columns
        let dimensions_changed = config.screen_width != self.config.screen_width
            || config.screen_height != self.config.screen_height;

        // If speed changed, update column speeds and max lengths
        let speed_changed = config.speed != self.config.speed;

        self.config = config;

        if dimensions_changed {
            let (columns, background_columns) =
                build_columns(&self.config, self.char_width, &mut self.rng);
            self.columns = columns;
            self.background_columns = background_columns;
        } else if speed_changed {
            let max_length = scaled_trail_length(&self.config);
            let base_speed = self.config.speed.speed_multiplier();

            // Update foreground column speeds
            for column in &mut self.columns {
                column.speed = base_speed * self.rng.gen_range(0.7..=1.3);
                column.max_length = self.rng.gen_range(max_length / 2..=max_length);
            }

            // Update background column speeds
            for column in &mut self.background_columns {
                column.speed = base_speed * BACKGROUND_SPEED_FACTOR * self.rng.gen_range(0.7..=1.3);
                column.max_length = self.rng.gen_range(max_length / 4..=max_length / 2);
            }
        }
    }

    /// Get the number of active columns
    pub fn active_columns(&self) -> usize {
        self.columns.iter().filter(|c| c.active).count()
    }

    /// Get total number of columns
    pub fn total_columns(&self) -> usize {
        self.columns.len()
    }

    /// Get render data without actually rendering (useful for FFI)
    pub fn get_render_data(&self) -> Vec<RenderChar> {
        let mut render_chars = Vec::new();

        if self.config.enable_background_layer {
            for column in &self.background_columns {
                // Background characters are much dimmer and slightly smaller
                self.push_column(
                    column,
                    self.config.shading.background_alpha(),
                    0.9,
                    &mut render_chars,
                );
            }
        }

        for column in &self.columns {
            self.push_column(column, 1.0, 1.0, &mut render_chars);
        }

        render_chars
    }

    /// Append the visible characters of one rain column
    fn push_column(
        &self,
        column: &RainColumn,
        alpha_scale: f32,
        font_scale: f32,
        out: &mut Vec<RenderChar>,
    ) {
        if !column.active {
            return;
        }

        let x_pixel = column.x as f32 * self.char_width;

        for (ch, y_pos, trail_pos) in column.get_trail_positions() {
            let y_pixel = y_pos * self.char_height;

            // Skip characters above or below the screen
            if y_pos < 0.0 || y_pixel > self.config.screen_height as f32 {
                continue;
            }

            // Get color based on position in trail
            let rgba = self
                .config
                .color_scheme
                .shade(trail_pos, self.config.shading);
            let mut color = Color::from_rgba_tuple(rgba);
            color.a *= alpha_scale;

            out.push(RenderChar {
                character: ch,
                x: x_pixel,
                y: y_pixel,
                color,
                font_size: self.font_size * font_scale,
            });
        }
    }
}

/// Base trail length for the configured speed, scaled up for density
fn scaled_trail_length(config: &ScreenSaverConfig) -> usize {
    (config.speed.max_trail_length() as f32 * TRAIL_LENGTH_SCALE).round() as usize
}

/// Create foreground and background columns to fill the configured screen
fn build_columns(
    config: &ScreenSaverConfig,
    char_width: f32,
    rng: &mut impl Rng,
) -> (Vec<RainColumn>, Vec<RainColumn>) {
    let num_columns = (config.screen_width as f32 / char_width).ceil() as usize;
    let max_length = scaled_trail_length(config);
    let base_speed = config.speed.speed_multiplier();

    let columns = (0..num_columns)
        .map(|x| RainColumn::new(x, max_length, base_speed, rng))
        .collect();

    // Background rain is sparser, slower, and has shorter trails
    let background_columns = if config.enable_background_layer {
        (0..num_columns)
            .step_by(BACKGROUND_COLUMN_STEP)
            .map(|x| RainColumn::new(x, max_length / 2, base_speed * BACKGROUND_SPEED_FACTOR, rng))
            .collect()
    } else {
        Vec::new()
    };

    (columns, background_columns)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CharacterSet, ColorScheme, RainSpeed};

    // Mock renderer for testing
    struct MockRenderer {
        width: u32,
        height: u32,
        chars_drawn: Vec<RenderChar>,
    }

    impl MockRenderer {
        fn new(width: u32, height: u32) -> Self {
            Self {
                width,
                height,
                chars_drawn: Vec::new(),
            }
        }
    }

    impl Renderer for MockRenderer {
        fn clear(&mut self, _color: Color) {
            self.chars_drawn.clear();
        }

        fn draw_char(&mut self, render_char: &RenderChar) {
            self.chars_drawn.push(render_char.clone());
        }

        fn present(&mut self) {}

        fn width(&self) -> u32 {
            self.width
        }

        fn height(&self) -> u32 {
            self.height
        }
    }

    #[test]
    fn test_matrix_rain_creation() {
        let config = ScreenSaverConfig::default();
        let matrix = MatrixRain::new(config);

        assert!(matrix.total_columns() > 0);
        assert_eq!(matrix.config().character_set, CharacterSet::Japanese);
    }

    #[test]
    fn test_matrix_rain_update() {
        let config = ScreenSaverConfig::default();
        let mut matrix = MatrixRain::new(config);

        // Run a few updates
        for _ in 0..10 {
            matrix.update();
        }

        // Some columns should be active
        assert!(matrix.active_columns() > 0);
    }

    #[test]
    fn test_matrix_rain_render() {
        let config = ScreenSaverConfig::default();
        let mut matrix = MatrixRain::new(config);
        let mut renderer = MockRenderer::new(1920, 1080);

        // Update a few times to build up trails
        for _ in 0..50 {
            matrix.update();
        }

        // Render
        matrix.render(&mut renderer);

        // Should have rendered some characters
        assert!(!renderer.chars_drawn.is_empty());
    }

    #[test]
    fn test_config_update() {
        let config = ScreenSaverConfig::default();
        let mut matrix = MatrixRain::new(config);

        let original_columns = matrix.total_columns();

        // Update config with different dimensions
        let new_config = ScreenSaverConfig::new(
            CharacterSet::Korean,
            ColorScheme::Purple,
            RainSpeed::Fast,
            2560,
            1440,
        );

        matrix.set_config(new_config);

        // Should have different number of columns for different width
        assert_ne!(matrix.total_columns(), original_columns);
        assert_eq!(matrix.config().character_set, CharacterSet::Korean);
    }

    #[test]
    fn test_speed_affects_columns() {
        let config = ScreenSaverConfig::new(
            CharacterSet::Japanese,
            ColorScheme::MatrixGreen,
            RainSpeed::VerySlow,
            1920,
            1080,
        );
        let slow_matrix = MatrixRain::new(config);

        let config = ScreenSaverConfig::new(
            CharacterSet::Japanese,
            ColorScheme::MatrixGreen,
            RainSpeed::VeryFast,
            1920,
            1080,
        );
        let fast_matrix = MatrixRain::new(config);

        // Fast should have shorter max trail lengths
        assert!(
            slow_matrix.config().speed.max_trail_length()
                > fast_matrix.config().speed.max_trail_length()
        );
    }

    /// Average fraction of screen cells covered by characters over many frames
    fn average_coverage(matrix: &mut MatrixRain) -> f32 {
        for _ in 0..600 {
            matrix.update();
        }
        let rows = matrix.config().screen_height as f32 / matrix.char_height;
        let cells = matrix.total_columns() as f32 * rows;
        let frames = 200;
        let mut total = 0.0;
        for _ in 0..frames {
            matrix.update();
            total += matrix.get_render_data().len() as f32 / cells;
        }
        total / frames as f32
    }

    #[test]
    fn test_rain_is_dense() {
        let mut matrix = MatrixRain::new(ScreenSaverConfig::default());
        let coverage = average_coverage(&mut matrix);
        assert!(coverage >= 0.28, "coverage too sparse: {:.2}", coverage);
    }
}
