#![forbid(unsafe_code)]

mod catalog;
mod standard;

use catalog::{PAGES, SCENES};
use rune::{App, AppSpec, Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, text};
use uiui_rune::controls::{blue, ink};
use uiui_rune::glass::GlassCompositor;
use uiui_rune::{content, effects, feedback, presentation, selection};

#[derive(Default)]
struct Gallery {
    page: usize,
    generation: u64,
    standard: standard::State,
    content: content::State,
    effects: effects::State,
    feedback: feedback::State,
    presentation: presentation::State,
    selection: selection::State,
}

impl Gallery {
    fn select(&mut self, page: usize, tx: &mut Tx) {
        *self = Self {
            page,
            generation: self.generation + 1,
            ..Self::default()
        };
        tx.instant();
    }
    fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        standard::poll(&mut self.standard, clock, tx)
            | selection::poll(&mut self.selection, clock, tx)
            | presentation::poll(&mut self.presentation, clock, tx)
    }
}

fn view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    let dark = cx.system_dark();
    let (width, height) = cx.window_size();
    let page = &PAGES[s.page];
    let button = |title: &str, w, selected| {
        let fill = if selected {
            blue(dark).alpha(0.18)
        } else {
            Color::srgb(0x767680).alpha(if dark { 0.24 } else { 0.12 })
        };
        el().size(w, 44.0)
            .radius(8.0)
            .fill(fill)
            .center_y()
            .px(12.0)
            .focusable(true)
            .focus_ring(2.0, 2.0, blue(dark))
            .role("button")
            .label(title)
            .press_scale(0.98)
            .child(
                text(title.to_owned())
                    .font(TextStyle::new(13.0, 600.0))
                    .color(ink(dark)),
            )
    };
    let mut list = col().w(210.0).px(12.0).gap(6.0).pb(18.0);
    for (i, p) in PAGES.iter().enumerate() {
        list = list.child(
            button(p.title, 186.0, i == s.page)
                .key(format!("show-{}", p.slug))
                .a11y_selected(i == s.page)
                .on_press(move |s: &mut Gallery, tx: &mut Tx| s.select(i, tx)),
        );
    }
    let sidebar = el()
        .size(210.0, height)
        .absolute(0.0, 0.0)
        .fill(Color::srgb(if dark { 0x1c1c1e } else { 0xf2f2f7 }))
        .child(
            text("COMPONENTS")
                .font(TextStyle::new(11.0, 600.0))
                .color(ink(dark))
                .absolute(24.0, 28.0),
        )
        .child(
            col()
                .key("catalog")
                .absolute(0.0, 60.0)
                .size(210.0, height - 60.0)
                .scroll(ScrollSpec::default())
                .child(list),
        );
    let (w, h) = ((width - 242.0).max(0.0), (height - 144.0).max(0.0));
    let preview = (page.preview)(s, cx, w, h);
    el().size(width, height)
        .fill(ink(!dark))
        .child(sidebar)
        .child(
            text(page.title)
                .key("title")
                .font(TextStyle::new(24.0, 600.0))
                .color(ink(dark))
                .absolute(234.0, 26.0),
        )
        .child(
            text(page.description)
                .wrap()
                .w((w - 16.0).min(640.0))
                .font(TextStyle::new(13.0, 400.0))
                .color(ink(dark))
                .absolute(234.0, 76.0),
        )
        .child(
            button("Reset Preview", 130.0, false)
                .key("reset")
                .absolute(width - 154.0, 22.0)
                .on_press(|s: &mut Gallery, tx: &mut Tx| s.select(s.page, tx)),
        )
        .child(
            el().key(format!("{}-{}", page.slug, s.generation))
                .absolute(226.0, 128.0)
                .size(w, h)
                .clip_rounded(0.0)
                .child(preview),
        )
}

fn spec() -> AppSpec<Gallery> {
    AppSpec {
        scenes: SCENES,
        poll: Some(Gallery::poll),
        min_size: Some((882.0, 644.0)),
        ..AppSpec::new("KitGallery", (1120.0, 780.0), Gallery::default, view)
    }
}

fn main() {
    content::load_wallpapers(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../KitGallery/Resources/KitGallery/Wallpapers"),
    );
    App::new(spec())
        .compositor(GlassCompositor::default())
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn gallery() -> Runtime<Gallery> {
        let mut rt = Runtime::new(
            Gallery::default(),
            view,
            (1120.0, 780.0),
            Env {
                scale: 2.0,
                system_dark: false,
            },
        );
        rt.frame(0.0);
        rt
    }
    fn tap(rt: &mut Runtime<Gallery>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("Missing {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    #[test]
    fn every_scene_has_a_preview_and_a_reset_control() {
        assert_eq!(SCENES.len(), 22);
        for (slug, init) in SCENES {
            let mut state = Gallery::default();
            init(&mut state);
            let mut rt = Runtime::new(
                state,
                view,
                (882.0, 644.0),
                Env {
                    scale: 1.0,
                    system_dark: true,
                },
            );
            rt.frame(0.0);
            let rect = rt.presented(&format!("{slug}-0")).unwrap().0;
            assert_eq!(rect, [226.0, 128.0, 640.0, 500.0]);
            assert!(rt.find("reset").is_some());
        }
    }
    #[test]
    fn changing_and_resetting_previews_recreates_the_controls() {
        let mut rt = gallery();
        tap(&mut rt, "Search");
        assert_eq!(rt.state.effects.tabs.selected, 1);
        tap(&mut rt, "reset");
        assert_eq!(rt.state.effects.tabs.selected, 0);
        tap(&mut rt, "show-switch");
        assert!(rt.find("switch-0").is_some());
        assert!(rt.find("tabs").is_none());
    }
}
