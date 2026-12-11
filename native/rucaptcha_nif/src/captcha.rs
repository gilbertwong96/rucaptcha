use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageBuffer, ImageFormat, Rgba};
use imageproc::drawing::{draw_cubic_bezier_curve_mut, draw_filled_ellipse_mut};
use jpeg_encoder::SamplingFactor;
use rand::rngs::SmallRng;
use rand::{Rng, RngExt, SeedableRng};
use std::collections::HashMap;
use std::io::{BufWriter, Cursor};
use std::sync::{Arc, LazyLock};

type Canvas = ImageBuffer<Rgba<u8>, Vec<u8>>;

const CHARACTERS: [char; 54] = [
    '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'M',
    'N', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'a', 'b', 'c', 'd', 'e', 'f', 'g',
    'h', 'j', 'k', 'm', 'n', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
];

// https://coolors.co/cc0b8f-7c0abe-5700c8-3c2ea4-3d56a8-3fa67e-45bb30-69d003-a0d003-d8db02
const COLORS: [Rgba<u8>; 14] = [
    Rgba([197, 166, 3, 255]),
    Rgba([187, 87, 5, 255]),
    Rgba([176, 7, 7, 255]),
    Rgba([186, 9, 56, 255]),
    Rgba([204, 11, 143, 255]),
    Rgba([124, 10, 190, 255]),
    Rgba([87, 0, 200, 255]),
    Rgba([61, 86, 168, 255]),
    Rgba([63, 166, 126, 255]),
    Rgba([69, 187, 48, 255]),
    Rgba([105, 208, 3, 255]),
    Rgba([160, 208, 3, 255]),
    Rgba([216, 219, 2, 255]),
    Rgba([50, 50, 50, 255]),
];

const JPEG_QUALITY: u8 = 75;

/// Quantile levels per grain table, three of them packed into one 32 bit word.
const GRAIN_LEVELS: usize = 1024;
const GRAIN_LEVEL_BITS: u32 = 10;
const GRAIN_LEVEL_MASK: u32 = GRAIN_LEVELS as u32 - 1;
const GRAIN_FIXED_POINT: f64 = 256.0;

/// The font sizes below are tuned for this height, everything else scales from it.
const REFERENCE_HEIGHT: f32 = 70.0;
const TOP_RATIO: f32 = 8.0 / REFERENCE_HEIGHT;

const SCALE_SM: f32 = 32.0;
const SCALE_MD: f32 = 45.0;
const SCALE_LG: f32 = 55.0;

static FONT_0: LazyLock<FontRef<'static>> = LazyLock::new(|| {
    FontRef::try_from_slice(include_bytes!("../fonts/FuzzyBubbles-Regular.ttf"))
        .expect("FuzzyBubbles-Regular.ttf is not a valid font")
});

static FONT_1: LazyLock<FontRef<'static>> = LazyLock::new(|| {
    FontRef::try_from_slice(include_bytes!("../fonts/Handlee-Regular.ttf"))
        .expect("Handlee-Regular.ttf is not a valid font")
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    WebP,
}

impl Format {
    pub fn parse(format: &str) -> Self {
        match format {
            "jpg" | "jpeg" => Format::Jpeg,
            "webp" => Format::WebP,
            _ => Format::Png,
        }
    }
}

pub struct Captcha {
    pub text: String,
    pub image: Vec<u8>,
}

pub struct CaptchaBuilder {
    length: usize,
    width: u32,
    height: u32,
    difficulty: usize,
    line: bool,
    noise: bool,
    circle: bool,
    format: Format,
}

impl Default for CaptchaBuilder {
    fn default() -> Self {
        CaptchaBuilder {
            length: 4,
            width: 220,
            height: 70,
            difficulty: 5,
            line: true,
            noise: false,
            circle: true,
            format: Format::Png,
        }
    }
}

