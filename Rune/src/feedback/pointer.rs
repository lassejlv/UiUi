use super::{Palette, State, Switch, caption};
use rune::{Color, Cursor, CursorImage, Cx, El, Icon, ScrollSpec, Shadow, col, el, icon, row};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerTransform {
    pub scale: f32,
    pub rotation: f32,
}

impl Default for PointerTransform {
    fn default() -> Self {
        Self {
            scale: 1.,
            rotation: 0.,
        }
    }
}

impl PointerTransform {
    pub fn magnify(&mut self, delta: f32) {
        self.scale = (self.scale * (1. + delta)).clamp(0.4, 3.);
    }
    pub fn rotate(&mut self, degrees: f32) {
        self.rotation -= degrees.to_radians();
    }
    pub fn apply(&self, target: El) -> El {
        target.scale(self.scale).rotate(self.rotation)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEffect {
    Automatic,
    Highlight,
    Lift,
    HoverOverlay,
    HoverShadow,
    HoverUnderlay,
    RoundedRectShape,
    Hidden,
}

impl PointerEffect {
    const TILES: [Self; 8] = [
        Self::Automatic,
        Self::Highlight,
        Self::Lift,
        Self::HoverOverlay,
        Self::HoverShadow,
        Self::HoverUnderlay,
        Self::RoundedRectShape,
        Self::Hidden,
    ];

    fn tile(self, p: Palette) -> (&'static str, Color) {
        match self {
            Self::Automatic => ("Automatic", p.blue()),
            Self::Highlight => ("Highlight", p.color(0x00c3d0, 0x00d2e0)),
            Self::Lift => ("Lift", p.orange()),
            Self::HoverOverlay => ("Hover", p.color(0xcb30e0, 0xdb34f2)),
            Self::HoverShadow => ("Hover + Shadow", p.color(0xff2d55, 0xff375f)),
            Self::HoverUnderlay => ("Hover Underlay", p.color(0x6155f5, 0x6d7cff)),
            Self::RoundedRectShape => ("Shape", p.green()),
            Self::Hidden => ("Hidden", p.color(0xffcc00, 0xffd600)),
        }
    }

    /// Attach an effect sized to a control's longest side and corner radius.
    pub fn apply(self, view: El, side: f32, radius: f32, custom: bool) -> El {
        let cursor = match self {
            Self::RoundedRectShape => shape_cursor(),
            Self::Hidden => Cursor::Hidden,
            Self::Automatic | Self::Lift | Self::Highlight if custom => Cursor::Hidden,
            _ if custom => circle_cursor(),
            _ => Cursor::Pointer,
        };
        let mut view = view.hit().cursor(cursor).press_scale(0.97);
        let shadow = match self {
            Self::Lift | Self::Automatic | Self::HoverShadow => Some(Shadow {
                y: 5.,
                blur: 18.,
                color: Color::BLACK.alpha(0.28),
                ..Shadow::default()
            }),
            Self::HoverUnderlay => Some(Shadow {
                spread: 5.,
                color: Color::srgb(0x787880).alpha(0.24),
                ..Shadow::default()
            }),
            _ => None,
        };
        if let Some(shadow) = shadow {
            view = view.hover_group_pointer().child(
                el().absolute(0., 0.)
                    .w_full()
                    .h_full()
                    .radius(radius)
                    .box_shadow(shadow)
                    .shadow_outside()
                    .group_opacity(0., 1.),
            );
        }
        let lifted = 1. + 4. / side.max(1.);
        match self {
            Self::Automatic | Self::Lift => view.hover_scale(lifted),
            Self::Highlight => view
                .hover_scale(lifted)
                .hover(Color::srgb(0x787880).alpha(0.22)),
            Self::HoverOverlay | Self::HoverShadow => {
                view.hover_scale(lifted).hover(Color::WHITE.alpha(0.12))
            }
            Self::HoverUnderlay | Self::RoundedRectShape | Self::Hidden => view,
        }
    }
}

fn cursor_image(size: [u32; 2], radius: f32, gray: u8, alpha: u8) -> Cursor {
    let [w, h] = size.map(|n| n * 2);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() - w as f32 * 0.5 + radius * 2.;
            let dy = (y as f32 + 0.5 - h as f32 * 0.5).abs() - h as f32 * 0.5 + radius * 2.;
            let coverage = (radius * 2. + 0.5 - dx.max(0.).hypot(dy.max(0.))).clamp(0., 1.);
            pixels.extend_from_slice(&[
                gray,
                gray,
                gray,
                (f32::from(alpha) * coverage).round() as u8,
            ]);
        }
    }
    CursorImage::rgba(w, h, &pixels, [w / 2, h / 2], 2.).map_or(Cursor::Default, Cursor::Image)
}

