use rune::{Color, Cursor, Cx, Drag, El, Key, Phase, Spring, TextStyle, Tx, col, el, text};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    label: Color,
    blue: Color,
    disabled: Color,
    secondary: Color,
    track: Color,
    thumb: Color,
    band: Color,
}

impl Palette {
    fn new(dark: bool) -> Self {
        let color = |light, night| Color::srgb(if dark { night } else { light });
        Self {
            dark,
            label: color(0, 0xffffff),
            blue: color(0x0088ff, 0x0091ff),
            disabled: color(0x868686, 0x8c8c8c).alpha(if dark { 0.35 } else { 0.45 }),
            secondary: Color::srgb(0x787880).alpha(if dark { 0.32 } else { 0.16 }),
            track: Color::srgb(0x767680).alpha(if dark { 0.24 } else { 0.12 }),
            thumb: if dark {
                Color::srgb(0xebebf5).alpha(0.3)
            } else {
                Color::WHITE
            },
            band: color(0x747480, 0x767680).alpha(if dark { 0.18 } else { 0.08 }),
        }
    }
}

fn label(value: &str, size: f32, weight: f32, color: Color) -> El {
    text(value.to_owned())
        .font(TextStyle::new(size, weight))
        .color(color)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonStyle {
    Custom,
    System,
    #[default]
    Plain,
    Gray,
    Tinted,
    Filled,
}

#[derive(Clone, Debug)]
pub struct Button<'a> {
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub style: ButtonStyle,
    pub disabled: bool,
    pub selected: Option<bool>,
    pub corner_radius: f32,
    pub title_padding: f32,
    pub tint: Option<Color>,
}

impl Default for Button<'_> {
    fn default() -> Self {
        Self {
            title: "",
            subtitle: None,
            style: ButtonStyle::Plain,
            disabled: false,
            selected: None,
            corner_radius: 6.,
            title_padding: 0.,
            tint: None,
        }
    }
}

impl<'a> Button<'a> {
    pub fn new(title: &'a str, style: ButtonStyle) -> Self {
        Self {
            title,
            style,
            ..Self::default()
        }
    }

    pub fn build_with_highlighted_title<S: 'static>(
        mut self,
        cx: &Cx<S>,
        title: &'a str,
        highlighted: &bool,
        get: impl Fn(&mut S) -> &mut bool + 'static,
        action: impl Fn(&mut S) + 'static,
    ) -> El {
        if self.disabled {
            return self.build(cx, action);
        }
        if *highlighted {
            self.title = title
        }
        self.build(cx, action)
            .on_drag(move |s: &mut S, d: &mut Drag, tx| {
                *get(s) =
                    d.phase != Phase::Up && (0. ..d.w).contains(&d.x) && (0. ..d.h).contains(&d.y);
                tx.instant();
            })
    }

    pub fn build<S: 'static>(self, cx: &Cx<S>, action: impl Fn(&mut S) + 'static) -> El {
        use ButtonStyle::*;
        let p = Palette::new(cx.system_dark());
        let tint = self.tint.unwrap_or(p.blue);
        let mut fg = match self.style {
            Gray | Custom => p.label,
            Filled => Color::WHITE,
            _ => tint,
        };
        let mut bg = match self.style {
            Gray => p.secondary,
            Tinted => tint.alpha(if p.dark { 0.25 } else { 0.18 }),
            Filled => tint,
            _ => Color::TRANSPARENT,
        };
        if self.disabled {
            fg = match self.style {
                Custom => fg,
                System => p.disabled,
                _ => Color::srgb(if p.dark { 0xebebf5 } else { 0x3c3c43 }).alpha(76. / 255.),
            };
            if matches!(self.style, Gray | Tinted | Filled) {
                bg = p.secondary.alpha(p.secondary.a * 0.75);
            }
        }
        let font_size = match self.style {
            Custom => 18.,
            System => 15.,
            _ => 17.,
        };
        let mut button = col()
            .center()
            .radius(self.corner_radius)
            .fill(bg)
            .role("button")
            .label(self.title)
            .disabled(self.disabled)
            .child(label(self.title, font_size, 400., fg));
        if let Some(subtitle) = self.subtitle {
            button = button
                .gap(self.title_padding)
                .description(subtitle)
                .child(label(subtitle, 13., 400., fg));
        }
        if let Some(selected) = self.selected {
            button = button.checked(selected);
        }
        if self.disabled {
            return button;
        }
        let pressed_fg = match self.style {
            Custom => fg,
            System => fg.alpha(if p.dark { 0.4 } else { 0.2 }),
            Plain if p.dark => fg.mix(Color::WHITE, 0.2),
            Tinted if p.dark => fg.mix(Color::WHITE, 0.1),
            Gray if p.dark => fg,
            _ => fg.alpha(0.75),
        };
        let pressed_bg = match self.style {
            Tinted => bg.alpha(bg.a * if p.dark { 0.7 } else { 0.65 }),
            Gray if p.dark => bg.mix(Color::WHITE, 0.05),
            Filled if p.dark => bg.mix(Color::WHITE, 0.2),
            _ => bg.alpha(bg.a * 0.75),
        };
        button
            .focusable(true)
            .focus_ring(2., 2., p.blue)
            .cursor(Cursor::Pointer)
            .press_fill(pressed_bg)
            .press_color(pressed_fg)
            .on_press(move |s: &mut S| action(s))
    }
}