impl CaptchaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn length(mut self, length: usize) -> Self {
        self.length = length.clamp(1, 10);
        self
    }

    pub fn difficulty(mut self, difficulty: usize) -> Self {
        self.difficulty = difficulty.clamp(1, 10);
        self
    }

    pub fn line(mut self, line: bool) -> Self {
        self.line = line;
        self
    }

    pub fn noise(mut self, noise: bool) -> Self {
        self.noise = noise;
        self
    }

    pub fn circle(mut self, circle: bool) -> Self {
        self.circle = circle;
        self
    }

    pub fn width(mut self, width: u32) -> Self {
        self.width = width.clamp(64, 1024);
        self
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = height.clamp(32, 512);
        self
    }

    pub fn format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    pub fn build(self) -> Captcha {
        let format = self.format;
        let (text, canvas) = self.render();

        Captcha {
            text,
            image: encode(canvas, format),
        }
    }

    fn render(self) -> (String, Canvas) {
        let mut rng = rand::rng();
        let text = random_text(self.length, &mut rng);
        let mut canvas =
            ImageBuffer::from_pixel(self.width, self.height, Rgba([255, 255, 255, 255]));

        self.draw_characters(&text, &mut canvas, &mut rng);

        if self.noise {
            add_grain(&mut canvas, self.difficulty, rng.random::<u64>());
        }

        // imageproc's blend rounds a few antialiased pixels to alpha 254, and a
        // captcha has no reason to be translucent.
        canvas.pixels_mut().for_each(|pixel| pixel.0[3] = 255);

        (text, canvas)
    }

    fn draw_characters(&self, text: &str, canvas: &mut Canvas, rng: &mut impl Rng) {
        let height = canvas.height() as f32;
        let step = (canvas.width().saturating_sub(20)) / text.len() as u32;
        let top = (height * TOP_RATIO).round() as u32;

        // Glyphs are sized from the canvas height so every preset looks like the
        // same design at a different scale.
        let scale = match text.len() {
            1..=3 => SCALE_LG,
            4..=5 => SCALE_MD,
            _ => SCALE_SM,
        } * (height / REFERENCE_HEIGHT);

        let xscale = scale - rng.random_range(0.0..scale * 0.2);
        let yscale = height - rng.random_range(0.0..height * 0.2);
        // Narrow canvases would otherwise pile the glyphs on top of each other.
        let xscale = xscale.min(step as f32 * 1.15);

        let text_colors = colors(text.len(), rng);
        let background_colors = colors(text.len(), rng);

        // Background first, so the characters stay on top of it.
        if self.circle {
            for color in &background_colors {
                if self.line {
                    draw_interference_line(1, canvas, *color, rng);
                }

                draw_interference_ellipse(1, canvas, *color, rng);
            }
        }

        let (font_id, font) = match rng.random_range(0..2) {
            0 => (0, &*FONT_0),
            _ => (1, &*FONT_1),
        };

        let mut masks = HashMap::new();

        for (i, character) in text.chars().enumerate() {
            let color = text_colors[i];

            for j in 0..rng.random_range(1..4) {
                let offset = j * rng.random_range(0..2);
                let pen_x = 10 + offset + (i as u32 * step) as i32;

                if let Some(mask) = glyph_mask(
                    &mut masks,
                    font,
                    font_id,
                    character,
                    xscale + offset as f32,
                    yscale,
                ) {
                    draw_glyph(canvas, color, pen_x, top as i32, mask);
                }
            }
        }
    }
}

/// Two draws of the same character at the same canvas height share a mask, so
/// the key rounds the scale; a quarter pixel is invisible and keeps the reuse
/// within a single generation.
const SCALE_STEP: f32 = 0.25;

/// Font, character and the rounded horizontal and vertical scale.
type MaskKey = (u8, char, u16, u16);

type MaskCache = HashMap<MaskKey, Option<Arc<GlyphMask>>>;

struct GlyphMask {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    coverage: Vec<u8>,
}

impl GlyphMask {
    fn rasterize(
        font: &FontRef<'static>,
        character: char,
        scale_x: f32,
        scale_y: f32,
    ) -> Option<Self> {
        let scaled = font.as_scaled(PxScale {
            x: scale_x,
            y: scale_y,
        });
        // The pen sits at the origin of the text box and the glyph hangs off the
        // baseline, one ascent below the top of the box.
        let glyph = ab_glyph::Glyph {
            position: ab_glyph::point(0.0, scaled.ascent()),
            ..scaled.scaled_glyph(character)
        };
        let outlined = font.outline_glyph(glyph)?;
        let bounds = outlined.px_bounds();
        let (width, height) = (bounds.width().ceil(), bounds.height().ceil());

        if width < 1.0 || height < 1.0 {
            return None;
        }

        let (width, height) = (width as u32, height as u32);
        let mut coverage = vec![0u8; (width * height) as usize];

        outlined.draw(|x, y, value| {
            coverage[(y * width + x) as usize] = (value * 255.0).round() as u8;
        });

        Some(Self {
            left: bounds.min.x.round() as i32,
            top: bounds.min.y.round() as i32,
            width,
            height,
            coverage,
        })
    }
}

