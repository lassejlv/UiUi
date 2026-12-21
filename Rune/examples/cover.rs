use rune::{App, AppSpec, Color, Cx, El, Icon, el, icon};
use uiui_rune::controls::{MAIN_TABS, PageControl, Slider, Stepper, Switch, TabBar, blue, ink};
use uiui_rune::glass::{GlassCompositor, lens};
use uiui_rune::symbols::*;

struct Cover {
    tabs: TabBar,
    pages: PageControl,
    switch: Switch,
    slider: Slider,
    stepper: Stepper,
    active: Vec<&'static str>,
}

impl Default for Cover {
    fn default() -> Self {
        let mut tabs = TabBar::new(&MAIN_TABS);
        tabs.selected = 1;
        tabs.lifted = true;
        let mut slider = Slider::new(0.71);
        slider.icons = Some((&DIM, &BRIGHT));
        slider.lifted = true;
        let mut switch = Switch::new(true);
        switch.lifted = true;
        Self {
            tabs,
            slider,
            switch,
            pages: PageControl::new(6, 2),
            stepper: Stepper::new(0.0, 10.0, 3.0),
            active: Vec::new(),
        }
    }
}

fn tray(state: &Cover, dark: bool, buttons: &[(&'static str, &'static Icon, f32)]) -> El {
    let w = if buttons.len() == 1 { 42.0 } else { 92.0 };
    let mut tray = el()
        .size(w, 42.0)
        .child(lens(w, 42.0, 21.0, dark, 0.52, 0.28).absolute(0.0, 0.0));
    for (i, &(key, symbol, size)) in buttons.iter().enumerate() {
        let on = state.active.contains(&key);
        tray = tray.child(
            el().key(key)
                .role("button")
                .label(key)
                .checked(on)
                .absolute(i as f32 * 50.0, 0.0)
                .size(42.0, 42.0)
                .center()
                .radius(21.0)
                .focusable(true)
                .focus_ring(2.0, 2.0, blue(dark))
                .press_scale(0.9)
                .child(icon(symbol, size).color(if on { blue(dark) } else { ink(dark) }))
                .on_press(move |s: &mut Cover| {
                    if on {
                        s.active.retain(|name| *name != key)
                    } else {
                        s.active.push(key)
                    }
                }),
        );
    }
    tray
}

fn view(s: &Cover, cx: &mut Cx<Cover>) -> El {
    let dark = cx.system_dark();
    let (w, h) = cx.window_size();
    let scale = (w / 554.0).min(h / 254.0);
    let gradient = if dark {
        [0x393f48, 0x1c252e, 0x0e161e]
    } else {
        [0xf6f8f9, 0xd7e1e7, 0xa8b8c2]
    };
    let mut board = el()
        .size(760.0, 500.0)
        .absolute((w - 760.0) / 2.0 + 1.6 * scale, (h - 500.0) / 2.0)
        .scale(scale)
        .rotate(-10.0_f32.to_radians())
        .radial_gradient(
            [0.29, 0.61],
            [520.0, 330.0],
            [
                (0.0, Color::srgb(gradient[0])),
                (0.65, Color::srgb(gradient[1])),
                (1.0, Color::srgb(gradient[2])),
            ],
        );
    if !dark {
        board = board.child(el().absolute(0.0, 0.0).size(760.0, 500.0).radial_gradient(
            [0.56, 0.36],
            205.0,
            [
                (0.0, Color::srgb(0xaad9f0).alpha(0.48)),
                (1.0, Color::TRANSPARENT),
            ],
        ));
    }
    let grid = ink(dark).alpha(0.055);
    for i in -5..=5 {
        board = board.child(
            el().absolute(361.0 + i as f32 * 72.0, 0.0)
                .size(0.65, 500.0)
                .fill(grid),
        );
    }
    for i in -3..=3 {
        board = board.child(
            el().absolute(0.0, 226.0 + i as f32 * 72.0)
                .size(760.0, 0.65)
                .fill(grid),
        );
    }
    let board = board
        .child(tray(s, dark, &[("Sparkles", &STAR, 25.0)]).absolute(178.0, 157.0))
        .child(
            tray(s, dark, &[("Photos", &PHOTO, 24.0), ("Audio", &WAVE, 23.0)])
                .absolute(241.0, 157.0),
        )
        .child(
            s.pages
                .view("pages", dark, |s: &mut Cover| &mut s.pages)
                .absolute(354.0, 166.0),
        )
        .child(
            s.switch
                .view("switch", "Switch", dark, |s: &mut Cover| &mut s.switch)
                .absolute(491.5, 164.0),
        )
        .child(
            tray(s, dark, &[("Share", &SHARE, 23.0), ("Add", &PLUS, 20.0)]).absolute(130.0, 229.0),
        )
        .child(
            s.tabs
                .view("tabs", dark, |s: &mut Cover| &mut s.tabs)
                .absolute(243.0, 219.0),
        )
        .child(
            tray(
                s,
                dark,
                &[("Favorite", &HEART, 23.0), ("More", &MORE, 21.0)],
            )
            .absolute(533.0, 229.0),
        )
        .child(
            s.stepper
                .view("stepper", "Quantity", dark, |s: &mut Cover| &mut s.stepper)
                .absolute(186.0, 306.0),
        )
        .child(
            s.slider
                .view("slider", "Brightness", 195.0, dark, |s: &mut Cover| {
                    &mut s.slider
                })
                .absolute(309.0, 305.0),
        )
        .child(tray(s, dark, &[("Bookmark", &BOOKMARK, 23.0)]).absolute(529.0, 301.0));
    el().size(w, h).fill(ink(!dark)).center().child(board)
}

fn main() {
    App::new(AppSpec {
        scenes: &[("rest", |s: &mut Cover| {
            s.slider.lifted = false;
            s.tabs.lifted = false;
            s.switch.lifted = false;
        })],
        poll: Some(|s, clock, tx| s.stepper.poll(clock, tx)),
        ..AppSpec::new("UiUi", (864.0, 396.0), Cover::default, view)
    })
    .compositor(GlassCompositor::default())
    .run();
}
