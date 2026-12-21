use rune::{
    Align, Color, Cx, El, Icon, Phase, ScrollSpec, Spring, TextStyle, Transition, Tx, col, el,
    icon, row, text,
};

mod alert;
mod context;
mod menu;
mod navigation;

pub use alert::{Alert, AlertAction, AlertStyle};
pub use menu::{ContextMenu, MenuAction, MenuLayout, MenuSection, MenuState};
pub use navigation::NavigationStack;

type Get<S> = fn(&mut S) -> &mut State;

#[derive(Default)]
pub struct State {
    nav: NavigationStack<navigation::Page>,
    alert: Option<usize>,
    result: Option<&'static str>,
    demo: context::Demo,
    popup: Option<context::Popup>,
}

pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: Get<S>,
    width: f32,
    height: f32,
) -> El {
    let p = Palette::new(cx.system_dark());
    let mut view = el()
        .key("uiui-presentation")
        .size(width, height)
        .fill(p.ground);
    let content = match page {
        "Navigation" => navigation::demo(state, get, width, height, p),
        "Alert" => alert::demo(state, get, width, height, p),
        "Context Menu" => context::demo(state, get, width, height, p),
        _ => return view,
    };
    view = view.child(content);
    if let Some(popup) = &state.popup {
        view = view.child(popup.view(state, get, cx, width, height, p));
    }
    view
}

pub fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    state.demo.poll(now, tx)
}

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    ground: Color,
    secondary: Color,
    ink: Color,
    muted: Color,
    tint: Color,
    red: Color,
    fill: Color,
    glass: Color,
}

fn c(hex: &str) -> Color {
    rune::hex(hex).expect("UiUi palette uses sRGB hex values")
}

impl Palette {
    fn new(dark: bool) -> Self {
        let pick = |day, night| c(if dark { night } else { day });
        Self {
            dark,
            ground: pick("#ffffff", "#000000"),
            secondary: pick("#f2f2f7", "#1c1c1e"),
            ink: pick("#000000", "#ffffff"),
            muted: pick("#3c3c43", "#ebebf5").alpha(0.6),
            tint: pick("#0088ff", "#0091ff"),
            red: pick("#ff383c", "#ff4245"),
            fill: c("#767680").alpha(if dark { 0.24 } else { 0.12 }),
            glass: pick("#ffffff", "#2c2c2e").alpha(0.92),
        }
    }
    fn surface(self, radius: f32) -> El {
        col()
            .radius(radius)
            .continuous_corners()
            .backdrop_blur(18.0)
            .fill(self.glass)
            .shadow(6.0, 26.0, Color::BLACK.alpha(0.17))
    }
    fn button(self, title: &str, size: f32) -> El {
        el().role("button")
            .label(title)
            .center()
            .focusable(true)
            .focus_ring(2.0, 1.0, self.tint)
            .radius(12.0)
            .hover(self.ink.alpha(0.05))
            .press(self.ink.alpha(0.1))
            .child(label(title, size, 400.0, self.tint))
    }
}

fn label(title: &str, size: f32, weight: f32, ink: Color) -> El {
    text(title).font(TextStyle::new(size, weight)).color(ink)
}

mod glyph {
    pub use crate::symbols::{
        BOOKMARK, HEART, HOME, MINUS, MORE, PHOTO as IMAGE, PLUS, PROFILE as USER, SEARCH, SHARE,
        STAR as SPARKLES,
    };
    use rune::Icon;
    macro_rules! stroke {
        ($name:ident,$path:literal) => {
            pub static $name: Icon = Icon {
                name: concat!("uiui-",stringify!($name)), view:24.0,
                body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" d=""#,$path,r#""/>"#)
            };
        }
    }
    stroke!(LEFT, "M16 3 7 12l9 9");
    stroke!(RIGHT, "M8 3l9 9-9 9");
    stroke!(CHECK, "m3 12 6 6L21 5");
    stroke!(
        STAR,
        "m12 2 3 6.5 7.2 1-5.3 5 .9 7-5.8-3.3-6.2 3.3 1-7-5-5 7.1-1Z"
    );
    stroke!(FLAG, "M4 22V4q4-3 8 0t8 0v11q-4 3-8 0t-8 0");
    stroke!(BELL, "M4 18q2-4 2-9a6 6 0 0 1 12 0q0 5 2 9ZM10 21q2 2 4 0");
    stroke!(
        FOLDER,
        "M2 18V6q0-2 2-2h5l3 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2ZM3 10h18"
    );
    stroke!(CLOCK, "M12 2a10 10 0 1 0 .1 0ZM12 6v6l4 2");
    stroke!(LIST, "M3 6h.5M8 6h13M3 12h.5M8 12h13M3 18h.5M8 18h13");
    stroke!(
        TRASH,
        "M3 6h18M9 6V3h6v3M5 6l1 14q0 2 2 2h8q2 0 2-2l1-14m-9 4v8m4-8v8"
    );
    stroke!(PIN, "m14 2 8 8-3 1-4 4-1 5L4 10l5-1 4-4Zm-5 13-7 7");
    stroke!(
        COPY,
        "M9 8h10q2 0 2 2v10q0 2-2 2H9q-2 0-2-2V10q0-2 2-2Zm7-4q0-2-2-2H5q-2 0-2 2v11q0 2 1 2"
    );
    stroke!(
        CLIPBOARD,
        "M8 5H6q-2 0-2 2v13q0 2 2 2h12q2 0 2-2V7q0-2-2-2h-2M8 3h8v4H8Z"
    );
    stroke!(
        DOWNLOAD,
        "M12 2v13m-5-5 5 5 5-5M3 16v3q0 2 2 2h14q2 0 2-2v-3"
    );
    stroke!(ARCHIVE, "M2 3h20v5H2ZM4 8v11q0 2 2 2h12q2 0 2-2V8M9 12h6");
    stroke!(TAG, "M3 3h9l10 10-9 9L3 12ZM8 7a1 1 0 1 0 .1 0");
}