fn circle_cursor() -> Cursor {
    static CURSOR: OnceLock<Cursor> = OnceLock::new();
    *CURSOR.get_or_init(|| cursor_image([19, 19], 9.5, 115, 153))
}

fn shape_cursor() -> Cursor {
    static CURSOR: OnceLock<Cursor> = OnceLock::new();
    *CURSOR.get_or_init(|| cursor_image([34, 34], 10., 77, 217))
}

fn beam_cursor() -> Cursor {
    static CURSOR: OnceLock<Cursor> = OnceLock::new();
    *CURSOR.get_or_init(|| cursor_image([3, 22], 1.5, 77, 217))
}

pub(super) struct Demo {
    custom: Switch,
    segment: usize,
    transform: PointerTransform,
    region: Option<usize>,
    menu: Option<[f32; 2]>,
    choice: Option<&'static str>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            custom: Switch::new(false),
            segment: 1,
            transform: PointerTransform::default(),
            region: None,
            menu: None,
            choice: None,
        }
    }
}

type Access<S> = fn(&mut S) -> &mut State;

fn section(title: &'static str, content: El, p: Palette) -> El {
    col()
        .gap(8.)
        .child(
            row()
                .h(22.)
                .center_y()
                .child(caption(title, 17., 700., p.label())),
        )
        .child(content)
}

fn button_row(width: f32, p: Palette, custom: bool) -> El {
    let mut buttons = el().w(width);
    let (mut x, mut y) = (0., 0.);
    for (name, w, effect) in [
        ("Automatic", 108., PointerEffect::Highlight),
        ("Highlight", 99., PointerEffect::Highlight),
        ("Lift", 72., PointerEffect::Lift),
        ("Hover", 75., PointerEffect::HoverShadow),
        ("Close", 72., PointerEffect::Highlight),
        ("Filled", 72., PointerEffect::Lift),
    ] {
        if x + w > width && x > 0. {
            x = 0.;
            y += 48.;
        }
        let (fill, color, radius) = match name {
            "Close" => (
                Color::srgb(0x767680).alpha(if p.dark { 0.24 } else { 0.12 }),
                p.secondary(),
                18.,
            ),
            "Filled" => (p.blue(), Color::WHITE, 6.),
            _ => (Color::TRANSPARENT, p.blue(), 8.),
        };
        let button = el()
            .size(w, 36.)
            .key(format!("pointer-button-{name}"))
            .absolute(x, y)
            .radius(radius)
            .center()
            .role("button")
            .label(name)
            .fill(fill)
            .child(caption(
                name,
                if name == "Close" { 15. } else { 17. },
                400.,
                color,
            ));
        buttons = buttons.child(effect.apply(button, w, radius, custom));
        x += w + 12.;
    }
    buttons.h(y + 36.)
}

fn tiles(width: f32, p: Palette, custom: bool) -> El {
    let mut tiles = el().w(width);
    let (mut x, mut y) = (0., 0.);
    for effect in PointerEffect::TILES {
        if x + 88. > width && x > 0. {
            x = 0.;
            y += 122.;
        }
        let (title, color) = effect.tile(p);
        let radius = if effect == PointerEffect::Lift {
            22.
        } else {
            16.
        };
        let tile = el()
            .absolute(x, y)
            .size(100., 115.)
            .offset(-6., -5.)
            .hover_group_pointer();
        let face = el()
            .size(88., 88.)
            .absolute(6., 5.)
            .key(format!("pointer-{effect:?}"))
            .label(title)
            .radius(radius)
            .fill(color);
        let tile = tile.child(effect.apply(face, 88., radius, custom)).child(
            el().absolute(0., 97.)
                .size(100., 18.)
                .center()
                .group_opacity(0.55, 1.)
                .child(caption(title, 12., 700., p.label())),
        );
        tiles = tiles.child(tile);
        x += 100.;
    }
    tiles.h(y + 110.)
}

