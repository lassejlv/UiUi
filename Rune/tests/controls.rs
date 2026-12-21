use rune::{Cx, El, Env, Key, KeyEvent, Runtime, el};
use uiui_rune::controls::{MAIN_TABS, PageControl, Slider, Stepper, Switch, TabBar};

struct Controls {
    tabs: TabBar,
    switch: Switch,
    slider: Slider,
    pages: PageControl,
    stepper: Stepper,
}

fn view(s: &Controls, _: &mut Cx<Controls>) -> El {
    el().size(320.0, 320.0)
        .child(
            s.tabs
                .view("tabs", false, |s: &mut Controls| &mut s.tabs)
                .absolute(20.0, 10.0),
        )
        .child(
            s.switch
                .view("switch", "Switch", false, |s: &mut Controls| &mut s.switch)
                .absolute(20.0, 90.0),
        )
        .child(
            s.slider
                .view("slider", "Slider", 237.0, false, |s: &mut Controls| {
                    &mut s.slider
                })
                .absolute(20.0, 140.0),
        )
        .child(
            s.pages
                .view("pages", false, |s: &mut Controls| &mut s.pages)
                .absolute(20.0, 200.0),
        )
        .child(
            s.stepper
                .view("stepper", "Quantity", false, |s: &mut Controls| {
                    &mut s.stepper
                })
                .absolute(20.0, 250.0),
        )
}

fn runtime() -> Runtime<Controls> {
    let mut stepper = Stepper::new(1.0, 5.0, 5.0);
    stepper.wraps = true;
    let state = Controls {
        tabs: TabBar::new(&MAIN_TABS),
        switch: Switch::new(false),
        slider: Slider::new(0.5),
        pages: PageControl::new(12, 5),
        stepper,
    };
    let mut rt = Runtime::new(state, view, (320.0, 320.0), Env::new(false, 2.0));
    rt.poll = Some(|s, clock, tx| s.stepper.poll(clock, tx));
    rt.frame(0.0);
    rt
}

fn gesture(rt: &mut Runtime<Controls>, key: &str, dx: f32) {
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.02);
    if dx != 0.0 {
        rt.pointer_move(x + dx, y);
        rt.frame(0.1);
    }
    rt.pointer_up(x + dx, y);
    rt.frame(0.02);
}

#[test]
fn switch_taps_and_drags_have_one_commit() {
    let mut rt = runtime();
    gesture(&mut rt, "switch", 0.0);
    assert!(rt.state.switch.on);
    gesture(&mut rt, "switch", -24.0);
    assert!(!rt.state.switch.on);
    gesture(&mut rt, "switch", 22.0);
    assert!(rt.state.switch.on);
}

#[test]
fn dragging_tabs_commits_on_release() {
    let mut rt = runtime();
    gesture(&mut rt, "Home", 172.0);
    assert_eq!(rt.state.tabs.selected, 2);
    gesture(&mut rt, "Search", 0.0);
    assert_eq!(rt.state.tabs.selected, 1);
}

#[test]
fn slider_preserves_grab_offset_clamps_and_cancels() {
    let mut rt = runtime();
    let (x, y) = rt.find("slider").unwrap();
    rt.pointer_down(x - 10.0, y);
    rt.pointer_move(x + 40.0, y);
    rt.frame(0.02);
    assert_eq!(rt.state.slider.value, 0.75);
    rt.cancel_pointer();
    rt.frame(0.02);
    assert_eq!(rt.state.slider.value, 0.5);
    gesture(&mut rt, "slider", 240.0);
    assert_eq!(rt.state.slider.value, 1.0);
}

#[test]
fn a_page_tap_steps_once_and_end_reveals_the_last_dot() {
    let mut rt = runtime();
    gesture(&mut rt, "dot-9", 0.0);
    assert_eq!(rt.state.pages.current(), 6);
    rt.key(KeyEvent {
        key: Key::End,
        mods: Default::default(),
    });
    rt.frame(0.02);
    assert_eq!(rt.state.pages.current(), 11);
    assert!(rt.find("dot-11").is_some());
}

#[test]
fn a_noncontinuous_slider_only_publishes_its_range_value_on_release() {
    let mut rt = runtime();
    rt.state.slider = Slider::with_range(-20.0, 20.0, 0.0);
    rt.state.slider.continuous = false;
    rt.frame(0.02);
    let (x, y) = rt.find("slider").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 140.0, y);
    rt.frame(0.02);
    assert_eq!(rt.state.slider.value, 0.0);
    rt.pointer_up(x + 140.0, y);
    rt.frame(0.02);
    assert_eq!(rt.state.slider.value, 20.0);
}

#[test]
fn a_stepper_without_repeat_still_accepts_single_taps() {
    let mut rt = runtime();
    rt.state.stepper.autorepeat = false;
    gesture(&mut rt, "Increase", 0.0);
    assert_eq!(rt.state.stepper.value, 1.0);
}

#[test]
fn stepper_wraps_both_ways_and_does_not_step_again_on_release() {
    let mut rt = runtime();
    gesture(&mut rt, "Increase", 0.0);
    assert_eq!(rt.state.stepper.value, 1.0);
    gesture(&mut rt, "Decrease", 0.0);
    assert_eq!(rt.state.stepper.value, 5.0);
    let (x, y) = rt.find("Increase").unwrap();
    rt.pointer_down(x, y);
    for _ in 0..70 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.stepper.value, 2.0);
    rt.pointer_up(x, y);
    rt.frame(0.02);
    assert_eq!(rt.state.stepper.value, 2.0);
}
