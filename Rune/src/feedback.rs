//! Progress, activity, flex and pointer interactions for the UiUi gallery.

use crate::{controls::Switch, effects::wallpaper};
use rune::{BackdropBlur, Color, Cursor, Curve, Cx, Cycle, El, LoopSpec, TextStyle, el, text};
use std::f32::consts::{FRAC_PI_4, PI};

mod flex;
mod pointer;
pub use flex::{FlexInteraction, FlexTarget};
pub use pointer::{PointerEffect, PointerTransform};

pub struct State {
    transfer: ProgressView,
    playback: Switch,
    flex: [FlexInteraction; 3],
    pointer: pointer::Demo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            transfer: ProgressView::new(0.65),
            playback: Switch::new(true),
            flex: [FlexInteraction::default(); 3],
            pointer: pointer::Demo::default(),
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
}

impl Palette {
    fn color(self, light: u32, dark: u32) -> Color {
        Color::srgb(if self.dark { dark } else { light })
    }
    fn label(self) -> Color {
        self.color(0, 0xffffff)
    }
    fn secondary(self) -> Color {
        self.color(0x3c3c43, 0xebebf5).alpha(0.6)
    }
    fn blue(self) -> Color {
        self.color(0x0088ff, 0x0091ff)
    }
    fn green(self) -> Color {
        self.color(0x34c759, 0x30d158)
    }
    fn orange(self) -> Color {
        self.color(0xff8d28, 0xff9230)
    }
    fn system_fill(self) -> Color {
        Color::srgb(0x787880).alpha(if self.dark { 0.36 } else { 0.2 })
    }
}

fn caption(title: impl Into<String>, size: f32, weight: f32, color: Color) -> El {
    text(title.into())
        .font(TextStyle::new(size, weight))
        .color(color)
}

fn platter(size: [f32; 2], area: [f32; 2], radius: f32, p: Palette) -> El {
    let [w, h] = size;
    el().size(w, h)
        .absolute(((area[0] - w) * 0.5).round(), ((area[1] - h) * 0.5).round())
        .radius(radius)
        .backdrop_blur(BackdropBlur::new(20.).saturate(1.8))
        .fill(
            p.color(0xffffff, 0x1c1c1e)
                .alpha(if p.dark { 0.58 } else { 0.62 }),
        )
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ProgressViewStyle {
    #[default]
    Default,
    Bar,
}

/// A determinate indicator. The default style is a capsule; the bar has a clear track.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProgressView {
    pub style: ProgressViewStyle,
    pub progress_tint: Option<Color>,
    pub track_tint: Option<Color>,
    progress: f32,
    duration: f32,
}

impl ProgressView {
    pub fn new(progress: f32) -> Self {
        Self {
            progress: Self::clamped(progress),
            ..Self::default()
        }
    }

