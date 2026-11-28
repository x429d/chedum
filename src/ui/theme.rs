use std::sync::OnceLock;

use rune::tok::TextStyle;
use rune::Color;
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

use crate::domain::analysis::{MoveCategory, Phase};

/// Embedded JetBrains Mono Nerd Font faces (matching `src/styles/app.css`).
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMonoNerdFont-Medium.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMonoNerdFont-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMonoNerdFont-Bold.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMonoNerdFont-Italic.ttf"),
];

pub const FAMILIES: (&str, &str) = ("JetBrainsMono Nerd Font", "JetBrainsMono Nerd Font");

/// Exact sRGB u8 -> linear sRGB LUT (IEC 61966-2-1), usable in `const fn rgb`/`rgba`.
const fn build_srgb_lut() -> [f32; 256] {
    // Compile-time Chebyshev/piecewise approximation isn't needed with const loop + pow?
    // Actually const fn in Rust doesn't have f32::powf, so we use an exact 256-entry LUT generated below.
    SRGB_LUT
}

const SRGB_LUT: [f32; 256] = [
    0.0000000, 0.0003035, 0.0006071, 0.0009106, 0.0012141, 0.0015176, 0.0018212, 0.0021247,
    0.0024282, 0.0027318, 0.0030353, 0.0033465, 0.0036765, 0.0040247, 0.0043914, 0.0047769,
    0.0051815, 0.0056054, 0.0060488, 0.0065121, 0.0069954, 0.0074990, 0.0080232, 0.0085681,
    0.0091341, 0.0097212, 0.0103298, 0.0109601, 0.0116122, 0.0122865, 0.0129830, 0.0137021,
    0.0144438, 0.0152085, 0.0159963, 0.0168074, 0.0176420, 0.0185002, 0.0193824, 0.0202886,
    0.0212190, 0.0221739, 0.0231534, 0.0241576, 0.0251869, 0.0262412, 0.0273209, 0.0284260,
    0.0295568, 0.0307134, 0.0318960, 0.0331048, 0.0343398, 0.0356013, 0.0368894, 0.0382044,
    0.0395462, 0.0409152, 0.0423114, 0.0437350, 0.0451862, 0.0466651, 0.0481718, 0.0497066,
    0.0512695, 0.0528606, 0.0544803, 0.0561285, 0.0578054, 0.0595112, 0.0612461, 0.0630100,
    0.0648033, 0.0666259, 0.0684782, 0.0703601, 0.0722719, 0.0742136, 0.0761854, 0.0781874,
    0.0802198, 0.0822827, 0.0843762, 0.0865005, 0.0886556, 0.0908417, 0.0930590, 0.0953075,
    0.0975873, 0.0998987, 0.1022417, 0.1046165, 0.1070231, 0.1094617, 0.1119324, 0.1144354,
    0.1169707, 0.1195384, 0.1221388, 0.1247718, 0.1274377, 0.1301365, 0.1328683, 0.1356333,
    0.1384316, 0.1412633, 0.1441285, 0.1470273, 0.1499598, 0.1529261, 0.1559265, 0.1589608,
    0.1620294, 0.1651322, 0.1682694, 0.1714411, 0.1746474, 0.1778884, 0.1811642, 0.1844750,
    0.1878208, 0.1912017, 0.1946178, 0.1980693, 0.2015563, 0.2050787, 0.2086369, 0.2122308,
    0.2158605, 0.2195262, 0.2232280, 0.2269659, 0.2307401, 0.2345506, 0.2383976, 0.2422811,
    0.2462013, 0.2501583, 0.2541521, 0.2581829, 0.2622507, 0.2663556, 0.2704978, 0.2746773,
    0.2788943, 0.2831487, 0.2874408, 0.2917706, 0.2961383, 0.3005438, 0.3049873, 0.3094689,
    0.3139887, 0.3185468, 0.3231432, 0.3277781, 0.3324515, 0.3371636, 0.3419144, 0.3467041,
    0.3515326, 0.3564001, 0.3613068, 0.3662526, 0.3712377, 0.3762621, 0.3813260, 0.3864294,
    0.3915725, 0.3967552, 0.4019778, 0.4072402, 0.4125426, 0.4178851, 0.4232677, 0.4286905,
    0.4341536, 0.4396572, 0.4452012, 0.4507858, 0.4564110, 0.4620770, 0.4677838, 0.4735315,
    0.4793202, 0.4851499, 0.4910209, 0.4969330, 0.5028865, 0.5088813, 0.5149177, 0.5209956,
    0.5271151, 0.5332764, 0.5394795, 0.5457245, 0.5520114, 0.5583404, 0.5647115, 0.5711248,
    0.5775804, 0.5840784, 0.5906188, 0.5972018, 0.6038273, 0.6104956, 0.6172066, 0.6239604,
    0.6307571, 0.6375969, 0.6444797, 0.6514056, 0.6583748, 0.6653873, 0.6724432, 0.6795425,
    0.6866853, 0.6938718, 0.7011019, 0.7083758, 0.7156935, 0.7230551, 0.7304607, 0.7379104,
    0.7454042, 0.7529422, 0.7605245, 0.7681511, 0.7758222, 0.7835378, 0.7912979, 0.7991027,
    0.8069523, 0.8148466, 0.8227858, 0.8307699, 0.8387990, 0.8468732, 0.8549926, 0.8631572,
    0.8713671, 0.8796224, 0.8879231, 0.8962694, 0.9046612, 0.9130987, 0.9215819, 0.9301109,
    0.9386857, 0.9473065, 0.9559734, 0.9646862, 0.9734453, 0.9822506, 0.9911021, 1.0000000,
];

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    let lut = build_srgb_lut();
    Color {
        r: lut[r as usize],
        g: lut[g as usize],
        b: lut[b as usize],
        a: 1.0,
    }
}

