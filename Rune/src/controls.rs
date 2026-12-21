use crate::{glass::lens, symbols::*};
use rune::{Color, El, Icon, Key, Phase, Spring, TextStyle, Tx, el, icon, text};

pub trait Access<S, T>: Fn(&mut S) -> &mut T + Copy + 'static {}
impl<S, T, F: Fn(&mut S) -> &mut T + Copy + 'static> Access<S, T> for F {}

pub fn ink(dark: bool) -> Color {
    if dark { Color::WHITE } else { Color::BLACK }
}

pub fn blue(dark: bool) -> Color {
    Color::srgb(if dark { 0x0091ff } else { 0x0088ff })
}

fn focus(node: El, dark: bool) -> El {
    node.focusable(true).focus_ring(2.0, 3.0, blue(dark))
}

fn thumb(x: f32, y: f32, lifted: bool, dark: bool) -> El {
    let (w, h) = if lifted {
        (58.0, 115.0 / 3.0)
    } else {
        (37.0, 24.0)
    };
    let face = if lifted {
        lens(w, h, h / 2.0, dark, 0.0, 0.015)
    } else {
        el().size(w, h).radius(h / 2.0).fill(Color::WHITE).shadow(
            2.0,
            5.0,
            Color::BLACK.alpha(0.19),
        )
    };
    face.key("thumb")
        .absolute(x - w / 2.0, y - h / 2.0)
        .motion(Spring::new(0.32, 0.12))
}

pub struct Switch {
    pub on: bool,
    pub enabled: bool,
    pub lifted: bool,
    pub(crate) drag: Option<f32>,
}

impl Switch {
    pub fn new(on: bool) -> Self {
        Self {
            on,
            enabled: true,
            lifted: false,
            drag: None,
        }
    }

    pub fn view<S: 'static>(
        &self,
        key: &str,
        label: &str,
        dark: bool,
        get: impl Access<S, Self>,
    ) -> El {
        let t = self.drag.unwrap_or(f32::from(self.on));
        let track = if t >= 0.5 {
            Color::srgb(if dark { 0x30d158 } else { 0x34c759 })
        } else {
            Color::srgb(0x787880).alpha(0.32)
        };
        let node = el()
            .key(key)
            .role("switch")
            .checked(self.on)
            .label(label)
            .size(63.0, 28.0)
            .radius(14.0)
            .fill(track)
            .motion(Spring::new(0.25, 0.0))
            .child(thumb(
                20.5 + 22.0 * t,
                14.0,
                self.lifted || self.drag.is_some(),
                dark,
            ));
        if !self.enabled {
            return node.disabled(true).opacity(0.5);
        }
        focus(node, dark)
            .on_press(move |s: &mut S| {
                let switch = get(s);
                switch.on = !switch.on;
            })
            .on_drag(move |s: &mut S, d, tx| {
                let switch = get(s);
                let offset = d.x - d.start_x;
                let raw = f32::from(switch.on) * 22.0 + offset;
                let clamped = raw.clamp(0.0, 22.0);
                let excess = raw - clamped;
                let t = (clamped + excess * 0.55 / (1.0 + excess.abs() * 0.55 / 12.0)) / 22.0;
                match d.phase {
                    Phase::Down => switch.drag = Some(f32::from(switch.on)),
                    Phase::Move => {
                        switch.drag = Some(t);
                        tx.instant();
                    }
                    Phase::Up => {
                        if !d.cancelled() && offset.abs() >= 4.0 {
                            switch.on = t >= 0.5;
                        }
                        switch.drag = None;
                    }
                }
            })
    }
}

pub struct Slider {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub continuous: bool,
    pub lifted: bool,
    pub icons: Option<(&'static Icon, &'static Icon)>,
    pub tint: Option<Color>,
    pub enabled: bool,
    pub thumbless: bool,
    pub track_tint: Option<Color>,
    drag: Option<f32>,
}

impl Slider {
    pub fn new(value: f32) -> Self {
        Self::with_range(0.0, 1.0, value)
    }

