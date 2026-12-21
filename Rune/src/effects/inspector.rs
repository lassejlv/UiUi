use super::*;
use rune::Key;

static SQUARES: Icon = Icon {
    name: "effects-squares",
    view: 24.,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.8"><rect x="2" y="8" width="14" height="14" rx="3"/><path d="M8 8V5q0-3 3-3h8q3 0 3 3v8q0 3-3 3h-3"/></g>"#,
};
static CIRCLE: Icon = Icon {
    name: "effects-circle",
    view: 24.,
    body: r#"<circle cx="12" cy="12" r="9" fill="currentColor"/>"#,
};
static SPLIT: Icon = Icon {
    name: "effects-split",
    view: 24.,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.7"><rect x="1" y="4" width="22" height="16" rx="3"/><path d="M8 4v16m8-16v16"/></g>"#,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Parameter {
    Radius,
    Spacing,
}

impl Parameter {
    fn value(self, s: &State) -> f32 {
        match self {
            Self::Radius => s.radius,
            Self::Spacing => s.spacing,
        }
    }

    fn set(self, s: &mut State, value: f32) {
        match self {
            Self::Radius => s.radius = value.clamp(0., 34.),
            Self::Spacing => s.spacing = value.clamp(0., 44.),
        }
    }

    fn slider<S: 'static>(self, s: &State, get: Get<S>, width: f32, dark: bool) -> El {
        let (title, key, max, left, right) = match self {
            Self::Radius => (
                "Block Corner Radius",
                "effect-radius",
                34.,
                &SQUARES,
                &CIRCLE,
            ),
            Self::Spacing => ("Glass Merge Spacing", "effect-spacing", 44., &SPLIT, &DROP),
        };
        let value = self.value(s);
        let start = 28. + 18.5;
        let travel = (width - start * 2.).max(1.);
        let center = move |v: f32| start + (v / max) * travel;
        let x = center(value);
        let lifted = s.slider == Some(self);
        let ink = Vibrancy::Label.ink(dark);
        let secondary = Vibrancy::SecondaryLabel.ink(dark);
        let readout = format!("{} pt", value.round());
        let track = el()
            .size(width, 32.)
            .key(key)
            .role("slider")
            .label(title)
            .range_value(value.into(), 0., max.into())
            .range_step(1.)
            .a11y_value(readout.clone())
            .focusable(true)
            .focus_ring(2., 2., accent(dark))
            .on_step(move |app: &mut S, steps, _| {
                let state = get(app);
                self.set(state, self.value(state) + steps as f32);
            })
            .on_set_value(move |app: &mut S, v, _| self.set(get(app), v as f32))
            .on_key(move |app: &mut S, event, _| {
                let state = get(app);
                let next = match event.key {
                    Key::Left | Key::Down => self.value(state) - 1.,
                    Key::Right | Key::Up => self.value(state) + 1.,
                    Key::Home => 0.,
                    Key::End => max,
                    _ => return false,
                };
                self.set(state, next);
                true
            })
            .on_drag(move |app: &mut S, drag, _| {
                let state = get(app);
                if drag.phase == Phase::Down {
                    drag.data = self.value(state);
                }
                state.slider = (drag.phase != Phase::Up).then_some(self);
                let delta = drag.start_x - center(drag.data);
                let anchor = if delta.abs() < 24. { delta } else { 0. };
                let next = if drag.cancelled() {
                    drag.data
                } else {
                    (drag.x - start - anchor) * max / travel
                };
                self.set(state, next);
            })
            .child(symbol(left, 18., secondary).absolute(0., 7.))
            .child(symbol(right, 18., secondary).absolute(width - 18., 7.))
            .child(
                el().absolute(28., 13.)
                    .size(width - 56., 6.)
                    .radius(3.)
                    .fill(ink.alpha(0.11)),
            )
            .child(
                el().absolute(28., 13.)
                    .size((x - 28.).max(0.), 6.)
                    .radius(3.)
                    .fill(accent(dark)),
            )
            .child(
                el().key("thumb")
                    .size(37., 24.)
                    .center()
                    .absolute(x - 18.5, 4.)
                    .child(LiquidLens::Small.view((37., 24.), lifted, dark)),
            );
        el().size(width, 54.)
            .child(label(title, 13., 600., ink).absolute(0., 1.))
            .child(
                label(&readout, 13., 600., secondary)
                    .absolute(width - 64., 1.)
                    .w(64.)
                    .align(Align::End),
            )
            .child(track.absolute(0., 22.))
    }
}

fn picker<S: 'static>(s: &State, get: Get<S>, w: f32, dark: bool) -> El {
    let ink = Vibrancy::Label.ink(dark);
    let step = (w - 4.) / 4.;
    let mut picker = el()
        .key("wallpaper-picker")
        .size(w, 32.)
        .radius(16.)
        .fill(ink.alpha(0.10))
        .role("radiogroup")
        .focus_group()
        .label("Backdrop wallpaper")
        .child(
            el().key("selected-wallpaper")
                .size(step, 28.)
                .radius(14.)
                .fill(if dark {
                    Color::srgb(0x636366)
                } else {
                    Color::WHITE
                })
                .shadow(1., 4., Color::BLACK.alpha(0.15))
                .absolute(2. + step * s.wallpaper as f32, 2.)
                .motion(Spring::new(0.28, 0.08)),
        );
    for (i, name) in WALLPAPERS.into_iter().enumerate() {
        let selected = s.wallpaper == i;
        picker = picker.child(
            el().key(format!("wallpaper-{name}"))
                .size(step, 28.)
                .radius(14.)
                .center()
                .absolute(2. + step * i as f32, 2.)
                .role("radio")
                .label(name)
                .checked(selected)
                .focusable(true)
                .focus_selected(selected)
                .focus_ring(2., 1., accent(dark))
                .on_press(move |app: &mut S| get(app).wallpaper = i)
                .child(label(name, 13., if selected { 600. } else { 500. }, ink)),
        );
    }
    picker
}

pub(super) fn view<S: 'static>(s: &State, get: Get<S>, w: f32, dark: bool) -> El {
    let inner = w - 36.;
    BlurStyle::Chrome
        .view(w, 214., 22., dark)
        .key("effects-inspector")
        .child(
            label(
                "BACKDROP WALLPAPER",
                11.,
                600.,
                Vibrancy::SecondaryLabel.ink(dark),
            )
            .absolute(18., 15.),
        )
        .child(picker(s, get, inner, dark).absolute(18., 34.))
        .child(
            Parameter::Radius
                .slider(s, get, inner, dark)
                .absolute(18., 80.),
        )
        .child(
            Parameter::Spacing
                .slider(s, get, inner, dark)
                .absolute(18., 144.),
        )
}