#[inline]
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    let lut = build_srgb_lut();
    Color {
        r: lut[r as usize],
        g: lut[g as usize],
        b: lut[b as usize],
        a: a as f32 / 255.0,
    }
}

// ---------- Core Chedum Palette (olive-wood dark + warm brass accent) ----------

pub const BG: Color = rgb(0x0c, 0x11, 0x0b);
pub const BG_SOFT: Color = rgb(0x10, 0x15, 0x0e);
pub const CARD: Color = rgb(0x15, 0x1b, 0x13);
pub const CARD_RAISED: Color = rgb(0x1a, 0x21, 0x17);
pub const HOVER: Color = rgb(0x20, 0x28, 0x1b);
pub const INPUT_BG: Color = rgb(0x0d, 0x12, 0x0b);
pub const TRACK_BG: Color = rgb(0x0b, 0x10, 0x0a);
pub const BORDER: Color = rgb(0x29, 0x31, 0x23);
pub const BORDER_STRONG: Color = rgb(0x3a, 0x44, 0x32);
pub const TEXT: Color = rgb(0xee, 0xe7, 0xd7);
pub const MUTED: Color = rgb(0xa4, 0xa7, 0x94);
pub const DIM: Color = rgb(0x86, 0x8d, 0x78);
pub const ACCENT: Color = rgb(0xc6, 0xa1, 0x5b);
pub const ACCENT_BRIGHT: Color = rgb(0xe0, 0xbf, 0x7d);
pub const ACCENT_SOFT: Color = rgba(0xc6, 0xa1, 0x5b, 31);
pub const ACCENT_INK: Color = rgb(0x1a, 0x14, 0x08);
pub const BLUE: Color = rgb(0x7c, 0x9c, 0xc9);
pub const DANGER: Color = rgb(0xe0, 0x5c, 0x4f);
pub const DANGER_FG: Color = rgb(0xf0, 0xa2, 0x9a);
pub const WARNING: Color = rgb(0xe0, 0x8a, 0x3c);

pub const WIN_FG: Color = rgb(0x9c, 0xcf, 0x8f);
pub const WIN_BORDER: Color = rgba(0x9c, 0xcf, 0x8f, 56);
pub const WIN_BG: Color = rgba(0x78, 0xaa, 0x69, 26);

pub const LOSS_FG: Color = rgb(0xe7, 0x9a, 0x90);
pub const LOSS_BORDER: Color = rgba(0xe0, 0x5c, 0x4f, 56);
pub const LOSS_BG: Color = rgba(0xe0, 0x5c, 0x4f, 26);