    pub fn with_range(min: f32, max: f32, value: f32) -> Self {
        Self {
            value: value.clamp(min, max),
            min,
            max,
            continuous: true,
            lifted: false,
            icons: None,
            tint: None,
            enabled: true,
            thumbless: false,
            track_tint: None,
            drag: None,
        }
    }

    pub fn view<S: 'static>(
        &self,
        key: &str,
        label: &str,
        width: f32,
        dark: bool,
        get: impl Access<S, Self>,
    ) -> El {
        let tint = self.tint.unwrap_or_else(|| blue(dark));
        let inset = if self.icons.is_some() { 29.0 } else { 0.0 };
        let thumb_width = if self.thumbless { 0.0 } else { 37.0 };
        let width = width.max(2.0 * inset + thumb_width + 1.0);
        let track = width - 2.0 * inset;
        let span = track - thumb_width;
        let min = self.min;
        let max = self.max.max(min);
        let range = max - min;
        let value = self.drag.unwrap_or(self.value).clamp(min, max);
        let t = if range > 0.0 {
            (value - min) / range
        } else {
            0.0
        };
        let excess = self
            .drag
            .map_or(0.0, |x| (x - value) * span / range.max(f32::EPSILON));
        let stretch = excess * 0.55 / (1.0 + excess.abs() * 0.55 / 12.0);
        let center = thumb_width / 2.0 + t * span + stretch;
        let h = if self.thumbless {
            if self.drag.is_some() { 16.8 } else { 7.0 }
        } else {
            6.0
        };
        let bar = |len: f32, color| {
            el().size((len - stretch.min(0.0)).max(0.0), h)
                .radius(h / 2.0)
                .fill(color)
                .absolute(inset + stretch.min(0.0), 17.0 - h / 2.0)
                .motion(Spring::new(0.4, 0.12))
        };
        let mut node = el()
            .size(width, 34.0)
            .key(key)
            .role("slider")
            .label(label)
            .range_value(value.into(), min.into(), max.into())
            .range_step(f64::from(range) * 0.05)
            .child(bar(
                track + stretch.max(0.0),
                self.track_tint
                    .unwrap_or_else(|| ink(dark).alpha(if dark { 0.21 } else { 0.09 })),
            ))
            .child(bar(center, tint).key("fill"));
        if let Some((min, max)) = self.icons {
            node = node
                .child(icon(min, 18.0).color(tint).absolute(0.0, 8.0))
                .child(icon(max, 18.0).color(tint).absolute(width - 18.0, 8.0));
        }
        if !self.thumbless {
            node = node.child(thumb(
                inset + center,
                17.0,
                self.lifted || self.drag.is_some(),
                dark,
            ));
        }
        if !self.enabled || range == 0.0 {
            return node.disabled(true).opacity(0.5);
        }
        focus(node, dark)
            .on_set_value(move |s: &mut S, value, _| get(s).value = (value as f32).clamp(min, max))
            .on_step(move |s: &mut S, n, _| {
                let slider = get(s);
                slider.value = (slider.value + n as f32 * range * 0.05).clamp(min, max);
            })
            .on_step_limit(move |s: &mut S, end, _| get(s).value = if end { max } else { min })
            .on_drag(move |s: &mut S, d, tx| {
                let slider = get(s);
                if d.phase == Phase::Down {
                    d.data = slider.value;
                    let grab = d.x - inset - center;
                    d.set_data_xy([
                        if !slider.thumbless && grab.abs() <= 24.0 {
                            grab
                        } else {
                            0.0
                        },
                        0.0,
                    ]);
                }
                let x = d.x - d.data_xy()[0] - inset - thumb_width / 2.0;
                let raw = min + x * range / span;
                slider.drag = Some(raw);
                if slider.continuous {
                    slider.value = raw.clamp(min, max);
                }
                if d.phase == Phase::Move {
                    tx.instant();
                }
                if d.phase == Phase::Up {
                    slider.drag = None;
                    let projection = d.velocity()[0] * 0.099;
                    if d.cancelled() {
                        slider.value = d.data;
                    } else if projection.abs() >= 10.0 {
                        slider.value = (raw + projection * range / span).clamp(min, max);
                    } else {
                        slider.value = raw.clamp(min, max);
                    }
                }
            })
    }
}

