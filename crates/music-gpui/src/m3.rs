//! The Material 3 style (Appearance → Theme → Style): the look of ArchiveTune
//! (Jetpack Compose Material 3 + MaterialKolor) on our views. The CrateTune
//! style stays the default and is untouched by anything here.
//!
//! * **Colour**: a full M3 colour scheme from one seed, through the Material
//!   Color Utilities' HCT colour space and dynamic schemes (the `material-colors`
//!   crate, a Rust port of MCU; ArchiveTune gets the same through MaterialKolor).
//!   The seed is the accent of Customize theme, or the artwork's main colour with
//!   the dynamic theme; without either, ArchiveTune's default `#ED5564`. The
//!   scheme variant follows ArchiveTune's `paletteStyleFor`: Monochrome below
//!   chroma 4, Neutral below 12, else Tonal Spot (spec 2021, as MaterialKolor's
//!   default). [`Roles`] are computed once per theme change (`theme::apply`) and
//!   kept in a global; views read them as a plain struct.
//! * **Shape**: ArchiveTune's expressive shape scale ([`shape`]): 8 / 12 / 16 /
//!   24 / 32 and full, with the M3 spec's 4 / 8 / 12 / 16 / 28 noted beside.
//! * **Type**: the M3 type scale ([`TypeRole`], sizes and weights of
//!   ArchiveTune's `Type.kt`, which are the M3 baseline) in the system font.
//! * **State layers**: hover 8 %, pressed 10 % ([`HOVER`], [`PRESSED`]) of the
//!   content colour over the container.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, FontWeight, Global, Hsla, Rgba, Styled, rems};
use material_colors::color::Rgb;
use material_colors::dynamic_color::{DynamicScheme, Variant};
use material_colors::hct::Hct;

/// ArchiveTune's `DefaultThemeColor` (`Theme.kt`), the seed without an accent.
pub const DEFAULT_SEED: u32 = 0xED5564;

/// State layer opacities (M3: hover 0.08, focus / pressed 0.10).
pub const HOVER: f32 = 0.08;
pub const PRESSED: f32 = 0.10;

/// ArchiveTune's `Dimensions.kt`: list item height and its leading thumbnail,
/// the thumbnail's corners (lists) and the grid artwork's.
pub const LIST_ITEM_HEIGHT: f32 = 72.;
pub const LIST_THUMBNAIL: f32 = 56.;
pub const THUMBNAIL_RADIUS: f32 = 10.;
/// Grid and larger artwork: ArchiveTune's grid uses 8 at 128 dp; our tiles are
/// 160 px and up, so the M3 small shape (12) keeps the same look at that size.
pub const GRID_ART_RADIUS: f32 = 12.;

/// The Material 3 style is on (set by `theme::apply`; for code without `cx`).
static ON: AtomicBool = AtomicBool::new(false);

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub(crate) fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// Every colour role of an M3 scheme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roles {
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub primary_container: Hsla,
    pub on_primary_container: Hsla,
    pub inverse_primary: Hsla,
    pub secondary: Hsla,
    pub on_secondary: Hsla,
    pub secondary_container: Hsla,
    pub on_secondary_container: Hsla,
    pub tertiary: Hsla,
    pub on_tertiary: Hsla,
    pub tertiary_container: Hsla,
    pub on_tertiary_container: Hsla,
    pub error: Hsla,
    pub on_error: Hsla,
    pub error_container: Hsla,
    pub on_error_container: Hsla,
    pub background: Hsla,
    pub on_background: Hsla,
    pub surface: Hsla,
    pub on_surface: Hsla,
    pub surface_variant: Hsla,
    pub on_surface_variant: Hsla,
    pub surface_dim: Hsla,
    pub surface_bright: Hsla,
    pub surface_container_lowest: Hsla,
    pub surface_container_low: Hsla,
    pub surface_container: Hsla,
    pub surface_container_high: Hsla,
    pub surface_container_highest: Hsla,
    pub surface_tint: Hsla,
    pub outline: Hsla,
    pub outline_variant: Hsla,
    pub inverse_surface: Hsla,
    pub inverse_on_surface: Hsla,
    pub scrim: Hsla,
    pub shadow: Hsla,
    /// The scheme is a dark one.
    pub dark: bool,
}

impl Global for Roles {}

fn hsla_of(c: Rgb) -> Hsla {
    Rgba {
        r: c.red as f32 / 255.,
        g: c.green as f32 / 255.,
        b: c.blue as f32 / 255.,
        a: 1.,
    }
    .into()
}