fn regions<S: 'static>(state: &Demo, p: Palette, get: Access<S>) -> El {
    let mut grid = el()
        .key("pointer-grid")
        .size(210., 210.)
        .radius(18.)
        .fill(p.color(0xf2f2f7, 0x1c1c1e));
    for i in 0..9 {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let cell = el()
            .key(format!("cell.{}", i + 1))
            .absolute(col * 70., row * 70.)
            .size(70., 70.)
            .cursor(if state.custom.on {
                Cursor::Hidden
            } else {
                Cursor::Pointer
            })
            .on_hover_change(move |s: &mut S, entered, _| {
                let region = &mut get(s).pointer.region;
                if entered {
                    *region = Some(i);
                } else if *region == Some(i) {
                    *region = None;
                }
            })
            .child(
                el().absolute(4., 4.)
                    .size(62., 62.)
                    .radius(10.)
                    .fill(p.blue().alpha(0.12 + 0.06 * col)),
            );
        grid = grid.child(cell);
    }
    if let Some(i) = state.region {
        grid = grid.child(
            el().key("region-highlight")
                .absolute((i % 3) as f32 * 70. + 4., (i / 3) as f32 * 70. + 4.)
                .size(62., 62.)
                .radius(10.)
                .fill(p.label().alpha(0.13)),
        );
    }
    let readout = state.region.map_or_else(
        || "Outside the grid".to_owned(),
        |i| format!("Over cell.{}", i + 1),
    );
    row()
        .gap(16.)
        .child(grid)
        .child(caption(readout, 13., 400., p.secondary()).key("region-readout"))
}

fn segments<S: 'static>(state: &Demo, p: Palette, get: Access<S>) -> El {
    let mut bar = el()
        .size(280., 32.)
        .radius(16.)
        .fill(p.system_fill())
        .role("radiogroup")
        .focus_group()
        .child(
            el().key("period-highlight")
                .absolute(2. + 70. * state.segment as f32, 2.)
                .size(66., 28.)
                .radius(14.)
                .fill(p.color(0xffffff, 0x636366))
                .shadow(1., 4., Color::BLACK.alpha(0.14)),
        );
    for (i, title) in ["Day", "Week", "Month", "Year"].into_iter().enumerate() {
        let selected = state.segment == i;
        let button = el()
            .key(format!("period-{title}"))
            .role("radio")
            .label(title)
            .checked(selected)
            .focusable(true)
            .focus_ring(2., 1., p.blue())
            .focus_selected(selected)
            .size(70., 32.)
            .absolute(i as f32 * 70., 0.)
            .radius(16.)
            .center()
            .child(caption(
                title,
                13.,
                if selected { 600. } else { 400. },
                p.label(),
            ))
            .on_press(move |s: &mut S| get(s).pointer.segment = i);
        bar = bar.child(PointerEffect::Highlight.apply(button, 70., 16., state.custom.on));
    }
    bar
}

const HEART: Icon = Icon {
    name: "pointer-heart",
    view: 24.,
    body: r#"<path stroke="currentColor" fill="none" stroke-width="1.8" stroke-linejoin="round" d="M12 21C9 18 2 13 2 7.8 2 2 9 1.5 12 6 15 1.5 22 2 22 7.8 22 13 15 18 12 21Z"/>"#,
};
const SHARE: Icon = Icon {
    name: "pointer-share",
    view: 24.,
    body: r#"<path stroke="currentColor" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8 9H5Q4 9 4 10V21Q4 22 5 22H19Q20 22 20 21V10Q20 9 19 9H16M12 15V2M8 6L12 2 16 6"/>"#,
};