struct Repeat {
    delta: f64,
    deadline: f64,
    count: u32,
}

pub struct Stepper {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub wraps: bool,
    pub enabled: bool,
    pub autorepeat: bool,
    held: Option<Repeat>,
}

impl Stepper {
    pub fn new(min: f64, max: f64, value: f64) -> Self {
        Self {
            min,
            max,
            value: value.clamp(min, max),
            step: 1.0,
            wraps: false,
            enabled: true,
            autorepeat: true,
            held: None,
        }
    }

    fn next(&self, delta: f64) -> f64 {
        let next = self.value + delta * self.step;
        if self.wraps && next > self.max {
            self.min
        } else if self.wraps && next < self.min {
            self.max
        } else {
            next.clamp(self.min, self.max)
        }
    }

    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let Some(repeat) = &self.held else {
            return false;
        };
        if !self.enabled || self.next(repeat.delta) == self.value {
            self.held = None;
            return false;
        }
        if !self.autorepeat {
            return false;
        }
        if clock < repeat.deadline {
            tx.wake_at(repeat.deadline);
            return false;
        }
        self.value = self.next(repeat.delta);
        let delay = match repeat.count {
            0..=3 => 0.5,
            4..=18 => 0.1,
            _ => 0.05,
        };
        self.held = Some(Repeat {
            delta: repeat.delta,
            count: repeat.count + 1,
            deadline: clock + delay,
        });
        tx.wake_at(clock + delay);
        true
    }

    pub fn view<S: 'static>(
        &self,
        key: &str,
        label: &str,
        dark: bool,
        get: impl Access<S, Self>,
    ) -> El {
        let button = |name: &str, symbol: &'static Icon, delta: f64, x: f32| {
            let disabled = !self.enabled || self.next(delta) == self.value;
            let held = self.held.as_ref().is_some_and(|r| r.delta == delta);
            let node = el()
                .size(47.0, 32.0)
                .absolute(x, 0.0)
                .center()
                .key(name)
                .label(format!("{name} {label}"))
                .role("button")
                .radius(16.0)
                .fill(ink(dark).alpha(if held { 0.13 } else { 0.0 }))
                .child(icon(symbol, 17.0).color(ink(dark)));
            if disabled && !held {
                return node.disabled(true).opacity(0.3);
            }
            focus(node, dark)
                .on_drag(move |s: &mut S, d, tx| {
                    let stepper = get(s);
                    match d.phase {
                        Phase::Down => {
                            stepper.held = Some(Repeat {
                                delta,
                                deadline: tx.clock() + 0.5,
                                count: 0,
                            });
                            if stepper.autorepeat {
                                tx.wake_at(tx.clock() + 0.5);
                            }
                        }
                        Phase::Move
                            if !(0.0..=d.w).contains(&d.x) || !(0.0..=d.h).contains(&d.y) =>
                        {
                            stepper.held = None
                        }
                        Phase::Move => {}
                        Phase::Up => {
                            if stepper.held.take().is_some_and(|r| r.count == 0)
                                && !d.cancelled()
                                && (0.0..=d.w).contains(&d.x)
                                && (0.0..=d.h).contains(&d.y)
                            {
                                stepper.value = stepper.next(delta);
                            }
                        }
                    }
                })
                .on_key(move |s: &mut S, e, _| {
                    if e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ") {
                        let stepper = get(s);
                        stepper.value = stepper.next(delta);
                        return true;
                    }
                    false
                })
        };
        el().key(key)
            .size(94.0, 32.0)
            .radius(16.0)
            .fill(Color::srgb(0x787880).alpha(0.13))
            .child(button("Decrease", &MINUS, -1.0, 0.0))
            .child(
                el().absolute(46.65, 4.0)
                    .size(0.7, 24.0)
                    .fill(ink(dark).alpha(0.24)),
            )
            .child(button("Increase", &PLUS, 1.0, 47.0))
    }
}

pub struct PageControl {
    count: usize,
    current: usize,
    pub prominent: bool,
    pub hides_for_single_page: bool,
    pub continuous: bool,
    scrubbing: bool,
}