    fn clamped(value: f32) -> f32 {
        if value.is_nan() {
            0.
        } else {
            value.clamp(0., 1.)
        }
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn set_progress(&mut self, value: f32) {
        self.progress = Self::clamped(value);
        self.duration = 0.;
    }

    pub fn set_progress_animated(&mut self, value: f32) {
        let value = Self::clamped(value);
        if self.progress != value {
            let floor = if self.progress == 0. || value == 0. {
                0.2
            } else {
                0.
            };
            self.duration = (value - self.progress).abs().max(floor);
            self.progress = value;
        }
    }

    fn fill_width(&self, width: f32, height: f32) -> f32 {
        (width * self.progress).round().max(2. * height)
    }

    pub fn view<S>(&self, key: &str, width: f32, cx: &Cx<S>) -> El {
        let p = Palette {
            dark: cx.system_dark(),
        };
        let scale = cx.env().scale;
        let (height, radius, track) = match self.style {
            ProgressViewStyle::Default => (4., 2., p.system_fill()),
            ProgressViewStyle::Bar => ((2.5 * scale).ceil() / scale, 0., Color::BLACK.alpha(0.)),
        };
        let fill = el()
            .key(format!("{key}-fill"))
            .size(self.fill_width(width, height), height)
            .absolute(0., 0.)
            .radius(radius)
            .opacity(if self.progress == 0. { 0. } else { 1. })
            .frame_motion(Curve::linear(self.duration))
            .opacity_motion(Curve::linear(self.duration))
            .fill(self.progress_tint.unwrap_or_else(|| p.blue()));
        el().key(key.to_owned())
            .size(width, height)
            .radius(radius)
            .role("progressbar")
            .range_value(f64::from(self.progress) * 100., 0., 100.)
            .a11y_value(format!("{:.0}%", self.progress * 100.))
            .fill(self.track_tint.unwrap_or(track))
            .child(fill)
    }
}

fn progress_demo<S: 'static>(
    state: &State,
    cx: &Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let p = Palette {
        dark: cx.system_dark(),
    };
    let card_width = (width - 48.).clamp(160., 400.);
    let inner = card_width - 40.;
    let bar = ProgressView {
        style: ProgressViewStyle::Bar,
        ..ProgressView::new(0.45)
    };
    let tinted = ProgressView {
        progress_tint: Some(p.green()),
        track_tint: Some(p.green().alpha(0.2)),
        ..ProgressView::new(0.8)
    };
    let button = el()
        .key("progress-advance")
        .size(inner, 42.)
        .absolute(20., 126.)
        .radius(10.)
        .fill(p.blue().alpha(if p.dark { 0.25 } else { 0.18 }))
        .center()
        .role("button")
        .label("Advance (+25%)")
        .focusable(true)
        .focus_ring(2., 2., p.blue())
        .cursor(Cursor::Pointer)
        .hover(p.label().alpha(0.04))
        .press_scale(0.98)
        .child(caption("Advance (+25%)", 17., 400., p.blue()))
        .on_press(move |s: &mut S| {
            let transfer = &mut get(s).transfer;
            transfer.set_progress_animated(if transfer.progress() >= 1. {
                0.25
            } else {
                transfer.progress() + 0.25
            });
        });
    let card = platter([card_width, 188.], [width, height], 22., p)
        .child(
            el().absolute(20., 18.)
                .size(inner, 22.)
                .center_y()
                .child(caption(
                    format!(
                        "Transferring Assets · {:.0}%",
                        state.transfer.progress() * 100.
                    ),
                    14.,
                    700.,
                    p.label(),
                )),
        )
        .child(
            state
                .transfer
                .view("progress-primary", inner, cx)
                .label("Transferring Assets")
                .absolute(20., 54.),
        )
        .child(
            bar.view("progress-bar", inner, cx)
                .label("Bar")
                .absolute(20., 76.),
        )
        .child(
            tinted
                .view("progress-tinted", inner, cx)
                .label("Tinted")
                .absolute(20., 98.),
        )
        .child(button);
    el().size(width, height)
        .child(wallpaper("CirclesPink", width, height, p.dark))
        .child(card)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ActivityIndicatorStyle {
    #[default]
    Medium,
    Large,
}

/// Eight rounded spokes sampled at 20 Hz. The loop belongs to Rune, not the app's poll hook.
#[derive(Debug, Clone, Copy)]
pub struct ActivityIndicator {
    pub style: ActivityIndicatorStyle,
    pub color: Option<Color>,
    pub animating: bool,
    pub hides_when_stopped: bool,
}

impl Default for ActivityIndicator {
    fn default() -> Self {
        Self {
            style: ActivityIndicatorStyle::Medium,
            color: None,
            animating: false,
            hides_when_stopped: true,
        }
    }
}

impl ActivityIndicator {
    fn cycle(spoke: usize) -> Cycle {
        Cycle {
            period: 0.8,
            phase: spoke as f32 / 8. - 1. / 16.,
            stops: &[(0., 1.), (0.5, 0.32), (1., 0.32)],
            still: 0.66,
            fps: 20.,
        }
    }

    pub fn view<S>(&self, key: &str, cx: &Cx<S>) -> El {
        let (side, outer, length, thickness) = match self.style {
            ActivityIndicatorStyle::Large => (37., 17.5, 12., 5.),
            ActivityIndicatorStyle::Medium => {
                let scale = cx.env().scale;
                (20., 10., (6.5 * scale).round() / scale, 2.5)
            }
        };
        let mut gear = el().key(key.to_owned()).size(side, side);
        if !self.animating && self.hides_when_stopped {
            return gear.a11y_hidden();
        }
        gear = gear.role("progressbar").label("Activity");
        let color = self.color.unwrap_or_else(|| {
            Palette {
                dark: cx.system_dark(),
            }
            .secondary()
        });
        let radius = outer - length * 0.5;
        for i in 0..8 {
            let a = PI + FRAC_PI_4 * i as f32;
            let spoke = el()
                .key(format!("{key}-spoke-{i}"))
                .size(length, thickness)
                .absolute(
                    outer + radius * a.cos() - length * 0.5,
                    outer + radius * a.sin() - thickness * 0.5,
                )
                .rotate(a)
                .radius(thickness * 0.5)
                .fill(color.alpha(color.a * 0.85));
            gear = gear.child(if self.animating {
                spoke.looping(LoopSpec::cycle(Self::cycle(i)))
            } else {
                spoke.opacity(Self::cycle(i).sample(0.))
            });
        }
        gear
    }
}

fn activity_demo<S: 'static>(
    state: &State,
    cx: &Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let p = Palette {
        dark: cx.system_dark(),
    };
    let indicator = ActivityIndicator {
        animating: state.playback.on,
        ..ActivityIndicator::default()
    };
    let large = ActivityIndicator {
        style: ActivityIndicatorStyle::Large,
        ..indicator
    };
    let blue = ActivityIndicator {
        color: Some(p.blue()),
        ..indicator
    };
    let orange = ActivityIndicator {
        color: Some(p.orange()),
        ..indicator
    };
    let card = platter([240., 168.], [width, height], 24., p)
        .child(large.view("spinner-large", cx).absolute(101.5, 24.))
        .child(blue.view("spinner-blue", cx).absolute(78., 78.))
        .child(orange.view("spinner-orange", cx).absolute(142., 78.))
        .child(
            state
                .playback
                .view("spinner-switch", "Animate", p.dark, move |s: &mut S| {
                    &mut get(s).playback
                })
                .absolute(88.5, 118.),
        );
    el().size(width, height)
        .child(wallpaper("CirclesBlue", width, height, p.dark))
        .child(card)
}

