use rune::{Color, Cx, El, TextStyle, Tx, el, text};
use uiui_rune::controls::{PageControl, Slider, Stepper, ink};
use uiui_rune::effects::wallpaper;
use uiui_rune::symbols::{BRIGHT, DIM, LOUD, QUIET};

pub struct State {
    brightness: Slider,
    volume: Slider,
    quantity: Stepper,
    wrapping: Stepper,
    pages: PageControl,
    windowed: PageControl,
}

impl Default for State {
    fn default() -> Self {
        let mut brightness = Slider::new(0.72);
        brightness.icons = Some((&DIM, &BRIGHT));
        let mut volume = Slider::new(0.65);
        volume.icons = Some((&QUIET, &LOUD));
        volume.tint = Some(Color::srgb(0xff8d28));
        let mut wrapping = Stepper::new(1.0, 5.0, 5.0);
        wrapping.wraps = true;
        Self {
            brightness,
            volume,
            wrapping,
            quantity: Stepper::new(0.0, 10.0, 3.0),
            pages: PageControl::new(6, 2),
            windowed: PageControl::new(12, 5),
        }
    }
}

pub fn poll(state: &mut State, clock: f64, tx: &mut Tx) -> bool {
    state.quantity.poll(clock, tx) | state.wrapping.poll(clock, tx)
}

pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: fn(&mut S) -> &mut State,
    w: f32,
    h: f32,
) -> El {
    let dark = cx.system_dark();
    let ground = Color::srgb(if dark { 0x1c1c1e } else { 0xf2f2f7 });
    let sheet = el().size(w, h);
    let label = |value: String, size, weight| {
        text(value)
            .font(TextStyle::new(size, weight))
            .color(ink(dark))
    };
    match page {
        "Slider" => {
            let percent = (state.brightness.value * 100.0).round();
            let card = el()
                .size(420.0, 152.0)
                .absolute((w - 420.0) / 2.0, (h - 152.0) / 2.0)
                .radius(24.0)
                .backdrop_blur(22.0)
                .fill(ground.alpha(0.66))
                .child(
                    label(format!("DISPLAY BRIGHTNESS · {percent}%"), 13.0, 600.0)
                        .absolute(20.0, 18.0),
                )
                .child(
                    state
                        .brightness
                        .view("brightness", "Brightness", 380.0, dark, move |s: &mut S| {
                            &mut get(s).brightness
                        })
                        .absolute(20.0, 50.0),
                )
                .child(
                    state
                        .volume
                        .view("volume", "Volume", 380.0, dark, move |s: &mut S| {
                            &mut get(s).volume
                        })
                        .absolute(20.0, 98.0),
                );
            sheet
                .child(wallpaper("Waves", w, h, dark))
                .child(
                    el().size(w, h)
                        .absolute(0.0, 0.0)
                        .fill(Color::BLACK.alpha(0.45 * (1.0 - state.brightness.value))),
                )
                .child(card)
        }
        "Stepper" => {
            let card = el()
                .size(380.0, 124.0)
                .absolute((w - 380.0) / 2.0, (h - 124.0) / 2.0)
                .radius(16.0)
                .fill(if dark { ground } else { Color::WHITE })
                .child(
                    label(format!("Quantity: {}", state.quantity.value), 15.0, 600.0)
                        .absolute(20.0, 23.0),
                )
                .child(
                    state
                        .quantity
                        .view("quantity", "Quantity", dark, move |s: &mut S| {
                            &mut get(s).quantity
                        })
                        .absolute(266.0, 18.0),
                )
                .child(
                    label(
                        format!("Wraps (1–5): {}", state.wrapping.value),
                        15.0,
                        400.0,
                    )
                    .absolute(20.0, 79.0),
                )
                .child(
                    state
                        .wrapping
                        .view("wrapping", "Wraps", dark, move |s: &mut S| {
                            &mut get(s).wrapping
                        })
                        .absolute(266.0, 74.0),
                );
            sheet
                .fill(if dark { Color::BLACK } else { ground })
                .child(card)
        }
        "Page Control" => sheet
            .child(wallpaper("MiniPurple", w, h, dark))
            .child(
                state
                    .pages
                    .view("pages", dark, move |s: &mut S| &mut get(s).pages)
                    .absolute((w - state.pages.width()) / 2.0, h / 2.0 - 36.0),
            )
            .child(
                state
                    .windowed
                    .view("windowed", dark, move |s: &mut S| &mut get(s).windowed)
                    .absolute((w - state.windowed.width()) / 2.0, h / 2.0 + 12.0),
            ),
        _ => unreachable!(),
    }
}