#[cfg(test)]
mod tests {
    use super::*;
    use alert::SAMPLES;
    use rune::{Env, Runtime};

    fn runtime(page: &'static str) -> Runtime<State> {
        fn render<const INDEX: usize>(s: &State, cx: &mut Cx<State>) -> El {
            preview(
                ["Navigation", "Alert", "Context Menu"][INDEX],
                s,
                cx,
                |s| s,
                880.0,
                636.0,
            )
        }
        let view: fn(&State, &mut Cx<State>) -> El = match page {
            "Navigation" => render::<0>,
            "Alert" => render::<1>,
            _ => render::<2>,
        };
        let mut rt = Runtime::new(State::default(), view, (880.0, 636.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn navigation_previews_and_preserves_the_previous_page() {
        let mut rt = runtime("Navigation");
        rt.click("nav-sort");
        rt.click("menu-Size");
        rt.click("nav-push-1");
        rt.click("nav-control-0");
        rt.click("nav-control-1");
        rt.settle_all();
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.presented("nav-page-2").expect("pushed page").0[0], 440.0);
        rt.click("nav-control-2");
        assert_eq!(rt.state.nav.depth(), 1);
        assert_eq!(rt.state.nav.current().popup, "Size");
    }

    #[test]
    fn disabled_action_does_not_dismiss_alert() {
        let mut rt = runtime("Alert");
        rt.click("alert-6");
        rt.click("alert-action-1");
        assert_eq!(rt.state.alert, Some(6));
        rt.click("alert-action-0");
        assert_eq!(rt.state.result, Some("Cancel"));
        assert!(rt.state.alert.is_none());
    }

    #[test]
    fn navigation_menu_drills_into_sort_choices() {
        let mut rt = runtime("Navigation");
        rt.click("nav-more-1");
        rt.click("menu-Sort By");
        rt.click("menu-Size");
        assert_eq!(rt.state.nav.current().sort, "Size");
        assert!(rt.state.popup.is_none());
    }

    #[test]
    fn live_menu_keeps_state_until_reset() {
        let mut rt = runtime("Context Menu");
        rt.click("context-live");
        rt.click("menu-Increment (+1)");
        rt.click("menu-Mixed Selection");
        assert!(rt.state.popup.is_some());
        rt.click("menu-Reset Counter");
        assert!(rt.state.popup.is_none());
    }

    #[test]
    fn interactive_pop_can_cancel_or_finish_but_never_pop_the_root() {
        let mut nav = NavigationStack::new("Library");
        assert!(!nav.preview_back(0.25));
        nav.push("Page 2");
        assert!(nav.preview_back(0.25));
        assert!(nav.preview_back(0.5));
        assert_eq!(nav.depth(), 2);
        nav.cancel();
        assert_eq!(*nav.current(), "Page 2");
        assert!(nav.preview_back(0.25));
        nav.finish();
        assert_eq!(*nav.current(), "Library");
        assert!(nav.pop().is_none());
    }

    #[test]
    fn cancel_is_first_in_a_row_and_last_in_a_stack() {
        let row = &SAMPLES[1].1;
        let stack = &SAMPLES[2].1;
        assert_eq!(row.order(true), [0, 1]);
        assert_eq!(stack.order(false), [0, 2, 1]);
    }
}