/// `c` as an MCU colour (alpha dropped).
pub fn rgb_of(c: Hsla) -> Rgb {
    let rgba = Rgba::from(c);
    let b = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    Rgb::new(b(rgba.r), b(rgba.g), b(rgba.b))
}

/// ArchiveTune's `paletteStyleFor`: the scheme variant a seed gets by its HCT chroma.
pub fn variant_for(seed: Rgb) -> Variant {
    let chroma = Hct::new(seed).get_chroma();
    if chroma < 4. {
        Variant::Monochrome
    } else if chroma < 12. {
        Variant::Neutral
    } else {
        Variant::TonalSpot
    }
}

impl Roles {
    /// The scheme of `seed` in `variant` (`None`: [`variant_for`]), dark or
    /// light, at an MCU contrast level (0 standard, 0.5 medium, 1 high).
    pub fn new(seed: Rgb, variant: Option<Variant>, dark: bool, contrast: f64) -> Roles {
        let variant = variant.unwrap_or_else(|| variant_for(seed));
        let s = DynamicScheme::by_variant(seed, &variant, dark, Some(contrast));
        let c = hsla_of;
        Roles {
            primary: c(s.primary()),
            on_primary: c(s.on_primary()),
            primary_container: c(s.primary_container()),
            on_primary_container: c(s.on_primary_container()),
            inverse_primary: c(s.inverse_primary()),
            secondary: c(s.secondary()),
            on_secondary: c(s.on_secondary()),
            secondary_container: c(s.secondary_container()),
            on_secondary_container: c(s.on_secondary_container()),
            tertiary: c(s.tertiary()),
            on_tertiary: c(s.on_tertiary()),
            tertiary_container: c(s.tertiary_container()),
            on_tertiary_container: c(s.on_tertiary_container()),
            error: c(s.error()),
            on_error: c(s.on_error()),
            error_container: c(s.error_container()),
            on_error_container: c(s.on_error_container()),
            background: c(s.background()),
            on_background: c(s.on_background()),
            surface: c(s.surface()),
            on_surface: c(s.on_surface()),
            surface_variant: c(s.surface_variant()),
            on_surface_variant: c(s.on_surface_variant()),
            surface_dim: c(s.surface_dim()),
            surface_bright: c(s.surface_bright()),
            surface_container_lowest: c(s.surface_container_lowest()),
            surface_container_low: c(s.surface_container_low()),
            surface_container: c(s.surface_container()),
            surface_container_high: c(s.surface_container_high()),
            surface_container_highest: c(s.surface_container_highest()),
            surface_tint: c(s.surface_tint()),
            outline: c(s.outline()),
            outline_variant: c(s.outline_variant()),
            inverse_surface: c(s.inverse_surface()),
            inverse_on_surface: c(s.inverse_on_surface()),
            scrim: c(s.scrim()),
            shadow: c(s.shadow()),
            dark,
        }
    }

    /// ArchiveTune's "pure black" (`ColorScheme.pureBlack`): background and
    /// surface black, the containers as they are. Dark schemes only.
    pub fn pure_black(mut self) -> Roles {
        if self.dark {
            let black = gpui::hsla(0., 0., 0., 1.);
            self.background = black;
            self.surface = black;
        }
        self
    }

    /// `content` as a state layer over `container` (`HOVER`, `PRESSED`).
    pub fn layer(container: Hsla, content: Hsla, opacity: f32) -> Hsla {
        crate::components::app_backdrop::over(container, content, opacity).opacity(container.a)
    }

    /// The roles when the Material 3 style is on.
    pub fn get(cx: &App) -> Option<&Roles> {
        if on() { cx.try_global::<Roles>() } else { None }
    }
}

// ---- shape --------------------------------------------------------------------------

/// The shape scale (all of it, though not every step is used yet). Values are
/// ArchiveTune's expressive `Shapes` (`Theme.kt`: 8 / 12 / 16 / 24 / 32); the M3
/// baseline is 4 / 8 / 12 / 16 / 28.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    None,
    ExtraSmall,
    Small,
    Medium,
    Large,
    ExtraLarge,
    Full,
}

/// The corner radius of a shape, px.
pub const fn shape(s: Shape) -> f32 {
    match s {
        Shape::None => 0.,
        Shape::ExtraSmall => 8.,
        Shape::Small => 12.,
        Shape::Medium => 16.,
        Shape::Large => 24.,
        Shape::ExtraLarge => 32.,
        Shape::Full => 9999.,
    }
}