#[derive(Clone, Debug, Default)]
pub struct SegmentState {
    pub selected: Option<usize>,
    tracking: Option<Tracking>,
    deadlines: Vec<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Tracking {
    highlighted: usize,
    dragged_center: Option<f32>,
}

impl SegmentState {
    pub fn new(selected: usize) -> Self {
        Self {
            selected: Some(selected),
            ..Self::default()
        }
    }

    pub fn expire(&mut self, clock: f64) -> bool {
        let count = self.deadlines.len();
        self.deadlines.retain(|&deadline| deadline > clock);
        count != self.deadlines.len() && self.selected.take().is_some()
    }

    fn select(&mut self, index: usize) -> bool {
        self.selected.replace(index) != Some(index)
    }

    fn drag(&mut self, frames: &[Frame], start: usize, d: &Drag) -> Option<usize> {
        let frame = frames[start];
        let x = frame.x + d.x;
        let end = frames.last()?;
        match d.phase {
            Phase::Down => {
                self.tracking = Some(Tracking {
                    highlighted: start,
                    dragged_center: (self.selected == Some(start)).then(|| frame.center()),
                });
            }
            Phase::Move => {
                let tracking = self.tracking.as_mut()?;
                let target = frames
                    .iter()
                    .position(|f| x < f.x + f.width)
                    .unwrap_or(frames.len() - 1);
                if frames[target].disabled {
                    self.tracking = None;
                    return None;
                }
                if tracking.dragged_center.is_some() {
                    let center = frame.center() + d.dx;
                    let anchor = center.clamp(frames[0].center(), end.center());
                    let excess = center - anchor;
                    tracking.dragged_center =
                        Some(anchor + excess * 0.55 / (1. + excess.abs() * 0.55 / 12.));
                }
                tracking.highlighted = target;
            }
            Phase::Up => {
                let t = self.tracking.take()?;
                let inside = (-70. ..d.h + 70.).contains(&d.y)
                    && (-70. ..end.x + end.width + 70.).contains(&x);
                if !d.cancelled()
                    && (t.dragged_center.is_some() || inside)
                    && self.select(t.highlighted)
                {
                    return Some(t.highlighted);
                }
            }
        }
        None
    }
}

pub struct Segment<'a> {
    pub title: &'a str,
    pub image: Option<El>,
    pub disabled: bool,
    pub content_width: Option<f32>,
}

impl<'a> Segment<'a> {
    pub fn title(title: &'a str) -> Self {
        Self {
            title,
            image: None,
            disabled: false,
            content_width: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    x: f32,
    width: f32,
    disabled: bool,
}

impl Frame {
    fn center(self) -> f32 {
        self.x + self.width * 0.5
    }
}

pub struct SegmentedControl<'a> {
    pub key: &'a str,
    pub segments: Vec<Segment<'a>>,
    pub momentary: bool,
    pub width: f32,
}

impl<'a> SegmentedControl<'a> {
    pub fn titles(key: &'a str, width: f32, titles: &[&'a str]) -> Self {
        Self {
            key,
            width,
            momentary: false,
            segments: titles.iter().map(|t| Segment::title(t)).collect(),
        }
    }