impl PageControl {
    pub fn new(count: usize, current: usize) -> Self {
        Self {
            count,
            current: current.min(count.saturating_sub(1)),
            prominent: true,
            hides_for_single_page: false,
            continuous: true,
            scrubbing: false,
        }
    }
    pub fn current(&self) -> usize {
        self.current
    }
    pub fn select(&mut self, page: usize) {
        self.current = page.min(self.count.saturating_sub(1));
    }
    pub fn width(&self) -> f32 {
        28.0 + self.count.min(10) as f32 * 17.0 - 9.5
    }
    fn first(&self) -> usize {
        self.current
            .saturating_sub(5)
            .min(self.count.saturating_sub(10))
    }
    pub fn view<S: 'static>(&self, key: &str, dark: bool, get: impl Access<S, Self>) -> El {
        if self.count == 0 || (self.count == 1 && self.hides_for_single_page) {
            return el();
        }
        let w = self.width();
        let mut node = el()
            .key(key)
            .size(w, 24.0)
            .role("slider")
            .label(format!("Page {} of {}", self.current + 1, self.count))
            .range_value((self.current + 1) as f64, 1.0, self.count as f64)
            .range_step(1.0)
            .scale(if self.scrubbing { 1.05 } else { 1.0 })
            .motion(Spring::new(0.25, 0.0));
        if self.prominent || self.scrubbing {
            node = node.child(lens(w, 24.0, 12.0, dark, 0.55, 0.24).absolute(0.0, 0.0));
        }
        let first = self.first();
        let end = (first + 10).min(self.count);
        for i in first..end {
            let small = (first > 0 && i == first) || (end < self.count && i + 1 == end);
            let diameter = if small { 4.0 } else { 7.5 };
            let x = 17.75 + (i - first) as f32 * 17.0;
            let fill = if i == self.current {
                Color::WHITE
            } else {
                ink(dark).alpha(0.25)
            };
            node = node.child(
                el().key(format!("dot-{i}"))
                    .absolute(x - diameter / 2.0, 12.0 - diameter / 2.0)
                    .size(diameter, diameter)
                    .radius(diameter / 2.0)
                    .fill(fill)
                    .motion(Spring::new(0.15, 0.0)),
            );
        }
        focus(node, dark)
            .on_step(move |s: &mut S, n, _| {
                let p = get(s);
                p.select(p.current.saturating_add_signed(n as isize));
            })
            .on_step_limit(move |s: &mut S, end, _| get(s).select(if end { usize::MAX } else { 0 }))
            .on_set_value(move |s: &mut S, value, _| {
                get(s).select((value.round() as usize).saturating_sub(1))
            })
            .on_drag(move |s: &mut S, d, _| {
                let p = get(s);
                let slot = ((d.x - 17.75) / 17.0).round() as isize;
                match d.phase {
                    Phase::Down => {
                        d.data = p.current as f32;
                        d.set_data_xy([p.first() as f32, 0.0]);
                    }
                    Phase::Move if p.continuous && (d.x - d.start_x).abs() >= 4.0 => {
                        p.scrubbing = true;
                        p.select((d.data_xy()[0] as usize).saturating_add_signed(slot));
                    }
                    Phase::Move => {}
                    Phase::Up => {
                        if d.cancelled() {
                            p.select(d.data as usize)
                        } else if p.scrubbing {
                            let vx = d.velocity()[0];
                            if vx.abs() > 800.0 {
                                p.select(if vx > 0.0 { p.count } else { 0 })
                            } else {
                                p.select((d.data_xy()[0] as usize).saturating_add_signed(slot))
                            }
                        } else {
                            let step = (slot - (p.current - p.first()) as isize).signum();
                            p.select(p.current.saturating_add_signed(step));
                        }
                        p.scrubbing = false;
                    }
                }
            })
    }
}

pub struct Tab {
    pub title: &'static str,
    pub symbol: &'static Icon,
    pub enabled: bool,
}

impl Tab {
    pub const fn new(title: &'static str, symbol: &'static Icon) -> Self {
        Self {
            title,
            symbol,
            enabled: true,
        }
    }
}

