//! UiUi material previews, including the shared switch and tab selection lens.
mod inspector;
mod material;
#[cfg(test)]
mod tests;

use crate::controls::{MAIN_TABS, Switch, TabBar, blue as accent};
pub use material::{BlurStyle, GlassStyle, LiquidLens, Vibrancy};
use rune::{
    Align, Color, Cx, El, Icon, Phase, ScrollSpec, Spring, TextStyle, col, el, icon, row, text,
};
pub fn wallpaper(name: &str, width: f32, height: f32, dark: bool) -> El {
    let index = match name {
        "CirclesBlue" | "Circles" => 1,
        "CirclesPink" | "Pink" => 2,
        "MiniPurple" | "Mini" => 3,
        _ => 0,
    };
    crate::content::wallpaper(index, dark, width, height).a11y_hidden()
}

const WALLPAPERS: [&str; 4] = ["Circles", "Waves", "Pink", "Mini"];
const SECTIONS: [&str; 6] = [
    "LIQUID GLASS",
    "ADAPTIVE SYSTEM MATERIALS",
    "LIGHT SYSTEM MATERIALS",
    "DARK SYSTEM MATERIALS",
    "CLASSIC BLUR STYLES",
    "VIBRANCY HIERARCHY",
];
type Get<S> = fn(&mut S) -> &mut State;

pub struct State {
    wallpaper: usize,
    radius: f32,
    spacing: f32,
    slider: Option<inspector::Parameter>,
    flex: Option<(&'static str, f32, f32)>,
    pub tabs: TabBar,
    switches: [Switch; 4],
}

impl Default for State {
    fn default() -> Self {
        Self {
            wallpaper: 0,
            radius: 20.,
            spacing: 24.,
            slider: None,
            flex: None,
            tabs: TabBar::new(&MAIN_TABS),
            switches: std::array::from_fn(|i| {
                let mut switch = Switch::new(i % 2 == 1);
                switch.enabled = i < 2;
                switch
            }),
        }
    }
}

fn label(value: &str, size: f32, weight: f32, color: Color) -> El {
    text(value).font(TextStyle::new(size, weight)).color(color)
}

fn symbol(glyph: &'static Icon, size: f32, color: Color) -> El {
    icon(glyph, size).color(color).a11y_hidden()
}

static SPARKLES: Icon = Icon {
    name: "effects-sparkles",
    view: 24.,
    body: r#"<path fill="currentColor" d="M14.7 4q.7 7 2.8 8.3Q19 13 24 14q-5 .8-6.5 2-1.8 1-2.8 8-1-7-2.9-8Q10 14.8 5 14q5-.9 6.8-1.9Q14 11 14.7 4ZM6 1q.5 4.6 4.8 5Q6.4 6.4 6 11q-.5-4.6-5-5 4.5-.5 5-5ZM3 10l.8 2.2L6 13l-2.2.8L3 16l-.8-2.2L0 13l2.2-.8Z"/>"#,
};
static DROP: Icon = Icon {
    name: "effects-droplet",
    view: 24.,
    body: r#"<path d="M12 2Q4 11 4 15a8 8 0 0 0 16 0Q20 11 12 2Z" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M4 15Q8 13 12 15T20 15A8 8 0 0 1 4 15Z" fill="currentColor"/>"#,
};
static HAND: Icon = Icon {
    name: "effects-tap",
    view: 24.,
    body: r#"<path d="M8 9a4 4 0 1 1 6 0m-4 5V6a1.4 1.4 0 0 1 2.8 0v5q2.5-1.2 3 1 2.5-1 3 1 2-1 2 2v3l-2 4h-9l-6-8q0-2.5 2.5-1l3.7 4Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

fn flex<S: 'static>(surface: El, key: &'static str, s: &State, get: Get<S>) -> El {
    let held = s.flex.filter(|(id, _, _)| *id == key);
    let (_, dx, dy) = held.unwrap_or((key, 0., 0.));
    surface
        .key(key)
        .label(key)
        .role("button")
        .scale(if held.is_some() { 1.035 } else { 1. })
        .offset(dx, dy)
        .motion(Spring::new(0.32, 0.18))
        .on_drag(move |app: &mut S, drag, _| {
            get(app).flex = (drag.phase != Phase::Up).then(|| {
                let distance = drag.dx.hypot(drag.dy);
                let factor = 10. / (distance + 50.);
                (key, drag.dx * factor, drag.dy * factor)
            });
        })
}

fn glass_grid<S: 'static>(s: &State, get: Get<S>, w: f32, dark: bool) -> El {
    let columns = if w >= 620. { 4 } else { 2 };
    let tile_width = ((w + 12.) / columns as f32).floor() - 12.;
    let ink = Vibrancy::Label.ink(dark);
    let specs = [
        (
            "Regular",
            "GlassEffectStyle::Regular",
            &SPARKLES,
            GlassStyle::Regular,
        ),
        ("Clear", "GlassEffectStyle::Clear", &DROP, GlassStyle::Clear),
        (
            "Interactive Regular",
            "Press & drag flex",
            &HAND,
            GlassStyle::Regular,
        ),
        (
            "Interactive Clear",
            "Press & drag flex",
            &HAND,
            GlassStyle::Clear,
        ),
    ];
    let mut grid = col().gap(12.);
    for (i, tiles) in specs.chunks(columns).enumerate() {
        let mut line = row().gap(12.).h(88.);
        for (j, &(title, detail, glyph, style)) in tiles.iter().enumerate() {
            let tile = style
                .view(tile_width, 88., s.radius, dark)
                .key(title)
                .child(symbol(glyph, 18., ink).absolute(14., 14.))
                .child(
                    label(title, 14., 600., ink)
                        .absolute(14., 38.)
                        .max_w(tile_width - 20.)
                        .truncate(),
                )
                .child(
                    label(detail, 11., 400., ink.alpha(0.62))
                        .absolute(14., 58.)
                        .max_w(tile_width - 20.)
                        .truncate(),
                );
            line = line.child(if i * columns + j >= 2 {
                flex(tile, title, s, get)
            } else {
                tile
            });
        }
        grid = grid.child(line);
    }
    let pw = ((w - 50.) / 3.).floor().clamp(80., 156.);
    let x = ((w - (pw * 3. + 26.)) / 2.).round();
    let r = s.radius.min(26.);
    let mut stage = el().size(w, 80.).key("merge-stage");
    let (dx, dy) = s
        .flex
        .filter(|(key, _, _)| matches!(*key, "Regular A" | "Regular B"))
        .map_or((0., 0.), |(_, dx, dy)| (dx * 0.5, dy * 0.5));
    stage = stage.child(
        crate::glass::glass_pair(pw, 52., r, dark, s.spacing, 10.)
            .key("merged-glass")
            .absolute(x, 14.)
            .offset(dx, dy)
            .motion(Spring::new(0.32, 0.18)),
    );
    for (i, title) in ["Regular A", "Regular B", "Clear"].into_iter().enumerate() {
        let item = match i {
            2 => GlassStyle::Clear.view(pw, 52., r, dark),
            _ => el().size(pw, 52.).radius(r),
        };
        let dx = [0., pw + 10., pw * 2. + 26.][i];
        let key = if i == 2 { "Clear pill" } else { title };
        stage = stage.child(
            flex(
                item.center().child(label(title, 14., 600., ink)),
                key,
                s,
                get,
            )
            .absolute(x + dx, 14.),
        );
    }
    grid.child(stage)
}