    fn frames(&self) -> Vec<Frame> {
        let natural = |seg: &Segment<'_>| seg.content_width.map_or(1., |w| (w + 18.).max(32.));
        let total: f32 = self.segments.iter().map(natural).sum();
        let mut x = 0.;
        let mut carry = 0.;
        self.segments
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let ideal = self.width * natural(s) / total;
                let target = ideal + carry;
                let width = if i + 1 == self.segments.len() {
                    target.ceil()
                } else {
                    target.floor()
                };
                carry = if s.content_width.is_none() {
                    ideal - width
                } else {
                    0.
                };
                let frame = Frame {
                    x,
                    width,
                    disabled: s.disabled,
                };
                x += width;
                frame
            })
            .collect()
    }

    pub fn build<S: 'static>(
        self,
        cx: &Cx<S>,
        state: &SegmentState,
        get: impl Fn(&mut S) -> &mut SegmentState + Copy + 'static,
        changed: impl Fn(&mut S, usize) + Copy + 'static,
    ) -> El {
        let p = Palette::new(cx.system_dark());
        let frames: std::rc::Rc<[_]> = self.frames().into();
        let mut root = el()
            .key(self.key.to_owned())
            .size(self.width, 32.)
            .fill(p.track)
            .radius(16.)
            .focus_group();
        let drag = state.tracking.filter(|t| t.dragged_center.is_some());
        let active = drag.map(|d| d.highlighted).or(state.selected);
        if let Some(i) = active
            && let Some(frame) = frames.get(i)
        {
            let center = drag
                .and_then(|d| d.dragged_center)
                .unwrap_or_else(|| frame.center());
            let lifted = drag.is_some();
            let width = (frame.width + if lifted { 20. } else { -4. }).max(0.);
            let height = if lifted { 44. } else { 28. };
            let indicator = if lifted {
                crate::glass::lens(width, height, height / 2., p.dark, 0., 0.08)
            } else {
                el().size(width, height)
                    .radius(height / 2.)
                    .fill(p.thumb)
                    .shadow(2., 5., Color::BLACK.alpha(0.14))
            };
            let key = if self.momentary {
                format!("{}-flash-{i}", self.key)
            } else {
                format!("{}-lens", self.key)
            };
            root = root.child(
                indicator
                    .key(key)
                    .absolute(center - width / 2., 16. - height / 2.)
                    .motion(Spring::new(0.4, 0.15))
                    .a11y_hidden(),
            );
        }
        for (i, s) in self.segments.into_iter().enumerate() {
            let frame = frames[i];
            let selected = active == Some(i);
            let dim = state.tracking.is_some_and(|t| t.highlighted == i) && !selected;
            let ink = if s.disabled { p.disabled } else { p.label };
            let content = s
                .image
                .unwrap_or_else(|| label(s.title, 13., if selected { 500. } else { 400. }, ink));
            let mut item = el()
                .key(format!("{}-{i}", self.key))
                .absolute(frame.x, 0.)
                .size(frame.width, 32.)
                .center()
                .radius(16.)
                .role("segment")
                .label(s.title)
                .checked(selected)
                .disabled(s.disabled)
                .child(content.opacity(if dim {
                    if p.dark { 0.4 } else { 0.2 }
                } else {
                    1.
                }));
            if !s.disabled {
                item = item
                    .focusable(true)
                    .focus_ring(2., 1., p.blue)
                    .cursor(Cursor::Pointer);
                if !selected {
                    item = item.hover(p.label.alpha(0.045))
                }
                if self.momentary {
                    item = item
                        .press_on_down()
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            let deadline = tx.clock() + 0.2;
                            let state = get(s);
                            state.deadlines.push(deadline);
                            tx.wake_at(deadline);
                            if state.select(i) {
                                changed(s, i)
                            }
                        });
                } else {
                    let frames = frames.clone();
                    item = item
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            if tx.press_point().is_none() && get(s).select(i) {
                                changed(s, i)
                            }
                        })
                        .on_drag(move |s: &mut S, d: &mut Drag, _| {
                            if let Some(index) = get(s).drag(&frames, i, d) {
                                changed(s, index);
                            }
                        });
                }
            }
            root = root.child(item);
        }
        root
    }
}

#[derive(Clone, Debug, Default)]
pub struct Wheel {
    position: Option<f32>,
    snap_at: Option<f64>,
}

impl Wheel {
    fn current(&self, selected: usize) -> f32 {
        self.position.unwrap_or(selected as f32)
    }

    fn move_to(&mut self, position: f32, tx: &mut Tx) {
        let deadline = tx.clock() + 0.1;
        self.position = Some(position);
        self.snap_at = Some(deadline);
        tx.wake_at(deadline);
    }

    pub fn settle(&mut self, clock: f64) -> Option<usize> {
        if self.snap_at.is_some_and(|t| clock >= t) {
            self.snap_at = None;
            self.position.take().map(|p| p.round() as usize)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PickerColumn<'a> {
    pub label: &'a str,
    pub rows: usize,
    pub selected: usize,
    pub width: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct PickerView<'a> {
    pub key: &'a str,
    pub width: f32,
    pub height: f32,
    pub row_height: f32,
    pub columns: &'a [PickerColumn<'a>],
}

#[derive(Clone, Copy, Debug)]
struct Cylinder {
    radius: f32,
    angle: f32,
    step: f32,
    height: f32,
}

impl Cylinder {
    fn new(height: f32, step: f32) -> Self {
        let length = height + 75.;
        Self {
            radius: length * 1.05 / PI,
            angle: TAU / (2. * length / step).ceil(),
            height,
            step,
        }
    }

    fn project(self, distance: f32) -> (f32, f32, f32) {
        if distance.abs() <= 0.5 {
            return (distance * self.step, 1., 1.);
        }
        let angle = (distance * self.angle).clamp(-FRAC_PI_2, FRAC_PI_2);
        let factor = 1. / (1. + self.radius * (1. - angle.cos()) / 900.);
        (
            self.radius * angle.sin() * factor,
            factor,
            (angle.cos() * factor).max(0.001),
        )
    }

    fn tapped(self, position: f32, y: f32, last: usize) -> usize {
        let reach = FRAC_PI_2 / self.angle;
        let lo = ((position - reach).ceil() as usize).min(last);
        let hi = ((position + reach).floor() as usize).min(last);
        let dy = y - self.height / 2.;
        let distance = |index: usize| {
            let (center, _, scale) = self.project(index as f32 - position);
            ((dy - center).abs() - scale * self.step / 2.).max(0.)
        };
        (lo..=hi)
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .unwrap_or(lo)
    }