/// The radius of `s` with the Material 3 style on, else `fallback` (the
/// CrateTune style's own, already scaled).
pub fn radius_or(s: Shape, fallback: gpui::Pixels) -> gpui::Pixels {
    if on() { gpui::px(shape(s)) } else { fallback }
}

// ---- type ---------------------------------------------------------------------------

/// The M3 type scale (all of it, though not every role is used yet).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeRole {
    DisplayLarge,
    DisplayMedium,
    DisplaySmall,
    HeadlineLarge,
    HeadlineMedium,
    HeadlineSmall,
    TitleLarge,
    TitleMedium,
    TitleSmall,
    BodyLarge,
    BodyMedium,
    BodySmall,
    LabelLarge,
    LabelMedium,
    LabelSmall,
}

/// Size and line height (px at 100 % text) and weight of a type role
/// (ArchiveTune's `Type.kt` = the M3 baseline type scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line: f32,
    pub weight: FontWeight,
}

pub const fn type_style(role: TypeRole) -> TypeStyle {
    use TypeRole::*;
    let (size, line, weight) = match role {
        DisplayLarge => (57., 64., FontWeight::NORMAL),
        DisplayMedium => (45., 52., FontWeight::NORMAL),
        DisplaySmall => (36., 44., FontWeight::NORMAL),
        HeadlineLarge => (32., 40., FontWeight::NORMAL),
        HeadlineMedium => (28., 36., FontWeight::NORMAL),
        HeadlineSmall => (24., 32., FontWeight::NORMAL),
        TitleLarge => (22., 28., FontWeight::NORMAL),
        TitleMedium => (16., 24., FontWeight::MEDIUM),
        TitleSmall => (14., 20., FontWeight::MEDIUM),
        BodyLarge => (16., 24., FontWeight::NORMAL),
        BodyMedium => (14., 20., FontWeight::NORMAL),
        BodySmall => (12., 16., FontWeight::NORMAL),
        LabelLarge => (14., 20., FontWeight::MEDIUM),
        LabelMedium => (12., 16., FontWeight::MEDIUM),
        LabelSmall => (11., 16., FontWeight::MEDIUM),
    };
    TypeStyle { size, line, weight }
}

/// Text in an M3 type role (in rems, so the text size setting scales it).
pub trait M3Text: Styled + Sized {
    fn m3_text(self, role: TypeRole) -> Self {
        let t = type_style(role);
        self.text_size(rems(t.size / 16.))
            .line_height(rems(t.line / 16.))
            .font_weight(t.weight)
    }

    /// The role with the Material 3 style on, else `fallback`.
    fn m3_text_or(self, role: TypeRole, fallback: impl FnOnce(Self) -> Self) -> Self {
        if on() {
            self.m3_text(role)
        } else {
            fallback(self)
        }
    }
}

impl<T: Styled + Sized> M3Text for T {}

// ---- font ---------------------------------------------------------------------------

/// The bundled Poppins (ArchiveTune's `res/font/poppins.ttf` is the Regular;
/// Medium, SemiBold and Bold are the same family's from Google Fonts, so the
/// type scale's weights don't fall back to Regular: GPUI doesn't synthesize
/// bold). SIL Open Font License 1.1, `fonts/OFL.txt`.
const POPPINS: [&[u8]; 4] = [
    include_bytes!("../fonts/Poppins-Regular.ttf"),
    include_bytes!("../fonts/Poppins-Medium.ttf"),
    include_bytes!("../fonts/Poppins-SemiBold.ttf"),
    include_bytes!("../fonts/Poppins-Bold.ttf"),
];

/// The Material font's family, registered with the text system on first use
/// (~630 KB, only once the Material 3 style with its font is on).
pub fn font_family(cx: &mut App) -> gpui::SharedString {
    static ADDED: AtomicBool = AtomicBool::new(false);
    if !ADDED.swap(true, Ordering::Relaxed) {
        let fonts = POPPINS
            .iter()
            .map(|b| std::borrow::Cow::Borrowed(*b))
            .collect();
        if let Err(e) = cx.text_system().add_fonts(fonts) {
            eprintln!("music-gpui: Material 3 font: {e}");
        }
    }
    "Poppins".into()
}

// ---- motion -------------------------------------------------------------------------