fn material_grid(w: f32, section: usize, radius: f32, dark: bool) -> El {
    use BlurStyle::*;
    let columns = if w >= 620. { 3 } else { 2 };
    let tile_width = ((w + 12.) / columns as f32).floor() - 12.;
    let classic = section == 4;
    let h = if classic { 72. } else { 82. };
    let suffix = match section {
        2 => "Light",
        3 => "Dark",
        _ => "",
    };
    let styles = if classic {
        [
            ("Extra Light", "extraLight", ExtraLight),
            ("Light", "light", Light),
            ("Dark", "dark", Dark),
            ("Regular", "regular", ClassicRegular),
            ("Prominent", "prominent", Prominent),
        ]
    } else {
        [
            ("Ultra Thin", "systemUltraThinMaterial", UltraThin),
            ("Thin", "systemThinMaterial", Thin),
            ("Regular", "systemMaterial", Regular),
            ("Thick", "systemThickMaterial", Thick),
            ("Chrome", "systemChromeMaterial", Chrome),
        ]
    };
    let mut grid = col().gap(12.);
    for tiles in styles.chunks(columns) {
        let mut line = row().gap(12.).h(h);
        for &(name, api, style) in tiles {
            let tone = match (style, section) {
                (Light | ExtraLight, _) | (_, 2) => false,
                (Dark, _) | (_, 3) => true,
                _ => dark,
            };
            let title = format!("{name} {suffix}");
            let detail = format!("{api}{suffix}");
            let mut tile = style
                .view(tile_width, h, radius, tone)
                .key(detail.clone())
                .child(
                    label(title.trim_end(), 14., 600., Vibrancy::Label.ink(tone))
                        .absolute(14., if classic { 15. } else { 14. }),
                )
                .child(
                    label(&detail, 11., 400., Vibrancy::SecondaryLabel.ink(tone))
                        .absolute(14., if classic { 38. } else { 35. })
                        .max_w(tile_width - 24.)
                        .truncate(),
                );
            if !classic {
                tile = tile.child(
                    Vibrancy::Fill
                        .swatch(style, tone)
                        .size(72., 4.)
                        .radius(2.)
                        .absolute(14., 62.),
                );
            }
            line = line.child(tile);
        }
        grid = grid.child(line);
    }
    grid
}