    fn opacity(self, offset: f32) -> f32 {
        let t = ((self.height / 2. - offset.abs() - 10.) / (self.height - 20.).max(1.) * 5.)
            .clamp(0., 2.);
        0.447
            * if t < 1. {
                t * 0.71
            } else {
                0.71 + (t - 1.) * 0.09
            }
    }
}

impl PickerView<'_> {
    fn frames(&self) -> Vec<Frame> {
        let count = self.columns.len() as f32;
        let gaps = (count - 1.).max(0.) * 5.;
        let auto = ((self.width - 18. - gaps) / count.max(1.)).floor().max(0.);
        let total = self
            .columns
            .iter()
            .map(|c| c.width.unwrap_or(auto))
            .sum::<f32>()
            + gaps;
        let mut x = if self.columns.iter().any(|c| c.width.is_some()) {
            ((self.width - total) / 2.).ceil().max(0.)
        } else {
            9.
        };
        self.columns
            .iter()
            .map(|c| {
                let width = c.width.unwrap_or(auto).floor().max(0.);
                let f = Frame {
                    x,
                    width,
                    disabled: c.rows == 0,
                };
                x += width + 5.;
                f
            })
            .collect()
    }

    fn render_column(
        &self,
        i: usize,
        frame: Frame,
        position: f32,
        render: impl Fn(usize, bool) -> El,
    ) -> El {
        let h = self.height;
        let step = self.row_height;
        let cylinder = Cylinder::new(h, step);
        let center_x = frame.center() - self.width / 2.;
        let bias = if frame.width > (self.width / 3.).ceil() {
            -center_x / 10.
        } else {
            0.
        };
        let extent = FRAC_PI_2 / cylinder.angle + 3.;
        let first = (position - extent).ceil() as usize;
        let stop = ((position + extent).ceil() as usize).min(self.columns[i].rows);
        let band = (step + 2.).min(h);
        let edges = [0., (h - band) / 2., (h + band) / 2., h];
        let mut column = el()
            .absolute(frame.x, 0.)
            .size(frame.width, h)
            .a11y_hidden();
        for region in 0..3 {
            let center = region == 1;
            let top = edges[region];
            let mut clip = el()
                .absolute(0., top)
                .size(frame.width, edges[region + 1] - top)
                .clip_rounded(0.);
            for index in first..stop {
                let delta = index as f32 - position;
                if (region == 0 && delta > 3.) || (region == 2 && delta < -3.) {
                    continue;
                }
                let (x, y, sx, sy, alpha) = if center {
                    (0., delta * step, 1., 1., 1.)
                } else {
                    let (y, sx, sy) = cylinder.project(delta);
                    let alpha = if delta.abs() * cylinder.angle > FRAC_PI_2 {
                        0.
                    } else {
                        cylinder.opacity(y)
                    };
                    ((center_x + bias) * sx - center_x, y, sx, sy, alpha)
                };
                let row_width = (frame.width - 2. * x.abs()).max(0.);
                let scale = sy.sqrt().max(0.45);
                clip = clip.child(
                    el().key(format!("{}-{i}-{region}-{index}", self.key))
                        .absolute(x.abs() + x, (h - step) / 2. - top + y)
                        .size(row_width, step)
                        .center()
                        .opacity(alpha)
                        .scale(scale)
                        .scale_xy(sx / scale, sy / scale)
                        .motion(Spring::new(0.28, 0.))
                        .child(render(index, center)),
                );
            }
            column = column.child(clip);
        }
        column
    }