fn navigation(width: f32, p: Palette, custom: bool) -> El {
    let button = |name: &'static str, w: f32, content: El| {
        PointerEffect::Highlight.apply(
            el().size(w, 40.)
                .key(format!("bar-{name}"))
                .role("button")
                .label(name)
                .radius(20.)
                .center()
                .child(content),
            w,
            20.,
            custom,
        )
    };
    let group = |w| {
        row()
            .size(w, 40.)
            .radius(20.)
            .fill(p.color(0xffffff, 0x2c2c2e))
            .shadow(2., 10., Color::BLACK.alpha(0.12))
    };
    el().size(width, 54.)
        .center()
        .child(caption("Bar Buttons", 17., 600., p.label()))
        .child(group(64.).absolute(8., 7.).child(button(
            "Edit",
            64.,
            caption("Edit", 17., 400., p.label()),
        )))
        .child(
            group(88.)
                .absolute(width - 96., 7.)
                .child(button("Favorite", 44., icon(&HEART, 21.).color(p.label())))
                .child(button("Share", 44., icon(&SHARE, 21.).color(p.label()))),
        )
}

fn scroll_rows(width: f32, p: Palette) -> El {
    let mut rows = col().w(width).padding(12.).gap(8.);
    for i in 1..=16 {
        rows = rows.child(
            row()
                .key(format!("pointer-row-{i}"))
                .h(36.)
                .radius(10.)
                .fill(p.color(0xffffff, 0))
                .center_y()
                .px(12.)
                .child(caption(format!("Row {i}"), 15., 400., p.label())),
        );
    }
    col()
        .key("pointer-inner")
        .size(width, 180.)
        .radius(16.)
        .clip_rounded(16.)
        .fill(p.color(0xf2f2f7, 0x1c1c1e))
        .scroll(ScrollSpec::default())
        .child(rows)
}

fn transform<S: 'static>(state: &Demo, width: f32, p: Palette, get: Access<S>) -> El {
    let target = el()
        .key("pointer-target")
        .size(110., 110.)
        .radius(22.)
        .fill(p.orange())
        .center()
        .child(caption("Pinch or rotate", 12., 700., p.label()));
    el().key("pointer-transform")
        .size(width, 200.)
        .radius(18.)
        .center()
        .fill(p.color(0xf2f2f7, 0x1c1c1e))
        .child(state.transform.apply(target))
        .on_magnify(move |s: &mut S, ev, tx| {
            get(s).pointer.transform.magnify(ev.delta);
            tx.instant();
            true
        })
        .on_rotate(move |s: &mut S, ev, tx| {
            get(s).pointer.transform.rotate(ev.degrees);
            tx.instant();
            true
        })
}

fn secondary<S: 'static>(state: &Demo, p: Palette, get: Access<S>) -> El {
    col()
        .gap(8.)
        .child(
            row()
                .size(260., 64.)
                .center_y()
                .px(16.)
                .radius(16.)
                .key("pointer-menu-target")
                .fill(p.color(0x00c3d0, 0x00d2e0).alpha(0.25))
                .child(caption(
                    "Right-click or Control-click",
                    14.,
                    700.,
                    p.label(),
                ))
                .on_secondary_press(move |s: &mut S, at, _| {
                    get(s).pointer.menu = Some([at.x, at.y])
                }),
        )
        .child(
            row().h(20.).center_y().child(
                caption(
                    state.choice.map_or_else(
                        || "No action chosen yet.".to_owned(),
                        |title| format!("Chose {title}"),
                    ),
                    13.,
                    400.,
                    p.secondary(),
                )
                .key("pointer-menu-readout"),
            ),
        )
}

const COPY: Icon = Icon {
    name: "pointer-copy",
    view: 24.,
    body: r#"<g stroke="currentColor" stroke-width="1.7" fill="none"><rect x="8" y="7" width="13" height="15" rx="3"/><path d="M16 7V5Q16 2 13 2H6Q3 2 3 5V14Q3 17 6 17H8"/></g>"#,
};
const PIN: Icon = Icon {
    name: "pointer-pin",
    view: 24.,
    body: r#"<path d="M5 14L7 11Q9 10 9 8V4H7V2H17V4H15V8Q15 10 17 11L19 14ZM12 14V22" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round" stroke-linecap="round"/>"#,
};
const TRASH: Icon = Icon {
    name: "pointer-trash",
    view: 24.,
    body: r#"<path d="M3 6H21M9 6V4Q9 2 11 2H13Q15 2 15 4V6M5 6L6 20Q6 22 8 22H16Q18 22 18 20L19 6M10 10V18M14 10V18" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round" stroke-linecap="round"/>"#,
};

