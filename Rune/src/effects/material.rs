use rune::{BackdropBlur, Color, ColorMatrix, El, Spring, el};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlurStyle {
    UltraThin,
    Thin,
    Regular,
    Thick,
    Chrome,
    ExtraLight,
    Light,
    Dark,
    ClassicRegular,
    Prominent,
}

impl BlurStyle {
    /// Material appearance is independent of the window, allowing pinned light and dark rows.
    pub fn view(self, width: f32, height: f32, radius: f32, dark: bool) -> El {
        self.surface(radius, dark).size(width, height)
    }

    pub fn surface(self, radius: f32, dark: bool) -> El {
        let (sigma, saturation, tint, alpha) = match (self, dark) {
            (Self::UltraThin, false) => (22.5, 1.1, 0xd6d6d6, 0.50),
            (Self::UltraThin, true) => (22.5, 1.1, 0x474747, 0.50),
            (Self::Thin, false) => (30., 1.35, 0xf7f7f7, 0.60),
            (Self::Thin, true) => (30., 1.35, 0x2a2a2a, 0.60),
            (Self::Regular, false) => (30., 1.5, 0xffffff, 0.75),
            (Self::Regular, true) => (30., 1.5, 0x272727, 0.75),
            (Self::Thick, false) => (45., 1.5, 0xffffff, 0.88),
            (Self::Thick, true) => (45., 1.5, 0x1b1b1b, 0.88),
            (Self::Chrome, false) => (22.5, 1.1, 0xffffff, 0.75),
            (Self::Chrome, true) => (22.5, 2., 0x2f2f2f, 0.75),
            (Self::ExtraLight, _) | (Self::Prominent, false) => (20., 1.8, 0xf7f7f7, 0.80),
            (Self::Light, _) | (Self::ClassicRegular, false) => (30., 1.8, 0xffffff, 0.30),
            (Self::Dark, _) | (Self::ClassicRegular | Self::Prominent, true) => {
                (20., 1.8, 0x1c1c1c, 0.73)
            }
        };
        el().radius(radius)
            .continuous_corners()
            .backdrop_blur(BackdropBlur::new(sigma).saturate(saturation))
            .fill(Color::srgb(tint).alpha(alpha))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vibrancy {
    Label,
    SecondaryLabel,
    TertiaryLabel,
    QuaternaryLabel,
    Separator,
    Fill,
    SecondaryFill,
    TertiaryFill,
}

impl Vibrancy {
    /// Rec. 709 luminance and chroma curves from UiUi's VibrancyEffect.
    pub fn matrix(self, material: BlurStyle, dark: bool) -> ColorMatrix {
        use BlurStyle::{Chrome, Thin, UltraThin};
        let (gain, chroma, bias) = match (self, material, dark) {
            (Self::Label, _, _) => return ColorMatrix::IDENTITY,
            (Self::SecondaryLabel, Thin | UltraThin, false) => (0.55, 1.1, 0.049),
            (Self::SecondaryLabel, Thin | UltraThin, true) => (0.425, 1., 0.538),
            (Self::SecondaryLabel, _, false) => (0.50, 2., 0.044),
            (Self::SecondaryLabel, _, true) => (0.41, 1.5, 0.556),
            (Self::TertiaryLabel, Thin | UltraThin, false) => (0.74, 1., 0.020),
            (Self::TertiaryLabel, Thin | UltraThin, true) => (0.665, 1.2, 318. / 1000.),
            (Self::TertiaryLabel | Self::Separator, _, false) => (0.72, 1.7, 0.019),
            (Self::TertiaryLabel | Self::Separator, _, true) => (0.684, 1.7, 0.298),
            (Self::QuaternaryLabel | Self::SecondaryFill, _, false) => (0.85, 1.4, 0.),
            (Self::QuaternaryLabel | Self::SecondaryFill, _, true) => (0.82, 1.4, 0.18),
            (Self::Fill, Chrome, false) => (0.50, 1.5, 0.10),
            (Self::Fill, Chrome, true) => (0.45, 0.75, 0.46),
            (Self::Fill, _, false) => (0.375, 2., 0.0625),
            (Self::Fill, _, true) => (0.50, 1.75, 0.50),
            (Self::TertiaryFill, _, false) => (1.01, 1.25, -0.084),
            (Self::TertiaryFill, _, true) => (0.97, 1.1, 0.12),
        };
        let [r, g, b] = [0.2126, 0.7152, 0.0722].map(|weight| weight * (gain - chroma));
        ColorMatrix::from_rows([
            [chroma + r, g, b, 0., bias],
            [r, chroma + g, b, 0., bias],
            [r, g, chroma + b, 0., bias],
            [0., 0., 0., 1., 0.],
        ])
    }

    pub fn swatch(self, material: BlurStyle, dark: bool) -> El {
        el().backdrop_blur(BackdropBlur::new(1.).color_matrix(self.matrix(material, dark)))
    }

    pub fn ink(self, dark: bool) -> Color {
        let ink = if dark { Color::WHITE } else { Color::BLACK };
        ink.alpha(match self {
            Self::Label => 0.96,
            Self::SecondaryLabel => {
                if dark {
                    0.6
                } else {
                    0.5
                }
            }
            Self::TertiaryLabel | Self::Separator => 0.3,
            Self::QuaternaryLabel | Self::SecondaryFill => 0.17,
            Self::Fill => 0.5,
            Self::TertiaryFill => 0.1,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassStyle {
    Regular,
    Clear,
}

impl GlassStyle {
    pub fn view(self, width: f32, height: f32, radius: f32, dark: bool) -> El {
        let (frost, veil) = match self {
            Self::Regular => (0.6, 0.4),
            Self::Clear => (0.04, 0.10),
        };
        crate::glass::lens(width, height, radius, dark, frost, veil)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiquidLens {
    Small,
    Large,
}

impl LiquidLens {
    pub fn view(self, resting_size: (f32, f32), lifted: bool, dark: bool) -> El {
        let (w, h) = resting_size;
        let (w, h, fill) = match (self, lifted) {
            (Self::Small, false) => (w, h, Color::WHITE),
            (Self::Large, false) => (w, h, Vibrancy::Label.ink(dark).alpha(0.10)),
            (Self::Small, true) => (w * 1.55, h * 1.55, Color::WHITE.alpha(0.)),
            (Self::Large, true) => (w + 16., h + 16., Color::WHITE.alpha(0.)),
        };
        let mut lens = el()
            .size(w, h)
            .radius(h * 0.5)
            .motion(Spring::new(0.3, 0.1))
            .fill(fill);
        if lifted {
            lens = lens.child(crate::glass::lens(w, h, h * 0.5, dark, 0., 0.025).absolute(0., 0.));
        } else if self == Self::Small {
            lens = lens.shadow(1., 5., Color::BLACK.alpha(0.18));
        }
        lens
    }
}