    pub fn build<S: 'static>(
        self,
        cx: &Cx<S>,
        wheels: &[Wheel],
        get: impl Fn(&mut S, usize) -> &mut Wheel + Copy + 'static,
        title: impl Fn(usize, usize) -> String,
        render: impl Fn(usize, usize, bool) -> El,
        changed: impl Fn(&mut S, usize, usize) + Copy + 'static,
    ) -> El {
        let p = Palette::new(cx.system_dark());
        let step = self.row_height;
        let h = self.height;
        let mut root = el()
            .key(self.key.to_owned())
            .size(self.width, h)
            .clip_rounded(0.);
        if self.columns.is_empty() || step <= 0. || h <= 0. {
            return root;
        }
        let frames = self.frames();
        let cylinder = Cylinder::new(h, step);
        let reduced = cx.is_reduced_motion();
        for (i, column) in self.columns.iter().enumerate() {
            let frame = frames[i];
            if frame.disabled {
                continue;
            }
            let last = column.rows - 1;
            let selected = column.selected.min(last);
            let position = wheels
                .get(i)
                .map_or(selected as f32, |w| w.current(selected));
            root = root.child(self.render_column(i, frame, position, |r, c| render(i, r, c)));
            let left = if i == 0 { 0. } else { frame.x - 2.5 };
            let right = if i + 1 == frames.len() {
                self.width
            } else {
                frame.x + frame.width + 2.5
            };
            let choose = move |s: &mut S, value: f32| {
                *get(s, i) = Wheel::default();
                let row = value.round().clamp(0., last as f32) as usize;
                if row != selected {
                    changed(s, i, row)
                }
            };
            let hit = el()
                .key(format!("{}-wheel-{i}", self.key))
                .absolute(left, 0.)
                .size((right - left).max(0.), h)
                .focusable(true)
                .focus_ring(2., -2., p.blue)
                .role("slider")
                .label(column.label)
                .range_value(selected as f64, 0., last as f64)
                .range_step(1.)
                .a11y_value(title(i, selected))
                .on_step(move |s: &mut S, steps, _| choose(s, selected as f32 + steps as f32))
                .on_set_value(move |s: &mut S, v, _| choose(s, v as f32))
                .on_key(move |s: &mut S, event, _| {
                    let value = match event.key {
                        Key::Up => selected as f32 - 1.,
                        Key::Down => selected as f32 + 1.,
                        Key::Home => 0.,
                        Key::End => last as f32,
                        _ => return false,
                    };
                    choose(s, value);
                    true
                })
                .on_drag(move |s: &mut S, d: &mut Drag, _| {
                    let wheel = get(s, i);
                    match d.phase {
                        Phase::Down => {
                            d.data = wheel.current(selected);
                            wheel.snap_at = None;
                        }
                        Phase::Move => {
                            let value = d.data - d.dy / step;
                            let bounded = value.clamp(0., last as f32);
                            let excess = value - bounded;
                            wheel.position = Some(
                                bounded + excess * 0.55 / (1. + excess.abs() * step * 0.55 / h),
                            );
                        }
                        Phase::Up => {
                            let value = if d.cancelled() {
                                selected as f32
                            } else if d.dy.abs() < 3. {
                                cylinder.tapped(d.data, d.y, last) as f32
                            } else {
                                let momentum = if reduced {
                                    0.
                                } else {
                                    (-d.velocity()[1] * 0.13 / step).clamp(-3., 3.)
                                };
                                d.data - d.dy / step + momentum
                            };
                            choose(s, value);
                        }
                    }
                })
                .on_wheel(move |s: &mut S, e, tx| {
                    if e.cancelled {
                        *get(s, i) = Wheel::default();
                        return true;
                    }
                    if e.phase == rune::GesturePhase::Ended
                        && let Some(current) = get(s, i).position
                    {
                        tx.animated();
                        choose(s, current - e.dy / step);
                        return true;
                    }
                    if e.dy == 0. && e.ticks.is_none() {
                        return true;
                    }
                    let wheel = get(s, i);
                    let ticks = e.ticks.unwrap_or(e.dy.signum());
                    if e.precise && !e.notch && e.ticks.is_none() {
                        let value = (wheel.current(selected) - e.dy / step).clamp(0., last as f32);
                        wheel.move_to(value, tx);
                    } else {
                        tx.animated();
                        choose(s, selected as f32 - ticks);
                    }
                    true
                });
            root = root.child(hit);
        }
        let band = (step + 2.).min(h);
        root.child(
            el().absolute(9., (h - band) / 2.)
                .size((self.width - 18.).max(0.), band)
                .radius(band / 2.)
                .fill(p.band)
                .a11y_hidden(),
        )
    }
}

#[derive(Clone, Debug)]
pub struct State {
    selected: bool,
    custom_pressed: bool,
    controls: [SegmentState; 4],
    columns: SegmentState,
    styles: SegmentState,
    rows: [[usize; 4]; 4],
    wheels: [Wheel; 4],
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: false,
            custom_pressed: false,
            controls: [
                SegmentState::new(1),
                SegmentState::new(0),
                SegmentState::new(0),
                SegmentState::default(),
            ],
            columns: SegmentState::new(1),
            styles: SegmentState::new(0),
            rows: [[2, 0, 0, 0], [12, 30, 0, 0], [10, 23, 6, 0], [1, 9, 8, 4]],
            wheels: Default::default(),
        }
    }
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl State {
    fn count(&self) -> usize {
        self.columns.selected.unwrap_or(1) + 1
    }

    fn days_in_month(&self) -> usize {
        let [month, _, year, _] = self.rows[2];
        match month {
            1 if (2020 + year).is_multiple_of(4) => 29,
            1 => 28,
            3 | 5 | 8 | 10 => 30,
            _ => 31,
        }
    }

    fn clamp_day(&mut self) {
        self.rows[2][1] = self.rows[2][1].min(self.days_in_month() - 1);
        self.wheels[1] = Wheel::default();
    }

    fn choose(&mut self, component: usize, row: usize) {
        let count = self.count();
        self.rows[count - 1][component] = row;
        if count == 3 && component != 1 {
            self.clamp_day()
        }
    }

    fn title(&self, i: usize, row: usize) -> String {
        match (self.count(), i) {
            (1, _) => DAYS[row].to_owned(),
            (2, _) => format!("{row:02}"),
            (3, 0) => MONTHS[row].to_owned(),
            (3, 1) => (row + 1).to_string(),
            (3, 2) => (row + 2020).to_string(),
            _ => row.to_string(),
        }
    }

    fn readout(&self) -> String {
        let count = self.count();
        let selected = self.rows[count - 1];
        let title = |i: usize| self.title(i, selected[i]);
        match count {
            1 => title(0),
            2 => format!("{}:{}", title(0), title(1)),
            3 => format!("{} {}, {}", title(0), title(1), title(2)),
            _ => format!("{}{}{}{}", title(0), title(1), title(2), title(3)),
        }
    }

    fn picker_columns(&self) -> Vec<PickerColumn<'static>> {
        let count = self.count();
        (0..count)
            .map(|i| {
                let (label, rows) = match count {
                    1 => ("Weekday", 7),
                    2 => [("Hour", 24), ("Minute", 60)][i],
                    3 => [("Month", 12), ("Day", self.days_in_month()), ("Year", 20)][i],
                    _ => (
                        ["First digit", "Second digit", "Third digit", "Fourth digit"][i],
                        10,
                    ),
                };
                PickerColumn {
                    label,
                    rows,
                    selected: self.rows[count - 1][i],
                    width: (count == 3).then(|| [90., 54., 84.][i]),
                }
            })
            .collect()
    }
}