pub const DRAW_FG: Color = rgb(0xd9, 0xc4, 0x7f);
pub const DRAW_BORDER: Color = rgba(0xd9, 0xc4, 0x7f, 56);
pub const DRAW_BG: Color = rgba(0xd9, 0xc4, 0x7f, 20);

pub const ENGINE_ONLINE: Color = rgb(0x8f, 0xb2, 0x7a);
pub const LICHESS_GREEN: Color = rgb(0xb9, 0xc9, 0xa4);
pub const LICHESS_BG: Color = rgb(0x1d, 0x24, 0x18);
pub const CHESSCOM_BG: Color = rgb(0x2b, 0x24, 0x17);
pub const BRAND_MARK_BG: Color = rgb(0x1b, 0x23, 0x16);

pub const FULLSCREEN_BACKDROP: Color = rgba(0x08, 0x0b, 0x07, 232);

// ---------- Typography ----------

pub fn ty_display(size: f32) -> TextStyle {
    TextStyle::new(size, 500.0).lh(size * 1.1)
}

pub fn ty_title() -> TextStyle {
    TextStyle::new(28.0, 500.0).lh(32.0)
}

pub fn ty_card_title() -> TextStyle {
    TextStyle::new(15.5, 600.0).lh(19.0)
}

pub fn ty_body() -> TextStyle {
    TextStyle::new(13.0, 400.0).lh(19.0)
}

pub fn ty_body_bold() -> TextStyle {
    TextStyle::new(12.5, 600.0).lh(17.0)
}

pub fn ty_label() -> TextStyle {
    TextStyle::new(11.5, 600.0).lh(16.0)
}

pub fn ty_caption() -> TextStyle {
    TextStyle::new(10.5, 500.0).lh(14.5)
}

pub fn ty_mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).mono().lh(size * 1.35)
}

// ---------- Board Themes ----------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardPalette {
    pub sq_light: Color,
    pub sq_dark: Color,
    pub frame: Color,
    pub border: Color,
    pub coord: Color,
}

pub fn board_palette(theme: &str) -> BoardPalette {
    match theme {
        "midnight" => BoardPalette {
            sq_light: rgb(0x3b, 0x43, 0x56),
            sq_dark: rgb(0x26, 0x2c, 0x3b),
            border: rgb(0x32, 0x3b, 0x50),
            frame: rgb(0x10, 0x14, 0x1d),
            coord: rgb(0xaa, 0xb3, 0xc5),
        },
        "slate" => BoardPalette {
            sq_light: rgb(0xc4, 0xcc, 0xd8),
            sq_dark: rgb(0x6b, 0x76, 0x88),
            border: rgb(0x4b, 0x55, 0x63),
            frame: rgb(0x37, 0x41, 0x51),
            coord: rgb(0xd7, 0xde, 0xe8),
        },
        _ => BoardPalette {
            // "walnut" (default)
            sq_light: rgb(0xe8, 0xd5, 0xb5),
            sq_dark: rgb(0xa9, 0x7b, 0x4f),
            border: rgb(0x7c, 0x5a, 0x3c),
            frame: rgb(0x4a, 0x34, 0x23),
            coord: rgb(0xf0, 0xdf, 0xc2),
        },
    }
}

pub fn category_color(cat: MoveCategory) -> Color {
    match cat {
        MoveCategory::Brilliant => rgb(0x14, 0xb8, 0xa6),
        MoveCategory::Great => rgb(0x3b, 0x82, 0xf6),
        MoveCategory::Best => rgb(0x22, 0xc5, 0x5e),
        MoveCategory::Excellent => rgb(0x4a, 0xde, 0x80),
        MoveCategory::Good => rgb(0x86, 0xef, 0xac),
        MoveCategory::Book => rgb(0xd9, 0x77, 0x06),
        MoveCategory::Inaccuracy => rgb(0xfa, 0xcc, 0x15),
        MoveCategory::Mistake => rgb(0xf9, 0x73, 0x16),
        MoveCategory::Miss => rgb(0xec, 0x48, 0x99),
        MoveCategory::Blunder => rgb(0xef, 0x44, 0x44),
        MoveCategory::Forced => rgb(0x6b, 0x72, 0x80),
    }
}