/// Renders one of the feedback pages inside the gallery's clipped preview area.
pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    match page {
        "Progress View" => progress_demo(state, cx, get, width, height),
        "Activity Indicator" => activity_demo(state, cx, get, width, height),
        "Control & Flex" => flex::demo(state, get, width, height),
        "Pointer" => pointer::demo(&state.pointer, cx, get, width, height),
        _ => el(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime(page: &'static str) -> Runtime<(&'static str, State)> {
        let mut rt = Runtime::new(
            (page, State::default()),
            |(page, state), cx| preview(page, state, cx, |s| &mut s.1, 880.0, 636.0),
            (880.0, 636.0),
            Env::new(false, 2.0),
        );
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<(&'static str, State)>, key: &str) {
        let (x, y) = rt.find(key).expect("control is mounted");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn transfer_advances_caps_and_wraps() {
        let mut rt = runtime("Progress View");
        assert_eq!(rt.state.1.transfer.progress(), 0.65);
        for expected in [0.9, 1., 0.25, 0.5, 0.75, 1., 0.25] {
            click(&mut rt, "progress-advance");
            assert_eq!(rt.state.1.transfer.progress(), expected);
        }
    }

    #[test]
    fn progress_clamps_special_values_and_keeps_a_visible_minimum() {
        for (value, expected) in [
            (f32::NAN, 0.),
            (f32::NEG_INFINITY, 0.),
            (-1., 0.),
            (f32::INFINITY, 1.),
            (1.1, 1.),
        ] {
            assert_eq!(ProgressView::new(value).progress(), expected);
        }
        assert_eq!(ProgressView::new(0.01).fill_width(160., 4.), 8.);
        assert_eq!(ProgressView::new(0.65).fill_width(360., 4.), 234.);
    }

    #[test]
    fn playback_switch_toggles_all_three_indicators() {
        let mut rt = runtime("Activity Indicator");
        assert!(rt.state.1.playback.on);
        let spokes = [
            "spinner-large-spoke-0",
            "spinner-blue-spoke-0",
            "spinner-orange-spoke-0",
        ];
        let initial = spokes.map(|key| rt.presented(key).unwrap().1);
        for _ in 0..12 {
            rt.frame(1. / 60.);
        }
        for (key, start) in spokes.into_iter().zip(initial) {
            assert!(rt.presented(key).unwrap().1 < start);
        }
        click(&mut rt, "spinner-switch");
        assert!(!rt.state.1.playback.on);
        for _ in 0..60 {
            rt.frame(1. / 60.);
        }
        for key in spokes {
            assert!(rt.find(key).is_none());
        }
        click(&mut rt, "spinner-switch");
        assert!(rt.state.1.playback.on);
        for key in spokes {
            assert!(rt.find(key).is_some());
        }
    }

    #[test]
    fn progress_moves_linearly_then_rests() {
        let mut rt = runtime("Progress View");
        let fill_width = |rt: &Runtime<(&'static str, State)>| {
            rt.presented("progress-primary-fill").unwrap().0[2]
        };
        assert_eq!(fill_width(&rt), 234.);
        click(&mut rt, "progress-advance");
        for _ in 0..6 {
            rt.frame(1. / 60.);
        }
        assert!((265.0..285.0).contains(&fill_width(&rt)));
        for _ in 0..20 {
            rt.frame(1. / 60.);
        }
        assert_eq!(fill_width(&rt), 324.);
    }

    #[test]
    fn flex_tracks_contact_and_releases_outside() {
        let mut rt = runtime("Control & Flex");
        rt.pointer_down(96., 118.);
        rt.frame(0.016);
        assert!(rt.state.1.flex[0].active());
        rt.pointer_move(195., 118.);
        rt.frame(0.016);
        let target = rt.state.1.flex[0].target(90., 70.);
        assert!(target.scale[0] > 106. / 90. && target.offset[0] > 0.);
        rt.pointer_up(195., 118.);
        rt.frame(0.016);
        assert!(!rt.state.1.flex[0].active());
    }
}