pub fn poll(state: &mut State, clock: f64, _tx: &mut Tx) -> bool {
    let mut changed = state.controls[3].expire(clock);
    for i in 0..state.count() {
        if let Some(row) = state.wheels[i].settle(clock) {
            state.choose(i, row);
            changed = true;
        }
    }
    changed
}

fn buttons<S: 'static>(
    mut root: El,
    state: &State,
    cx: &Cx<S>,
    get: fn(&mut S) -> &mut State,
) -> El {
    use ButtonStyle::*;
    let custom = Button::new("Custom", Custom)
        .build_with_highlighted_title(
            cx,
            "Pressed",
            &state.custom_pressed,
            move |s| &mut get(s).custom_pressed,
            |_| {},
        )
        .key("button-custom")
        .absolute(40., 40.)
        .size(170., 48.);
    root = root.child(custom).child(
        Button::new("System action", System)
            .build(cx, |_| {})
            .key("button-system")
            .absolute(240., 40.)
            .size(180., 48.),
    );
    for (i, (title, style)) in [
        ("Plain", Plain),
        ("Gray", Gray),
        ("Tinted", Tinted),
        ("Filled", Filled),
    ]
    .into_iter()
    .enumerate()
    {
        let b = Button {
            title,
            style,
            subtitle: Some("Configuration"),
            title_padding: 3.,
            corner_radius: 10.,
            ..Button::default()
        };
        root = root.child(
            b.build(cx, |_| {})
                .key(format!("button-{title}"))
                .absolute(40. + 250. * (i % 2) as f32, 125. + 95. * (i / 2) as f32)
                .size(210., 66.),
        );
    }
    let toggle = Button {
        title: if state.selected { "Selected" } else { "Select" },
        style: if state.selected { Filled } else { Tinted },
        selected: Some(state.selected),
        ..Button::default()
    }
    .build(cx, move |s| {
        let state = get(s);
        state.selected = !state.selected;
    });
    let disabled = Button {
        disabled: true,
        ..Button::new("Disabled", Filled)
    };
    root.child(
        toggle
            .key("button-toggle")
            .absolute(40., 325.)
            .size(210., 48.),
    )
    .child(
        disabled
            .build(cx, |_| {})
            .key("button-disabled")
            .absolute(290., 325.)
            .size(210., 48.),
    )
}

fn sample_icon(kind: usize, width: f32, ink: Color) -> El {
    let mut icon = el().size(width, 18.).a11y_hidden();
    match kind {
        0 => {
            for y in [2., 7.5, 13.] {
                icon = icon.child(el().size(width - 2., 3.).absolute(1., y).fill(ink));
            }
        }
        1 => {
            for x in [1., width / 2. + 1.] {
                for y in [2., 10.] {
                    icon = icon.child(el().size(width / 2. - 2., 6.).absolute(x, y).fill(ink));
                }
            }
        }
        _ => {
            icon = icon.child(
                el().absolute(width / 2. - 7., 2.)
                    .size(14., 14.)
                    .radius(7.)
                    .fill(ink),
            )
        }
    }
    icon
}

fn segments<S: 'static>(
    mut root: El,
    state: &State,
    cx: &Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let p = Palette::new(cx.system_dark());
    let w = (width - 64.).clamp(0., 440.);
    let x = (width - w) / 2.;
    let top = ((height - 328.) / 2.).max(24.);
    for (row, color) in [0xbdd4fa, 0xccebd9, 0xf2d6c2, 0xdeccf2]
        .into_iter()
        .enumerate()
    {
        let y = top + row as f32 * 88.;
        let segments = (0..3)
            .map(|i| {
                let kind = if row == 1 && i == 2 { 0 } else { i };
                let width = if row == 1 { [18., 30., 54.][i] } else { 18. };
                let disabled = row == 2 && i == 1;
                let ink = if disabled { p.disabled } else { p.label };
                Segment {
                    title: if row == 1 && i == 2 {
                        "Wide list"
                    } else {
                        ["List", "Grid", "Circle"][kind]
                    },
                    image: Some(sample_icon(kind, width, ink)),
                    disabled,
                    content_width: (row == 1).then_some(width),
                }
            })
            .collect();
        let control = SegmentedControl {
            key: &format!("segments-{row}"),
            width: w,
            segments,
            momentary: row == 3,
        }
        .build(
            cx,
            &state.controls[row],
            move |s| &mut get(s).controls[row],
            |_, _| {},
        );
        root = root
            .child(
                el().absolute(x - 12., y)
                    .size(w + 24., 64.)
                    .radius(18.)
                    .fill(Color::srgb(color)),
            )
            .child(control.absolute(x, y + 16.));
    }
    root
}