pub static MAIN_TABS: [Tab; 3] = [
    Tab::new("Home", &HOME),
    Tab::new("Search", &SEARCH),
    Tab::new("Profile", &PROFILE),
];

pub struct TabBar {
    pub items: &'static [Tab],
    pub selected: usize,
    pub lifted: bool,
    pub(crate) tracking: Option<f32>,
}

impl TabBar {
    pub fn new(items: &'static [Tab]) -> Self {
        Self {
            items,
            selected: items.iter().position(|t| t.enabled).unwrap_or(0),
            lifted: false,
            tracking: None,
        }
    }
    pub fn width(&self) -> f32 {
        16.0 + 86.0 * self.items.len() as f32
    }

    pub fn view<S: 'static>(&self, key: &str, dark: bool, get: impl Access<S, Self>) -> El {
        if self.items.is_empty() {
            return el();
        }
        let width = self.width();
        let lifted = self.tracking.is_some() || self.lifted;
        let selected = self.selected.min(self.items.len() - 1);
        let position = self.tracking.unwrap_or(selected as f32);
        let active = position.round() as usize;
        let (w, h) = if lifted { (110.0, 70.0) } else { (94.0, 54.0) };
        let pill = if lifted {
            lens(w, h, h / 2.0, dark, 0.0, 0.035)
        } else {
            el().size(w, h).radius(h / 2.0).fill(ink(dark).alpha(0.065))
        };
        let mut node = el()
            .key(key)
            .role("tablist")
            .size(width, 62.0)
            .child(
                lens(
                    width,
                    62.0,
                    31.0,
                    dark,
                    0.66,
                    if dark { 0.72 } else { 0.58 },
                )
                .absolute(0.0, 0.0),
            )
            .child(
                pill.key("selection")
                    .absolute(51.0 + position * 86.0 - w / 2.0, 31.0 - h / 2.0)
                    .motion(Spring::new(0.4, 0.15)),
            );
        for (i, tab) in self.items.iter().enumerate() {
            let picked = i == active && tab.enabled;
            let tint = if picked { blue(dark) } else { ink(dark) };
            let item = el()
                .key(tab.title)
                .role("tab")
                .label(tab.title)
                .a11y_selected(i == selected)
                .size(86.0, 54.0)
                .absolute(8.0 + 86.0 * i as f32, 4.0)
                .radius(27.0)
                .child(icon(tab.symbol, 25.0).color(tint).absolute(30.5, 7.5))
                .child(
                    el().absolute(0.0, 35.0).size(86.0, 12.0).center().child(
                        text(tab.title)
                            .font(TextStyle::new(10.0, if picked { 600.0 } else { 500.0 }))
                            .color(tint),
                    ),
                )
                .scale(if picked && lifted { 1.18 } else { 1.0 })
                .motion(Spring::new(0.25, 0.1));
            if !tab.enabled {
                node = node.child(item.disabled(true).opacity(0.4));
                continue;
            }
            node = node.child(
                focus(item, dark)
                    .on_press(move |s: &mut S| get(s).selected = i)
                    .on_drag(move |s: &mut S, d, tx| {
                        let bar = get(s);
                        let position = (i as f32 + (d.x - d.start_x) / 86.0)
                            .clamp(0.0, (bar.items.len() - 1) as f32);
                        if d.phase == Phase::Up {
                            let target = position.round() as usize;
                            if !d.cancelled() && bar.items[target].enabled {
                                bar.selected = target;
                            }
                            bar.tracking = None;
                        } else {
                            bar.tracking = Some(position);
                            if d.phase == Phase::Move {
                                tx.instant();
                            }
                        }
                    })
                    .on_key(move |s: &mut S, event, tx| {
                        let bar = get(s);
                        let next = match event.key {
                            Key::Left => (0..i).rev().find(|&j| bar.items[j].enabled),
                            Key::Right => (i + 1..bar.items.len()).find(|&j| bar.items[j].enabled),
                            _ => return false,
                        };
                        if let Some(j) = next {
                            bar.selected = j;
                            tx.focus(bar.items[j].title, true);
                        }
                        true
                    }),
            );
        }
        node
    }
}