fn context_menu<S: 'static>(at: [f32; 2], viewport: [f32; 4], p: Palette, get: Access<S>) -> El {
    let [x, y, w, h] = viewport;
    let mut menu = col()
        .key("pointer-menu")
        .role("menu")
        .focus_group()
        .padding(5.)
        .absolute(
            (at[0] - x).clamp(0., (w - 166.).max(0.)),
            (at[1] - y).clamp(0., (h - 118.).max(0.)),
        )
        .w(166.)
        .radius(14.)
        .fill(p.color(0xffffff, 0x29292c))
        .shadow(6., 28., Color::BLACK.alpha(0.24))
        .modal(true, move |s: &mut S| get(s).pointer.menu = None);
    for (title, glyph) in [("Copy", &COPY), ("Pin", &PIN), ("Delete", &TRASH)] {
        menu = menu.child(
            row()
                .key(format!("pointer-menu-{title}"))
                .role("menuitem")
                .label(title)
                .focusable(true)
                .focus_ring(2., 0., p.blue())
                .h(36.)
                .px(12.)
                .center_y()
                .radius(9.)
                .hover(p.label().alpha(0.08))
                .cursor(Cursor::Pointer)
                .child(caption(title, 15., 400., p.label()).grow(1.))
                .child(icon(glyph, 17.).color(p.label()))
                .on_press(move |s: &mut S| {
                    let demo = &mut get(s).pointer;
                    demo.choice = Some(title);
                    demo.menu = None;
                }),
        );
    }
    menu
}

fn pointer_lock<S: 'static>(locked: bool, p: Palette, custom: bool) -> El {
    let button = el()
        .key("pointer-lock")
        .size(140., 38.)
        .center()
        .radius(6.)
        .fill(Color::srgb(0x787880).alpha(if p.dark { 0.32 } else { 0.16 }))
        .role("button")
        .label("Lock Pointer")
        .help("Press Escape to release the pointer")
        .pointer_lock(|_: &mut S, _, tx| tx.live_only())
        .child(caption("Lock Pointer", 17., 400., p.blue()));
    row()
        .gap(16.)
        .center_y()
        .child(PointerEffect::Highlight.apply(button, 140., 6., custom))
        .child(
            caption(
                if locked { "Locked" } else { "Unlocked" },
                13.,
                400.,
                p.secondary(),
            )
            .key("pointer-lock-state"),
        )
}