fn picker<S: 'static>(
    root: El,
    state: &State,
    cx: &Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let p = Palette::new(cx.system_dark());
    let w = width.clamp(0., 320.);
    let h = (height - 124.).clamp(0., 216.);
    let x = (width - w) / 2.;
    let y = ((height - h - 124.) / 2.).max(0.);
    let reset = move |s: &mut S, _| get(s).wheels = Default::default();
    let columns = SegmentedControl::titles(
        "picker-columns",
        w,
        &["1 column", "2 columns", "3 columns", "4 columns"],
    )
    .build(cx, &state.columns, move |s| &mut get(s).columns, reset);
    let styles = SegmentedControl::titles("picker-styles", w, &["Titles", "Attributed", "Views"])
        .build(cx, &state.styles, move |s| &mut get(s).styles, reset);
    let style = state.styles.selected.unwrap_or_default();
    let step = if style == 2 {
        40.
    } else if h < 216. {
        24.
    } else {
        32.
    };
    let key = format!("picker-{}-{style}", state.count());
    let picker = PickerView {
        key: &key,
        width: w,
        height: h,
        row_height: step,
        columns: &state.picker_columns(),
    }
    .build(
        cx,
        &state.wheels,
        move |s, i| &mut get(s).wheels[i],
        |i, r| state.title(i, r),
        |i, r, center| {
            let title = state.title(i, r);
            if style == 2 {
                return el()
                    .h(28.)
                    .px(9.)
                    .center()
                    .fill(p.secondary)
                    .radius(7.)
                    .child(label(&title, 17., 600., p.label));
            }
            let color = if style == 1 {
                Color::srgb(if p.dark { 0x6d7cff } else { 0x6155f5 })
            } else {
                p.label
            };
            label(&title, if center { 23.5 } else { 21. }, 400., color)
        },
        move |s, i, r| get(s).choose(i, r),
    );
    root.child(columns.absolute(x, y))
        .child(styles.absolute(x, y + 40.))
        .child(
            el().key("picker-readout")
                .absolute(x, y + 80.)
                .size(w, 36.)
                .center()
                .child(label(&state.readout(), 22., 400., p.label)),
        )
        .child(picker.absolute(x, y + 124.))
}

pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let bg = if cx.system_dark() {
        Color::BLACK
    } else if page == "Picker View" {
        Color::WHITE
    } else {
        Color::srgb(0xf2f2f7)
    };
    let root = el().size(width, height).clip_rounded(0.).fill(bg);
    match page {
        "Button" => buttons(root, state, cx, get),
        "Segmented Control" => segments(root, state, cx, get, width, height),
        "Picker View" => picker(root, state, cx, get, width, height),
        _ => el(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, GesturePhase, KeyEvent, Runtime, WheelEvent};

    fn runtime(page: &'static str) -> Runtime<(&'static str, State)> {
        let mut rt = Runtime::new(
            (page, State::default()),
            |s, cx| preview(s.0, &s.1, cx, |s| &mut s.1, 880., 636.),
            (880., 636.),
            Env::new(false, 2.),
        );
        rt.poll = Some(|s, now, tx| poll(&mut s.1, now, tx));
        rt.frame(0.);
        rt
    }

    fn click(rt: &mut Runtime<(&'static str, State)>, key: &str) {
        let (x, y) = rt.find(key).expect("control is rendered");
        rt.pointer_down(x, y);
        rt.frame(0.01);
        rt.pointer_up(x, y);
        rt.frame(0.01);
    }

    #[test]
    fn button_toggles_on_release_inside_only() {
        let mut rt = runtime("Button");
        let (x, y) = rt.find("button-toggle").unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.01);
        assert!(!rt.state.1.selected);
        rt.pointer_up(x + 240., y);
        rt.frame(0.01);
        assert!(!rt.state.1.selected);
        click(&mut rt, "button-toggle");
        assert!(rt.state.1.selected);
        click(&mut rt, "button-toggle");
        assert!(!rt.state.1.selected);
    }

    #[test]
    fn disabled_button_never_invokes_action() {
        let mut rt = Runtime::new(
            false,
            |_, cx| {
                Button {
                    disabled: true,
                    ..Button::new("Disabled", ButtonStyle::Filled)
                }
                .build(cx, |pressed| *pressed = true)
                .size(200., 48.)
            },
            (200., 48.),
            Env::new(false, 1.),
        );
        rt.frame(0.);
        rt.pointer_down(75., 24.);
        rt.pointer_up(75., 24.);
        rt.frame(0.01);
        assert!(!rt.state);
        assert!(rt.accessibility_json().to_string().contains("disabled"));
    }

    #[test]
    fn unphased_precise_input_settles_on_idle() {
        let mut rt = runtime("Picker View");
        let (x, y) = rt.find("picker-2-0-wheel-0").unwrap();
        for _ in 0..3 {
            rt.wheel_event(WheelEvent::new(0., -6.).at(x, y).precise(true));
            rt.frame(0.04);
        }
        assert_eq!(rt.state.1.readout(), "12:30");
        rt.frame(0.11);
        assert_eq!(rt.state.1.readout(), "13:30");
        assert!(rt.state.1.wheels[0].position.is_none());
    }

    #[test]
    fn disabled_segment_ignores_input_and_momentary_selects_on_down() {
        let mut rt = runtime("Segmented Control");
        click(&mut rt, "segments-2-1");
        assert_eq!(rt.state.1.controls[2].selected, Some(0));
        click(&mut rt, "segments-2-2");
        assert_eq!(rt.state.1.controls[2].selected, Some(2));
        let (x, y) = rt.find("segments-3-1").unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.01);
        assert_eq!(rt.state.1.controls[3].selected, Some(1));
        rt.frame(0.1);
        assert_eq!(rt.state.1.controls[3].selected, Some(1));
        rt.frame(0.12);
        assert_eq!(rt.state.1.controls[3].selected, None);
    }

    #[test]
    fn segmented_thumb_tracks_the_pointer_and_commits_on_release() {
        let mut rt = runtime("Segmented Control");
        let (x, y) = rt.find("segments-1-0").unwrap();
        let (end, _) = rt.find("segments-1-2").unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.01);
        rt.pointer_move(end, y);
        rt.frame(0.02);
        assert_eq!(rt.state.1.controls[1].selected, Some(0));
        assert_eq!(rt.state.1.controls[1].tracking.unwrap().highlighted, 2);
        rt.pointer_up(end, y);
        rt.frame(0.02);
        assert_eq!(rt.state.1.controls[1].selected, Some(2));
        assert!(rt.state.1.controls[1].tracking.is_none());
    }

    #[test]
    fn wheel_tap_and_keyboard_change_only_one_column() {
        let mut rt = runtime("Picker View");
        let (x, y) = rt.find("picker-2-0-wheel-0").unwrap();
        rt.pointer_down(x, y + 32.);
        rt.pointer_up(x, y + 32.);
        rt.frame(0.01);
        assert_eq!(rt.state.1.readout(), "13:30");
        rt.key(KeyEvent::from(Key::Up));
        rt.frame(0.01);
        assert_eq!(rt.state.1.readout(), "12:30");
        rt.key(KeyEvent::from(Key::End));
        rt.frame(0.01);
        assert_eq!(rt.state.1.readout(), "23:30");
    }

    #[test]
    fn precise_wheel_snaps_after_idle_and_mouse_notch_advances_one() {
        let mut rt = runtime("Picker View");
        let (x, y) = rt.find("picker-2-0-wheel-1").unwrap();
        rt.wheel_event(
            WheelEvent::new(0., -24.)
                .at(x, y)
                .precise(true)
                .phase(GesturePhase::Began),
        );
        rt.frame(0.01);
        assert_eq!(rt.state.1.readout(), "12:30");
        assert_eq!(rt.state.1.wheels[1].position, Some(30.75));
        rt.wheel_event(
            WheelEvent::new(0., 0.)
                .at(x, y)
                .precise(true)
                .phase(GesturePhase::Ended),
        );
        rt.frame(0.12);
        assert_eq!(rt.state.1.readout(), "12:31");
        rt.frame(0.5);
        rt.wheel_event(
            WheelEvent::new(0., 40.)
                .at(x, y)
                .notch(true)
                .ticks(Some(1.)),
        );
        rt.frame(0.02);
        assert_eq!(rt.state.1.readout(), "12:30");
    }

    #[test]
    fn wheel_drag_tracks_in_points_before_snapping() {
        let mut rt = runtime("Picker View");
        let (x, y) = rt.find("picker-2-0-wheel-0").unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.01);
        rt.pointer_move(x, y - 52.);
        rt.frame(0.02);
        assert_eq!(rt.state.1.wheels[0].position, Some(13.625));
        assert_eq!(rt.state.1.readout(), "12:30");
        rt.frame(0.3);
        rt.pointer_up(x, y - 52.);
        rt.frame(0.02);
        assert_eq!(rt.state.1.readout(), "14:30");
        assert_eq!(rt.state.1.wheels[0].position, None);
    }

    #[test]
    fn custom_press_reverts_on_exit_and_release() {
        let mut rt = runtime("Button");
        let (x, y) = rt.find("button-custom").unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.01);
        assert!(rt.state.1.custom_pressed);
        rt.pointer_move(x + 200., y);
        rt.frame(0.01);
        assert!(!rt.state.1.custom_pressed);
        rt.pointer_move(x, y);
        rt.frame(0.01);
        assert!(rt.state.1.custom_pressed);
        rt.pointer_up(x, y);
        rt.frame(0.01);
        assert!(!rt.state.1.custom_pressed);
    }

    #[test]
    fn changing_configuration_keeps_each_set_of_rows() {
        let mut rt = runtime("Picker View");
        assert_eq!(rt.state.1.readout(), "12:30");
        for (i, value) in ["Wednesday", "12:30", "Nov 24, 2026", "1984"]
            .iter()
            .enumerate()
        {
            click(&mut rt, &format!("picker-columns-{i}"));
            assert_eq!(&rt.state.1.readout(), value);
        }
        click(&mut rt, "picker-styles-2");
        assert_eq!(rt.state.1.readout(), "1984");
        assert_eq!(rt.state.1.styles.selected, Some(2));
    }

    #[test]
    fn date_clamps_day_after_changing_month_and_year() {
        let mut state = State::default();
        state.columns.selected = Some(2);
        state.rows[2] = [1, 30, 4, 0];
        state.clamp_day();
        assert_eq!(state.readout(), "Feb 29, 2024");
        state.rows[2][2] = 5;
        state.clamp_day();
        assert_eq!(state.readout(), "Feb 28, 2025");
    }
}
