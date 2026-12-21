use super::*;
use rune::{Env, Runtime};

fn gallery(page: &'static str, width: f32) -> Runtime<State> {
    let view = match page {
        "Visual Effect" => effects_view,
        _ => lens_view,
    };
    let mut rt = Runtime::new(State::default(), view, (width, 636.), Env::new(false, 1.));
    rt.frame(0.);
    rt
}

fn effects_view(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    preview("Visual Effect", s, cx, |s| s, w, h)
}

fn lens_view(s: &State, cx: &mut Cx<State>) -> El {
    preview("Liquid Lens", s, cx, |s| s, 880., 636.)
}

fn tap(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn drag_lifts_then_commits_the_new_tab() {
    let mut rt = gallery("Liquid Lens", 880.);
    let (x, y) = rt.find("Home").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 172., y);
    rt.frame(0.016);
    assert_eq!(rt.state.tabs.selected, 0);
    assert_eq!(rt.state.tabs.tracking, Some(2.0));
    rt.pointer_up(x + 172., y);
    rt.frame(0.016);
    assert_eq!(rt.state.tabs.selected, 2);
    assert!(rt.state.tabs.tracking.is_none());
    tap(&mut rt, "Search");
    assert_eq!(rt.state.tabs.selected, 1);
}

#[test]
fn disabled_switches_ignore_taps() {
    let mut rt = gallery("Liquid Lens", 880.);
    for key in ["switch-0", "switch-1", "switch-2", "switch-3"] {
        tap(&mut rt, key);
    }
    assert_eq!(
        rt.state.switches.each_ref().map(|s| s.on),
        [true, false, false, true]
    );
}

#[test]
fn dragging_a_switch_moves_its_lens_and_cancels_safely() {
    let mut rt = gallery("Liquid Lens", 880.);
    let (x, y) = rt.find("switch-0").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 30., y);
    rt.frame(0.016);
    assert!(
        rt.state.switches[0]
            .drag
            .map(|t| 20.5 + t * 22.0)
            .is_some_and(|x| x > 42.5 && x < 54.5)
    );
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    rt.frame(0.016);
    assert!(rt.state.switches[0].drag.is_none());
    assert!(!rt.state.switches[0].on);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 24., y);
    rt.pointer_up(x + 24., y);
    rt.frame(0.016);
    assert!(rt.state.switches[0].on);
}

#[test]
fn cancelled_tab_drag_preserves_selection() {
    let mut rt = gallery("Liquid Lens", 880.);
    let (x, y) = rt.find("Home").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 86., y);
    rt.frame(0.016);
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    rt.frame(0.016);
    assert_eq!(rt.state.tabs.selected, 0);
    assert!(rt.state.tabs.tracking.is_none());
}

#[test]
fn flex_resists_travel_and_releases() {
    let mut rt = gallery("Visual Effect", 880.);
    let (x, y) = rt.find("Interactive Clear").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 60., y - 30.);
    rt.frame(0.016);
    let (_, dx, dy) = rt.state.flex.unwrap();
    assert!(dx > 0. && dy < 0. && dx.hypot(dy) < 10.);
    rt.pointer_up(x + 60., y - 30.);
    rt.frame(0.016);
    assert!(rt.state.flex.is_none());
}

#[test]
fn inspector_selects_wallpaper_and_clamps_both_ranges() {
    let mut rt = gallery("Visual Effect", 880.);
    tap(&mut rt, "wallpaper-Pink");
    assert_eq!(rt.state.wallpaper, 2);
    for (key, delta) in [("effect-radius", 500.), ("effect-spacing", -500.)] {
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + delta, y);
        rt.pointer_up(x + delta, y);
        rt.frame(0.016);
    }
    assert_eq!((rt.state.radius, rt.state.spacing), (34., 0.));
}

#[test]
fn glass_grid_wraps_at_the_gallery_breakpoint() {
    let mut wide = gallery("Visual Effect", 880.);
    let mut narrow = gallery("Visual Effect", 640.);
    for (rt, dy) in [(&mut wide, 0.), (&mut narrow, 100.)] {
        let (_, first) = rt.find("Regular").unwrap();
        let (_, last) = rt.find("Interactive Clear").unwrap();
        assert!((last - first - dy).abs() < 0.5);
    }
}