fn glyph_mask<'a>(
    masks: &'a mut MaskCache,
    font: &FontRef<'static>,
    font_id: u8,
    character: char,
    scale_x: f32,
    scale_y: f32,
) -> Option<&'a GlyphMask> {
    let key = (
        font_id,
        character,
        (scale_x / SCALE_STEP).round() as u16,
        (scale_y / SCALE_STEP).round() as u16,
    );

    masks
        .entry(key)
        .or_insert_with(|| {
            GlyphMask::rasterize(
                font,
                character,
                key.2 as f32 * SCALE_STEP,
                key.3 as f32 * SCALE_STEP,
            )
            .map(Arc::new)
        })
        .as_deref()
}

fn draw_glyph(canvas: &mut Canvas, color: Rgba<u8>, pen_x: i32, pen_y: i32, mask: &GlyphMask) {
    let canvas_width = canvas.width() as i32;
    let canvas_height = canvas.height() as i32;
    let left = pen_x + mask.left;
    let top = pen_y + mask.top;

    for row in 0..mask.height as i32 {
        let y = top + row;

        if !(0..canvas_height).contains(&y) {
            continue;
        }

        for column in 0..mask.width as i32 {
            let x = left + column;

            if !(0..canvas_width).contains(&x) {
                continue;
            }

            let alpha = mask.coverage[(row as u32 * mask.width + column as u32) as usize] as u32;

            if alpha == 0 {
                continue;
            }

            let pixel = canvas.get_pixel_mut(x as u32, y as u32);

            for (channel, &source) in pixel.0[..3].iter_mut().zip(color.0[..3].iter()) {
                let blended = (source as u32 * alpha + *channel as u32 * (255 - alpha)) / 255;
                *channel = blended as u8;
            }
        }
    }
}

fn random_text(length: usize, rng: &mut impl Rng) -> String {
    (0..length)
        .map(|_| CHARACTERS[rng.random_range(0..CHARACTERS.len())])
        .collect()
}

fn colors(length: usize, rng: &mut impl Rng) -> Vec<Rgba<u8>> {
    let start = rng.random_range(0..COLORS.len());

    (0..length)
        .map(|i| COLORS[(start + i) % COLORS.len()])
        .collect()
}

fn draw_interference_line(amount: usize, canvas: &mut Canvas, color: Rgba<u8>, rng: &mut impl Rng) {
    let width = canvas.width() as f32;
    let height = canvas.height() as f32;

    for _ in 0..amount {
        let start = (5.0, rng.random_range(5.0..height / 2.0));
        let end = (width - 5.0, rng.random_range(5.0..height - 5.0));
        let control_1 = (
            rng.random_range(width / 6.0..width / 4.0 * 3.0),
            rng.random_range(5.0..height - 5.0),
        );
        let control_2 = (
            rng.random_range(width / 12.0..width / 12.0 * 3.0),
            rng.random_range(5.0..height - 5.0),
        );

        draw_cubic_bezier_curve_mut(canvas, start, end, control_1, control_2, color);
    }
}

fn draw_interference_ellipse(
    amount: usize,
    canvas: &mut Canvas,
    color: Rgba<u8>,
    rng: &mut impl Rng,
) {
    for _ in 0..amount {
        let radius = rng.random_range(10..20);
        let x = rng.random_range(0..canvas.width().saturating_sub(25).max(1)) as i32;
        let y = rng.random_range(0..canvas.height().saturating_sub(15).max(1)) as i32;

        draw_filled_ellipse_mut(canvas, (x, y), radius, radius, color);
    }
}

