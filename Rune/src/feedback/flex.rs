use super::State;
use rune::{Color, Cursor, Drag, El, Phase, Spring, el};

/// A contact-driven elastic transform for controls of different sizes.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlexInteraction {
    contact: Option<Contact>,
}

#[derive(Clone, Copy, Debug)]
struct Contact {
    origin: [f32; 2],
    translation: [f32; 2],
    dissipated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlexTarget {
    pub scale: [f32; 2],
    pub offset: [f32; 2],
}

impl FlexInteraction {
    pub fn active(&self) -> bool {
        self.contact.is_some()
    }

    pub fn track(&mut self, drag: &Drag) {
        match drag.phase {
            Phase::Down => {
                self.contact = Some(Contact {
                    origin: [drag.x, drag.y],
                    translation: [0.; 2],
                    dissipated: false,
                })
            }
            Phase::Move => {
                if let Some(contact) = &mut self.contact {
                    contact.translation = [drag.dx, drag.dy];
                    contact.dissipated |= drag.dx.hypot(drag.dy) > 50.;
                }
            }
            Phase::Up => self.contact = None,
        }
    }

    fn size_factor(w: f32, h: f32) -> f32 {
        if w.max(h) < 120. {
            0.
        } else {
            ((w.min(h) - 44.) / 116.).clamp(0., 1.)
        }
    }

    pub fn target(&self, width: f32, height: f32) -> FlexTarget {
        let rest = FlexTarget {
            scale: [1.; 2],
            offset: [0.; 2],
        };
        let Some(contact) = self.contact else {
            return rest;
        };
        if width <= 0. || height <= 0. || !width.is_finite() || !height.is_finite() {
            return rest;
        }
        let t = Self::size_factor(width, height);
        let side = width.max(height);
        let threshold = if side < 120. {
            2000.
        } else {
            6000. + 18000. * t
        };
        let lift = 1. + (16. - 12. * t) / side;
        let amount = |axis: usize, dimension: f32| {
            let origin = contact.origin[axis];
            let delta = contact.translation[axis];
            let inside = (origin + delta).clamp(0., dimension) - origin;
            (delta.abs() - 0.75 * inside.abs()) / threshold
        };
        let x = amount(0, width);
        let y = amount(1, height);
        let scale = [lift + x - y, lift + y - x];
        let [dx, dy] = contact.translation;
        FlexTarget {
            scale,
            offset: [
                width * x.copysign(dx) * scale[0],
                height * y.copysign(dy) * scale[1],
            ],
        }
    }

    /// The untransformed parent hosts the gesture, so scaling cannot feed back into its input.
    pub fn view<S: 'static>(
        &self,
        content: El,
        width: f32,
        height: f32,
        get: impl Fn(&mut S) -> &mut Self + 'static,
    ) -> El {
        let target = self.target(width, height);
        let spring_t = if width.max(height) < 120. {
            0.
        } else {
            ((width.max(height) - 44.) / 116.).clamp(0., 1.)
        };
        let spring = if self.active() {
            Spring::new(0.262 + spring_t * 0.052, 0.375)
        } else {
            Spring::new(0.4 - spring_t * 0.04, 0.625 - spring_t * 0.225)
        };
        let mut item = content
            .size(width, height)
            .scale_xy(target.scale[0], target.scale[1])
            .offset(target.offset[0], target.offset[1])
            .motion(spring);
        if let Some(contact) = self.contact {
            let [dx, dy] = contact.translation;
            let center = [
                ((contact.origin[0] + dx) / width.max(1.)).clamp(0., 1.),
                ((contact.origin[1] + dy) / height.max(1.)).clamp(0., 1.),
            ];
            let t = Self::size_factor(width, height);
            let intensity = if width.max(height) < 120. {
                1.
            } else {
                0.3 - 0.1 * t
            };
            let (radius, alpha) = if contact.dissipated {
                (100., 0.18)
            } else {
                (50., 0.36)
            };
            item = item.child(
                el().size(width, height)
                    .absolute(0., 0.)
                    .fill(Color::WHITE.alpha(0.05 * (1. - t)))
                    .radial_gradient(
                        center,
                        radius,
                        [
                            (0., Color::WHITE.alpha(intensity * alpha)),
                            (1., Color::WHITE.alpha(0.)),
                        ],
                    ),
            );
        }
        el().size(width, height)
            .cursor(if self.active() {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            })
            .on_drag(move |s: &mut S, drag, _| get(s).track(drag))
            .child(item)
    }
}

pub(super) fn demo<S: 'static>(
    state: &State,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let mut root = el().size(width, height).fill(Color::srgb(0x171c2b));
    for (i, (name, x, y, w, h, color)) in [
        ("small", 60., 80., 90., 70., 0x4d6bcc),
        ("wide", 210., 80., 180., 60., 0x3d9991),
        ("large", 60., 220., 330., 170., 0x8052ad),
    ]
    .into_iter()
    .enumerate()
    {
        let mark = el()
            .absolute(20., 20.)
            .size(28., 6.)
            .radius(3.)
            .fill(Color::WHITE.alpha(0.8));
        let content = el()
            .fill(Color::srgb(color))
            .radius(24.)
            .clip_rounded(24.)
            .child(mark);
        let control = state.flex[i]
            .view(content, w, h, move |s: &mut S| &mut get(s).flex[i])
            .key(format!("flex-{name}"))
            .absolute(x, y)
            .label(format!("Flex {name}"))
            .help("Press and drag to flex");
        root = root.child(control);
    }
    root
}