/// The M3 motion tokens (easing and duration), applied in the Material 3 style to
/// the sidebar slide, the rail's pill, page changes, the colour cross-fade, the
/// switch and Now Playing's container transform. Every spec goes through
/// [`spec`], so the motion level (`effects.rs`: Reduced caps it, Off makes it
/// instant) and `MUSIC_NO_TRANSITIONS` apply.
#[allow(dead_code)] // (the motion of step 3 uses the rest)
pub mod motion {
    use std::time::Duration;

    use crate::anim::Spec;

    /// A CSS `cubic-bezier(x1, y1, x2, y2)` at `t` (0..=1): Newton steps on
    /// x(s) = t, then bisection if they stall; returns y(s).
    pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
        if t <= 0. {
            return 0.;
        }
        if t >= 1. {
            return 1.;
        }
        // B(s) = 3(1-s)^2 s p1 + 3(1-s) s^2 p2 + s^3.
        let bez = |s: f32, p1: f32, p2: f32| {
            let u = 1. - s;
            3. * u * u * s * p1 + 3. * u * s * s * p2 + s * s * s
        };
        let slope = |s: f32, p1: f32, p2: f32| {
            let u = 1. - s;
            3. * u * u * p1 + 6. * u * s * (p2 - p1) + 3. * s * s * (1. - p2)
        };
        let mut s = t;
        for _ in 0..8 {
            let err = bez(s, x1, x2) - t;
            if err.abs() < 1e-5 {
                return bez(s, y1, y2);
            }
            let d = slope(s, x1, x2);
            if d.abs() < 1e-6 {
                break;
            }
            s = (s - err / d).clamp(0., 1.);
        }
        let (mut lo, mut hi) = (0f32, 1f32);
        s = t;
        for _ in 0..30 {
            let x = bez(s, x1, x2);
            if (x - t).abs() < 1e-5 {
                break;
            }
            if x < t {
                lo = s;
            } else {
                hi = s;
            }
            s = (lo + hi) / 2.;
        }
        bez(s, y1, y2)
    }

    /// M3 emphasized easing (the web token `cubic-bezier(0.2, 0, 0, 1)`; also
    /// M3's "standard"), for movement that starts and ends on screen.
    pub fn emphasized(t: f32) -> f32 {
        cubic_bezier(0.2, 0., 0., 1., t)
    }

    /// M3 emphasized decelerate `cubic-bezier(0.05, 0.7, 0.1, 1)`: entering.
    pub fn emphasized_decelerate(t: f32) -> f32 {
        cubic_bezier(0.05, 0.7, 0.1, 1., t)
    }

    /// M3 emphasized accelerate `cubic-bezier(0.3, 0, 0.8, 0.15)`: leaving.
    pub fn emphasized_accelerate(t: f32) -> f32 {
        cubic_bezier(0.3, 0., 0.8, 0.15, t)
    }

    /// M3 durations (ms): short 1–4, medium 1–4, long 1–4.
    pub const SHORT4: u64 = 200;
    pub const MEDIUM1: u64 = 250;
    pub const MEDIUM2: u64 = 300;
    pub const MEDIUM4: u64 = 400;
    pub const LONG1: u64 = 450;

    /// A fixed moment the waves' phases count from.
    pub fn epoch() -> std::time::Instant {
        static AT: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        *AT.get_or_init(std::time::Instant::now)
    }

    /// `MUSIC_NO_TRANSITIONS=1` (the smoke test, screenshots): no M3 motion.
    pub fn disabled() -> bool {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *OFF.get_or_init(|| std::env::var_os("MUSIC_NO_TRANSITIONS").is_some())
    }

    /// An M3 transition of `ms` with `easing` (instant with `MUSIC_NO_TRANSITIONS`;
    /// `Tween` applies the motion level).
    pub fn spec(ms: u64, easing: crate::anim::Easing) -> Spec {
        Spec::ms(if disabled() { 0 } else { ms }, easing)
    }

    /// Movement may play (full motion); with Reduced it becomes a fade, with Off
    /// a cut.
    pub fn moves() -> bool {
        !disabled() && crate::effects::ambient_motion()
    }

    /// `ms` as the motion level plays it (for code that times itself).
    pub fn duration(ms: u64) -> Duration {
        crate::effects::motion()
            .adjust(spec(ms, crate::anim::linear))
            .duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::contrast;

    fn hex(c: Hsla) -> u32 {
        let rgb = rgb_of(c);
        (rgb.red as u32) << 16 | (rgb.green as u32) << 8 | rgb.blue as u32
    }

    #[test]
    fn default_seed_matches_material_color_utilities() {
        // MCU's Tonal Spot of #ED5564 (spec 2021): primary is the seed's hue at
        // tone 40 (light) / 80 (dark), surfaces near-neutral.
        let light = Roles::new(Rgb::from_u32(DEFAULT_SEED), None, false, 0.);
        let dark = Roles::new(Rgb::from_u32(DEFAULT_SEED), None, true, 0.);
        assert_eq!(variant_for(Rgb::from_u32(DEFAULT_SEED)), Variant::TonalSpot);
        for (r, on_text) in [(light, 4.5), (dark, 4.5)] {
            assert!(contrast(r.on_primary, r.primary) >= on_text, "{r:?}");
            assert!(contrast(r.on_surface, r.surface) >= 7., "{r:?}");
            assert!(contrast(r.on_surface_variant, r.surface_container) >= 4.5);
            assert!(contrast(r.on_secondary_container, r.secondary_container) >= 4.5);
            // Surface containers step away from the surface.
            let tone = |c: Hsla| crate::palette::tone_of(c);
            let steps = [
                r.surface_container_lowest,
                r.surface_container_low,
                r.surface_container,
                r.surface_container_high,
                r.surface_container_highest,
            ];
            for w in steps.windows(2) {
                if r.dark {
                    assert!(tone(w[1]) > tone(w[0]));
                } else {
                    assert!(tone(w[1]) < tone(w[0]));
                }
            }
        }
        // Tone 40 / 80 of the primary palette.
        assert!((crate::palette::tone_of(light.primary) - 40.).abs() < 1.);
        assert!((crate::palette::tone_of(dark.primary) - 80.).abs() < 1.);
        assert!((crate::palette::tone_of(dark.surface) - 6.).abs() < 1.);
        assert!((crate::palette::tone_of(light.surface) - 98.).abs() < 1.);
        assert_ne!(hex(light.primary), hex(dark.primary));
    }

    #[test]
    fn variants_follow_the_seed_chroma_and_pure_black() {
        assert_eq!(variant_for(Rgb::new(128, 128, 128)), Variant::Monochrome);
        assert_eq!(variant_for(Rgb::new(120, 126, 132)), Variant::Neutral);
        assert_eq!(variant_for(Rgb::new(30, 90, 220)), Variant::TonalSpot);
        let r = Roles::new(Rgb::new(30, 90, 220), None, true, 0.).pure_black();
        assert_eq!(r.background, gpui::hsla(0., 0., 0., 1.));
        assert_eq!(r.surface, gpui::hsla(0., 0., 0., 1.));
        assert!(r.surface_container.l > 0.);
        // High contrast lifts text away from its container.
        let high = Roles::new(Rgb::new(30, 90, 220), None, true, 1.);
        let std = Roles::new(Rgb::new(30, 90, 220), None, true, 0.);
        assert!(
            contrast(high.on_surface_variant, high.surface)
                > contrast(std.on_surface_variant, std.surface)
        );
    }

    #[test]
    fn m3_easings() {
        use super::motion::*;
        for f in [emphasized, emphasized_decelerate, emphasized_accelerate] {
            assert_eq!(f(0.), 0.);
            assert_eq!(f(1.), 1.);
            let mut last = 0.;
            for i in 0..=50 {
                let v = f(i as f32 / 50.);
                assert!(v >= last - 1e-4, "monotonic");
                last = v;
            }
        }
        // cubic-bezier(0.2, 0, 0, 1) at x = 0.5: s ≈ 0.782, y = 3(1 - s)s² + s³ ≈ 0.878.
        assert!(
            (emphasized(0.5) - 0.878).abs() < 0.005,
            "{}",
            emphasized(0.5)
        );
        // Decelerate is ahead of accelerate everywhere inside.
        assert!(emphasized_decelerate(0.3) > emphasized_accelerate(0.3));
        // The linear curve.
        assert!((cubic_bezier(0.25, 0.25, 0.75, 0.75, 0.37) - 0.37).abs() < 1e-3);
    }

    #[test]
    fn scales() {
        assert_eq!(shape(Shape::Medium), 16.);
        assert_eq!(type_style(TypeRole::TitleMedium).weight, FontWeight::MEDIUM);
        assert_eq!(type_style(TypeRole::HeadlineMedium).size, 28.);
    }
}