pub(super) fn demo<S: 'static>(
    state: &Demo,
    cx: &Cx<S>,
    get: Access<S>,
    width: f32,
    height: f32,
) -> El {
    let p = Palette {
        dark: cx.system_dark(),
    };
    let inner = width - 40.;
    let custom = state.custom.on;
    let toggle = state.custom.view(
        "pointer-switch",
        "Show Custom Pointer",
        p.dark,
        move |s: &mut S| &mut get(s).pointer.custom,
    );
    let paragraph = "Move the pointer over this paragraph: the pointer becomes a vertical beam as tall as a line of text, as it does over text on iPadOS.";
    let beam = row()
        .key("pointer-beam")
        .size(inner, 66.)
        .center_y()
        .hit()
        .cursor(if custom { beam_cursor() } else { Cursor::Text })
        .child(caption(paragraph, 15., 400., p.label()).w(inner).wrap());
    let content = col()
        .w(width)
        .px(20.)
        .pt(16.)
        .pb(38.)
        .gap(24.)
        .child(row().gap(12.).center_y().child(toggle).child(caption(
            "Show Custom Pointer",
            15.,
            400.,
            p.label(),
        )))
        .child(section("Buttons", button_row(inner, p, custom), p))
        .child(section("Effects and Shapes", tiles(inner, p, custom), p))
        .child(section("Text Beam", beam, p))
        .child(section("Regions", regions(state, p, get), p))
        .child(section("Segmented Control", segments(state, p, get), p))
        .child(section("Navigation Bar", navigation(inner, p, custom), p))
        .child(section(
            "Wheel and Trackpad Scrolling",
            scroll_rows(inner, p),
            p,
        ))
        .child(section(
            "Pinch and Rotate",
            transform(state, inner, p, get),
            p,
        ))
        .child(section("Secondary Click", secondary(state, p, get), p))
        .child(section(
            "Pointer Lock",
            pointer_lock::<S>(cx.pointer_locked(), p, custom),
            p,
        ));
    let scroll = col()
        .key("pointer-scroll")
        .size(width, height)
        .fill(p.color(0xffffff, 0))
        .scroll(ScrollSpec::default())
        .cursor(if custom {
            circle_cursor()
        } else {
            Cursor::Default
        })
        .child(content);
    let mut root = el().size(width, height).child(scroll);
    if let Some(at) = state.menu {
        let viewport = cx
            .window_layout("pointer-scroll")
            .unwrap_or([0., 0., width, height]);
        root = root.child(context_menu(at, viewport, p, get));
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, MagnifyEvent, RotateEvent, Runtime};

    fn runtime() -> Runtime<State> {
        let mut rt = Runtime::new(
            State::default(),
            |s, cx| demo(&s.pointer, cx, |s| s, 880., 636.),
            (880., 636.),
            Env::new(false, 2.),
        );
        rt.frame(0.);
        rt
    }

    fn scroll(rt: &mut Runtime<State>, dy: f32) {
        rt.wheel(12., 300., -dy);
        for _ in 0..30 {
            rt.frame(1. / 60.);
        }
    }

    fn tap(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1. / 60.);
    }

    #[test]
    fn pointer_shapes_and_region_entry_and_exit() {
        let mut rt = runtime();
        tap(&mut rt, "pointer-switch");
        assert!(rt.state.pointer.custom.on);
        let (x, y) = rt.find("pointer-Hidden").unwrap();
        rt.pointer_move(x, y);
        rt.frame(1. / 60.);
        assert_eq!(rt.cursor(), Cursor::Hidden);
        rt.pointer_move(420., 380.);
        rt.frame(1. / 60.);
        assert_eq!(rt.cursor(), beam_cursor());
        for (i, key) in [(0, "cell.1"), (4, "cell.5"), (2, "cell.3")] {
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_move(x, y);
            rt.frame(1. / 60.);
            assert_eq!(rt.state.pointer.region, Some(i));
        }
        rt.pointer_move(450., 450.);
        rt.frame(1. / 60.);
        assert!(rt.state.pointer.region.is_none());
    }

    #[test]
    fn segmented_control_and_inner_scroll_work_independently() {
        let mut rt = runtime();
        scroll(&mut rt, 620.);
        tap(&mut rt, "period-Year");
        assert_eq!(rt.state.pointer.segment, 3);
        let before = rt.scroll_offset_f64("pointer-scroll").unwrap();
        let (x, y) = rt.find("pointer-inner").unwrap();
        rt.wheel(x, y, -100.);
        for _ in 0..20 {
            rt.frame(1. / 60.);
        }
        assert!(rt.scroll_offset_f64("pointer-inner").unwrap().1 > 0.);
        assert_eq!(rt.scroll_offset_f64("pointer-scroll").unwrap(), before);
    }

    #[test]
    fn pinch_rotate_menu_and_lock() {
        let mut rt = runtime();
        scroll(&mut rt, 1200.);
        let (x, y) = rt.find("pointer-transform").unwrap();
        rt.magnify_event(MagnifyEvent::new(0.5).at(x, y));
        rt.rotate_event(RotateEvent::new(45.).at(x, y));
        rt.frame(1. / 60.);
        assert_eq!(
            rt.state.pointer.transform,
            PointerTransform {
                scale: 1.5,
                rotation: -std::f32::consts::FRAC_PI_4
            }
        );
        let (x, y) = rt.find("pointer-menu-target").unwrap();
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        rt.frame(1. / 60.);
        assert!(rt.state.pointer.menu.is_some());
        tap(&mut rt, "pointer-menu-Pin");
        assert_eq!(rt.state.pointer.choice, Some("Pin"));
        assert!(rt.state.pointer.menu.is_none());
        tap(&mut rt, "pointer-lock");
        assert!(rt.pointer_locked());
        rt.key(KeyEvent::from(Key::Escape));
        assert!(!rt.pointer_locked());
    }
}