fn encode(canvas: Canvas, format: Format) -> Vec<u8> {
    let mut bytes = Vec::new();

    match format {
        Format::Png => {
            // Paeth costs a couple of percent in size and is twice as fast as
            // the adaptive filter image picks by default. `CompressionType::Fast`
            // routes to fdeflate, which measured four times as fast as
            // libdeflater and eight times as fast as zlib-rs on this canvas.
            let encoder = PngEncoder::new_with_quality(
                BufWriter::new(Cursor::new(&mut bytes)),
                CompressionType::Fast,
                FilterType::Paeth,
            );

            image::DynamicImage::ImageRgba8(canvas)
                .write_with_encoder(encoder)
                .expect("failed to encode the captcha image");
        }
        Format::Jpeg => {
            // JPEG has no alpha channel, and jpeg-encoder is twice as fast as
            // the one in image.
            let mut rgb = Vec::with_capacity(canvas.len() / 4 * 3);
            for pixel in canvas.as_raw().as_chunks::<4>().0 {
                rgb.extend_from_slice(&pixel[..3]);
            }

            let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, JPEG_QUALITY);
            // Without this the encoder drops to 4:2:0, which smears the thin
            // interference lines the captcha leans on.
            encoder.set_sampling_factor(SamplingFactor::F_1_1);
            encoder
                .encode(
                    &rgb,
                    canvas.width() as u16,
                    canvas.height() as u16,
                    jpeg_encoder::ColorType::Rgb,
                )
                .expect("failed to encode the captcha image");
        }
        Format::WebP => {
            canvas
                .write_to(&mut Cursor::new(&mut bytes), ImageFormat::WebP)
                .expect("failed to encode the captcha image");
        }
    }

    bytes
}

/// Independent gaussian sample per colour channel, leaving alpha alone.
///
/// `imageproc::noise::gaussian_noise_mut` does the same but seeds a ChaCha
/// generator and also perturbs alpha, which made noisy captchas translucent.
///
/// The sample comes from a table of exact normal quantiles rather than a draw
/// per channel: three levels are picked out of one 32 bit word, and the delta
/// is applied in integer arithmetic.
fn add_grain(canvas: &mut Canvas, difficulty: usize, seed: u64) {
    if difficulty <= 1 {
        return;
    }

    let table = &GRAIN_TABLES[difficulty - 1];
    let mut rng = SmallRng::seed_from_u64(seed);

    for pixel in canvas.pixels_mut() {
        let word = rng.next_u32();

        for (index, channel) in pixel.0[..3].iter_mut().enumerate() {
            let level = ((word >> (index as u32 * GRAIN_LEVEL_BITS)) & GRAIN_LEVEL_MASK) as usize;
            let delta = (table[level] + 128) >> 8;
            *channel = (*channel as i32 + delta).clamp(0, 255) as u8;
        }
    }
}

/// Quantile tables for the ten difficulties, in 1/256 of a colour level.
///
/// The spread of a difficulty is `10 * (difficulty - 1)` around
/// `difficulty - 1`, so the tables only depend on the difficulty.
static GRAIN_TABLES: LazyLock<Vec<Vec<i32>>> =
    LazyLock::new(|| (1..=10).map(grain_table).collect());

fn grain_table(difficulty: usize) -> Vec<i32> {
    let mean = (difficulty - 1) as f64;
    let stddev = (10 * difficulty - 10) as f64;

    (0..GRAIN_LEVELS)
        .map(|level| {
            let quantile = (level as f64 + 0.5) / GRAIN_LEVELS as f64;
            ((mean + stddev * inverse_normal_cdf(quantile)) * GRAIN_FIXED_POINT).round() as i32
        })
        .collect()
}