fn vibrancy(w: f32, r: f32, dark: bool) -> El {
    use Vibrancy::*;
    let style = BlurStyle::Regular;
    let mut card = style.view(w, 248., r, dark).key("vibrancy-hierarchy");
    for (i, (name, api, weight, tone)) in [
        ("Primary Label", ".label", 600., Label),
        ("Secondary Label", ".secondaryLabel", 500., SecondaryLabel),
        ("Tertiary Label", ".tertiaryLabel", 400., TertiaryLabel),
        (
            "Quaternary Label",
            ".quaternaryLabel",
            400.,
            QuaternaryLabel,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 14. + i as f32 * 34.;
        card = card
            .child(label(name, 15., weight, tone.ink(dark)).absolute(18., y + 5.))
            .child(
                label(api, 12., 400., tone.ink(dark))
                    .w(132.)
                    .align(Align::End)
                    .absolute(w - 150., y + 7.),
            );
    }
    card = card
        .child(label("Separator (.separator)", 12., 500., Separator.ink(dark)).absolute(18., 156.))
        .child(
            Separator
                .swatch(style, dark)
                .absolute(164., 164.)
                .size(w - 182., 1.),
        );
    let sw = ((w - 56.) / 3.).floor();
    for (i, (name, level)) in [
        ("Fill", Fill),
        ("Secondary Fill", SecondaryFill),
        ("Tertiary Fill", TertiaryFill),
    ]
    .into_iter()
    .enumerate()
    {
        card = card.child(
            level
                .swatch(style, dark)
                .size(sw, 44.)
                .radius(10.)
                .center()
                .absolute(18. + i as f32 * (sw + 10.), 186.)
                .child(label(name, 12., 600., Label.ink(dark))),
        );
    }
    card
}

fn showcase<S: 'static>(s: &State, get: Get<S>, width: f32, height: f32, dark: bool) -> El {
    let w = (width - if width >= 640. { 48. } else { 32. }).clamp(200., 880.);
    let x = ((width - w) / 2.).round();
    let mut content = col()
        .w(width)
        .pt(16.)
        .pb(28.)
        .px(x)
        .gap(24.)
        .child(inspector::view(s, get, w, dark));
    for (i, name) in SECTIONS.into_iter().enumerate() {
        let badge = BlurStyle::Chrome
            .surface(13., dark)
            .key(name)
            .center()
            .h(26.)
            .px(12.)
            .child(label(name, 11., 600., Vibrancy::Label.ink(dark)));
        let grid = match i {
            0 => glass_grid(s, get, w, dark),
            5 => vibrancy(w, s.radius, dark),
            _ => material_grid(w, i, s.radius, dark),
        };
        content = content.child(col().w(w).gap(10.).child(row().child(badge)).child(grid));
    }
    el().size(width, height)
        .child(wallpaper(WALLPAPERS[s.wallpaper], width, height, dark).absolute(0., 0.))
        .child(
            col()
                .key("effects-scroll")
                .size(width, height)
                .scroll(ScrollSpec::default())
                .child(content),
        )
}

pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let dark = cx.system_dark();
    match page {
        "Visual Effect" => showcase(state, get, width, height, dark),
        "Liquid Lens" | "Tab Bar" | "Switch" => {
            let mut scene = el().size(width, height);
            if page == "Switch" {
                scene = scene.fill(Color::srgb(0x2e3342));
            } else {
                let index = state.tabs.selected;
                let title = MAIN_TABS[index].title;
                let image = ["Waves", "CirclesBlue", "CirclesPink"][index];
                let ink = Vibrancy::Label.ink(dark);
                let cw = (width - 48.).clamp(48., 520.);
                let bg = Color::srgb(if dark { 0x1c1c1e } else { 0xf2f2f7 });
                let hint = "Tap a tab, or hold and slide across the Liquid Glass lens. Switching tabs cycles iPadOS wallpapers.";
                let caption = col()
                    .key("lens-caption")
                    .size(cw, 158.)
                    .radius(20.)
                    .continuous_corners()
                    .fill(bg.alpha(0.82))
                    .px(20.)
                    .py(18.)
                    .gap(6.)
                    .child(label("Tab Bar", 28., 700., ink))
                    .child(
                        label(&format!("Selected: {title}"), 15., 600., ink).key("lens-selection"),
                    )
                    .child(label(hint, 13., 400., ink.alpha(0.6)).w(cw - 40.).wrap());
                scene = scene
                    .child(wallpaper(image, width, height, dark).absolute(0., 0.))
                    .child(caption.absolute(24., 20.))
                    .child(
                        state
                            .tabs
                            .view("tabs", dark, move |s: &mut S| &mut get(s).tabs)
                            .absolute((width - state.tabs.width()) / 2., (height - 125.).max(190.)),
                    );
            }
            if page != "Tab Bar" {
                let (x, y, spacing) = if page == "Switch" {
                    (90., 180., 130.)
                } else {
                    (140., 220., 95.)
                };
                for (i, switch) in state.switches.iter().enumerate() {
                    scene = scene.child(
                        switch
                            .view(
                                &format!("switch-{i}"),
                                &format!("Switch {}", i + 1),
                                dark,
                                move |s: &mut S| &mut get(s).switches[i],
                            )
                            .absolute(x + i as f32 * spacing, y),
                    );
                }
            }
            scene
        }
        _ => el().size(width, height),
    }
}