pub fn phase_color(phase: Phase) -> Color {
    match phase {
        Phase::Opening => rgb(0x2f, 0x9e, 0x8b),
        Phase::Middlegame => rgb(0xd9, 0xa4, 0x41),
        Phase::Endgame => rgb(0x6d, 0x8f, 0xe0),
    }
}

/// Accuracy color scale: 0% red -> 50% amber -> 100% green.
pub fn accuracy_color(value: f64) -> Color {
    let clamped = value.clamp(0.0, 100.0) as f32;
    let hue = if clamped <= 50.0 {
        (clamped / 50.0) * 42.0
    } else {
        42.0 + ((clamped - 50.0) / 50.0) * 68.0
    };
    // Approximate HSL(hue, 58%, 65%) in sRGB
    hsl_to_color(hue, 0.58, 0.65)
}

fn hsl_to_color(h_deg: f32, s: f32, l: f32) -> Color {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h = h_deg / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    Color {
        r: (r1 + m).clamp(0.0, 1.0),
        g: (g1 + m).clamp(0.0, 1.0),
        b: (b1 + m).clamp(0.0, 1.0),
        a: 1.0,
    }
}

pub fn kit() -> &'static Kit {
    static KIT: OnceLock<Kit> = OnceLock::new();
    KIT.get_or_init(|| {
        let mut k = Kit::from_palette_focus(
            PaletteSeed {
                bg: BG,
                fg: TEXT,
                accent: ACCENT,
            },
            PaletteFocus::Custom(ACCENT_BRIGHT),
        );
        k.c.page = BG;
        k.c.bg_base = INPUT_BG;
        k.c.bg_deep = BG_SOFT;
        k.c.layer_01 = CARD;
        k.c.layer_02 = CARD_RAISED;
        k.c.layer_03 = HOVER;
        k.c.border_muted = BORDER;
        k.c.border_base = BORDER;
        k.c.border_strong = BORDER_STRONG;
        k.c.border_focus = ACCENT_BRIGHT;
        k.c.text_base = TEXT;
        k.c.text_muted = MUTED;
        k.c.text_faint = DIM;
        k.c.text_accent = ACCENT_BRIGHT;
        k.c.icon_base = TEXT;
        k.c.icon_muted = MUTED;
        k.c.icon_faint = DIM;
        k.c.icon_accent = ACCENT_BRIGHT;
        k.c.bg_accent = ACCENT;
        k.c.bg_contrast = ACCENT;
        k.c.text_contrast = ACCENT_INK;
        k.c.icon_contrast = ACCENT_INK;
        k.c.bg_icon_button_contrast = ACCENT;
        k.c.submit_fg = ACCENT_INK;
        k.c.submit_icon = ACCENT_INK;
        k.c.hover = rgba(0xc6, 0xa1, 0x5b, 18);
        k.c.pressed = rgba(0xc6, 0xa1, 0x5b, 30);
        k.c.bg_button_neutral = CARD_RAISED;
        k.c.knob = rgb(0xcf, 0xc8, 0xb8);
        k.c.knob_on = ACCENT_INK;
        k.c.danger.fg = DANGER_FG;
        k.c.danger.icon = DANGER;
        k.c.danger.border = LOSS_BORDER;
        k.c.danger.bg = LOSS_BG;
        k.c.success.fg = WIN_FG;
        k.c.success.icon = WIN_FG;
        k.c.success.border = WIN_BORDER;
        k.c.success.bg = WIN_BG;
        k.c.warning.fg = DRAW_FG;
        k.c.warning.icon = WARNING;
        k.c.warning.border = DRAW_BORDER;
        k.c.warning.bg = DRAW_BG;
        k.radius.xs = 4.0;
        k.radius.sm = 7.0;
        k.radius.md = 9.0;
        k.radius.lg = 12.0;
        k.ty.ui = TextStyle::new(12.5, 500.0).lh(17.0);
        k.ty.ui_medium = TextStyle::new(12.5, 600.0).lh(17.0);
        k.ty.small = TextStyle::new(11.0, 500.0).lh(15.0);
        k.ty.mono = TextStyle::new(12.0, 500.0).mono().lh(16.0);
        k
    })
}