/// Acklam's rational approximation of the inverse normal CDF, |error| < 1.15e-9.
fn inverse_normal_cdf(p: f64) -> f64 {
    #[rustfmt::skip]
    const A: [f64; 6] = [
        -3.969683028665376e+01, 2.209460984245205e+02, -2.759285104469687e+02,
        1.38357751867269e+02, -3.066479806614716e+01, 2.506628277459239e+00,
    ];
    #[rustfmt::skip]
    const B: [f64; 5] = [
        -5.447609879822406e+01, 1.615858368580409e+02, -1.556989798598866e+02,
        6.680131188771972e+01, -1.328068155288572e+01,
    ];
    #[rustfmt::skip]
    const C: [f64; 6] = [
        -7.784894002430293e-03, -3.223964580411365e-01, -2.400758277161838e+00,
        -2.549732539343734e+00, 4.374664141464968e+00, 2.938163982698783e+00,
    ];
    #[rustfmt::skip]
    const D: [f64; 4] = [
        7.784695709041462e-03, 3.224671290700398e-01, 2.445134137142996e+00,
        3.754408661907416e+00,
    ];

    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();

        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;

        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();

        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_a_mask_for_the_same_scale() {
        let mut masks = MaskCache::new();
        let first: *const GlyphMask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 63.0).unwrap();
        let second: *const GlyphMask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 63.0).unwrap();

        assert_eq!(first, second);
    }

    #[test]
    fn rasterizes_again_when_the_scale_changes() {
        let mut masks = MaskCache::new();
        let first: *const GlyphMask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 63.0).unwrap();
        let wider: *const GlyphMask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 50.0, 63.0).unwrap();
        let taller: *const GlyphMask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 68.0).unwrap();

        assert_ne!(first, wider);
        assert_ne!(first, taller);
    }

    #[test]
    fn a_mask_covers_the_glyph_and_nothing_else() {
        let mut masks = MaskCache::new();
        let mask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 63.0).unwrap();
        let ink = mask.coverage.iter().filter(|v| **v > 0).count();

        assert!(
            ink > 50,
            "expected a rasterized glyph, got {ink} covered pixels"
        );
        assert!(mask.width > 10 && mask.height > 20);
        assert_eq!(mask.coverage.len(), (mask.width * mask.height) as usize);
    }

    #[test]
    fn drawing_a_mask_leaves_the_rest_of_the_canvas_alone() {
        let mut canvas: Canvas = ImageBuffer::from_pixel(220, 70, Rgba([255, 255, 255, 255]));
        let mut masks = MaskCache::new();
        let mask = glyph_mask(&mut masks, &FONT_0, 0, 'A', 45.0, 63.0).unwrap();
        let (left, top) = (mask.left, mask.top);
        let (width, height) = (mask.width, mask.height);

        draw_glyph(&mut canvas, Rgba([0, 0, 0, 255]), 10, 8, mask);

        let inked = canvas
            .pixels()
            .filter(|p| p.0[..3] != [255, 255, 255])
            .count();
        assert!(inked > 0);
        assert_eq!(canvas.get_pixel(219, 69).0, [255, 255, 255, 255]);

        for (x, y, pixel) in canvas.enumerate_pixels() {
            let inside = (left + 10..left + 10 + width as i32).contains(&(x as i32))
                && (top + 8..top + 8 + height as i32).contains(&(y as i32));

            if !inside {
                assert_eq!(
                    pixel.0,
                    [255, 255, 255, 255],
                    "ink outside the mask at {x},{y}"
                );
            }
        }
    }

    #[test]
    fn parses_formats() {
        assert_eq!(Format::parse("png"), Format::Png);
        assert_eq!(Format::parse("jpg"), Format::Jpeg);
        assert_eq!(Format::parse("jpeg"), Format::Jpeg);
        assert_eq!(Format::parse("webp"), Format::WebP);
        assert_eq!(Format::parse("gif"), Format::Png);
    }

    #[test]
    fn clamps_out_of_range_options() {
        assert_eq!(CaptchaBuilder::new().length(0).build().text.len(), 1);
        assert_eq!(CaptchaBuilder::new().length(42).build().text.len(), 10);
        assert_eq!(CaptchaBuilder::new().difficulty(0).difficulty, 1);
        assert_eq!(CaptchaBuilder::new().difficulty(42).difficulty, 10);
    }

    #[test]
    fn draws_every_preset_size() {
        for (width, height) in [(220, 70), (200, 70), (200, 50), (150, 50), (300, 100)] {
            let image = CaptchaBuilder::new()
                .width(width)
                .height(height)
                .build()
                .image;
            let decoded = image::load_from_memory(&image).expect("image does not decode");

            assert_eq!(
                (decoded.width(), decoded.height()),
                (width, height),
                "{width}x{height} did not render"
            );
        }
    }

    #[test]
    fn clamps_absurd_sizes() {
        let image = CaptchaBuilder::new().width(1).height(1).build().image;
        let decoded = image::load_from_memory(&image).expect("image does not decode");

        assert_eq!((decoded.width(), decoded.height()), (64, 32));
    }

    #[test]
    fn draws_the_requested_length() {
        assert_eq!(CaptchaBuilder::new().length(6).build().text.len(), 6);
    }

    #[test]
    fn encodes_every_format() {
        let png = CaptchaBuilder::new().build().image;
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));

        let jpeg = CaptchaBuilder::new().format(Format::Jpeg).build().image;
        assert!(jpeg.starts_with(&[0xFF, 0xD8, 0xFF]));

        let webp = CaptchaBuilder::new().format(Format::WebP).build().image;
        assert!(webp.starts_with(b"RIFF"));
        assert_eq!(&webp[8..12], b"WEBP");
    }

    #[test]
    fn decodes_back_to_the_canvas_size() {
        for format in [Format::Png, Format::Jpeg, Format::WebP] {
            let image = CaptchaBuilder::new().format(format).build().image;
            let decoded = image::load_from_memory(&image).expect("image does not decode");

            assert_eq!(decoded.width(), 220);
            assert_eq!(decoded.height(), 70);
        }
    }

    #[test]
    fn jpeg_keeps_the_colours() {
        let (_, canvas) = CaptchaBuilder::new().render();
        let jpeg = encode(canvas.clone(), Format::Jpeg);
        let decoded = image::load_from_memory(&jpeg)
            .expect("jpeg does not decode")
            .to_rgb8();

        // A channel swap or a wrong row stride would throw these apart.
        for channel in 0..3 {
            let error = mean_abs_error(&canvas, &decoded, channel);

            assert!(error < 15.0, "channel {channel} drifted by {error}");
        }
    }

    #[test]
    fn inverse_normal_cdf_matches_the_standard_table() {
        assert!(inverse_normal_cdf(0.5).abs() < 1e-12);
        assert!((inverse_normal_cdf(0.975) - 1.959_963_984_540_054).abs() < 1e-6);
        assert!((inverse_normal_cdf(0.025) + 1.959_963_984_540_054).abs() < 1e-6);
        assert!((inverse_normal_cdf(0.001) + 3.090_232_306_174_811).abs() < 1e-5);
    }

    #[test]
    fn grain_matches_the_requested_distribution() {
        let mut canvas: Canvas = ImageBuffer::from_pixel(200, 200, Rgba([128, 128, 128, 255]));

        // Difficulty four is a mean of three with a spread of thirty.
        add_grain(&mut canvas, 4, 7);

        let deltas: Vec<f64> = canvas
            .pixels()
            .flat_map(|pixel| pixel.0[..3].iter())
            .map(|channel| *channel as f64 - 128.0)
            .collect();
        let count = deltas.len() as f64;
        let mean = deltas.iter().sum::<f64>() / count;
        let deviation = (deltas.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / count).sqrt();

        assert!((mean - 3.0).abs() < 1.0, "mean was {mean}");
        assert!((deviation - 30.0).abs() < 2.0, "deviation was {deviation}");
    }

    #[test]
    fn the_lightest_difficulty_leaves_the_image_alone() {
        let mut canvas: Canvas = ImageBuffer::from_pixel(40, 40, Rgba([200, 100, 50, 255]));

        add_grain(&mut canvas, 1, 7);

        assert!(canvas.pixels().all(|pixel| pixel.0 == [200, 100, 50, 255]));
    }

    #[test]
    fn noise_repaints_the_background() {
        let clean = CaptchaBuilder::new().noise(false).render().1;
        let noisy = CaptchaBuilder::new().noise(true).difficulty(10).render().1;

        let clean_white = white_ratio(&clean);
        let noisy_white = white_ratio(&noisy);

        assert!(
            clean_white > 0.2,
            "clean render is already dark: {clean_white}"
        );
        assert!(
            noisy_white < clean_white * 0.5,
            "noise barely touched the image: {noisy_white} vs {clean_white}"
        );
    }

    #[test]
    fn noise_keeps_every_pixel_opaque() {
        let canvas = CaptchaBuilder::new().noise(true).difficulty(10).render().1;

        let translucent = canvas.pixels().filter(|p| p.0[3] != 255).count();

        assert_eq!(translucent, 0, "{translucent} pixels are not opaque");
    }

    #[test]
    fn survives_every_combination() {
        for length in 3..=7 {
            for difficulty in [1, 5, 10] {
                for line in [true, false] {
                    for noise in [true, false] {
                        for circle in [true, false] {
                            let captcha = CaptchaBuilder::new()
                                .length(length)
                                .difficulty(difficulty)
                                .line(line)
                                .noise(noise)
                                .circle(circle)
                                .build();

                            assert_eq!(captcha.text.len(), length);
                            assert!(captcha.image.starts_with(&[0x89, b'P', b'N', b'G']));
                        }
                    }
                }
            }
        }
    }

    fn mean_abs_error(
        canvas: &Canvas,
        decoded: &ImageBuffer<image::Rgb<u8>, Vec<u8>>,
        channel: usize,
    ) -> f64 {
        let total: f64 = canvas
            .pixels()
            .zip(decoded.pixels())
            .map(|(a, b)| (a.0[channel] as f64 - b.0[channel] as f64).abs())
            .sum();

        total / (canvas.width() * canvas.height()) as f64
    }

    fn white_ratio(canvas: &Canvas) -> f64 {
        let white = canvas
            .pixels()
            .filter(|p| p.0 == [255, 255, 255, 255])
            .count();
        white as f64 / (canvas.width() * canvas.height()) as f64
    }
}
