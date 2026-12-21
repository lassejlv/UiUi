use std::{collections::BTreeSet, sync::OnceLock};

use rune::{
    Color, Cx, El, Icon, IntoTextStr, Key, Live, Pixels, PopupItem, PopupMenu, ScrollSnapAlign,
    ScrollSnapStop, ScrollSnapType, ScrollSpec, Span, SurfaceFit, TextStyle, col, el, icon, rich,
    row, text,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct View {
    pub background: Color,
    pub radius: f32,
    pub clips_to_bounds: bool,
}

impl View {
    pub fn build(self, width: f32, height: f32) -> El {
        let bounds = el()
            .size(width, height)
            .fill(self.background)
            .radius(self.radius);
        if self.clips_to_bounds {
            bounds.clip_rounded(self.radius)
        } else {
            bounds
        }
    }
}

pub struct ImageView<'a> {
    pub pixels: &'a Pixels,
    pub gravity: SurfaceFit,
    pub radius: f32,
}

impl ImageView<'_> {
    pub fn build(&self, width: f32, height: f32) -> El {
        el().size(width, height)
            .radius(self.radius)
            .continuous_corners()
            .clip_rounded(self.radius)
            .role("img")
            .child(
                el().size(width, height)
                    .pixels_fit(self.pixels, self.gravity),
            )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineBreak {
    Clip,
    WordWrap,
    TruncateTail,
}

#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub font: TextStyle,
    pub color: Color,
    pub line_break: LineBreak,
}

impl Text {
    pub fn build(self, value: impl IntoTextStr) -> El {
        self.style(text(value))
    }

    pub fn attributed(self, value: impl IntoTextStr, runs: Vec<Span>) -> El {
        self.style(rich(value, runs))
    }

    fn style(self, label: El) -> El {
        let label = label.font(self.font).color(self.color);
        match self.line_break {
            LineBreak::Clip => label.clip_soft(0.),
            LineBreak::WordWrap => label.wrap(),
            LineBreak::TruncateTail => label.truncate(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum ScrollView {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

impl ScrollView {
    pub fn build(self, key: impl Into<String>, width: f32, height: f32, content: El) -> El {
        let viewport = col()
            .key(key.into())
            .size(width, height)
            .scroll_mouse_drag(true);
        match self {
            Self::Vertical => viewport.scroll(ScrollSpec::default()),
            Self::Horizontal => viewport.scroll_x(),
            Self::Both => viewport.scroll_xy(),
        }
        .child(content)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Carousel {
    pub width: f32,
    pub height: f32,
    pub page_width: f32,
    pub spacing: f32,
    pub scales_off_center: bool,
}

#[derive(Debug, Default)]
pub struct PagePosition {
    pub page: usize,
    fraction: f32,
}

impl Carousel {
    fn scale(self, position: f32, index: usize) -> f32 {
        if !self.scales_off_center {
            return 1.;
        }
        let distance = (index as f32 - position).abs() * (self.page_width + self.spacing);
        (1. - 0.25 * distance / self.width.max(1.)).max(0.86)
    }

    pub fn build<S: 'static>(
        self,
        key: &'static str,
        position: &PagePosition,
        get: impl Fn(&mut S) -> &mut PagePosition + Copy + 'static,
        pages: impl IntoIterator<Item = El>,
    ) -> El {
        let step = (self.page_width + self.spacing).max(1.);
        let mut scales = Vec::new();
        let strip = row()
            .h(self.height)
            .gap(self.spacing)
            .px(((self.width - self.page_width) * 0.5).max(0.))
            .children(pages.into_iter().enumerate().map(|(index, page)| {
                let target = Live::new(self.scale(position.fraction, index));
                let card = page
                    .w(self.page_width)
                    .live_scale(&target)
                    .scroll_snap_align(ScrollSnapAlign::Center)
                    .scroll_snap_stop(ScrollSnapStop::Always);
                scales.push(target);
                card
            }));
        let last = scales.len().saturating_sub(1);
        ScrollView::Horizontal
            .build(key, self.width, self.height, strip)
            .scroll_snap_type(ScrollSnapType::x_mandatory())
            .focusable(true)
            .focus_ring(2., -2., Color::srgb(0x0088ff))
            .on_key(move |s: &mut S, event, tx| {
                let current = get(s).page;
                let next = match event.key {
                    Key::Left => current.saturating_sub(1),
                    Key::Right => (current + 1).min(last),
                    Key::Home => 0,
                    Key::End => last,
                    _ => return false,
                };
                tx.scroll_to(key, next as f32 * step, 0.);
                true
            })
            .on_scroll_offset_state(move |s: &mut S, report, tx| {
                let position = get(s);
                position.fraction = report.offset[0] / step;
                position.page = (position.fraction.round() as usize).min(last);
                if self.scales_off_center {
                    for (index, scale) in scales.iter().enumerate() {
                        scale.snap(self.scale(position.fraction, index));
                    }
                }
                tx.live_only();
            })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CollectionView {
    pub width: f32,
    pub height: f32,
}

impl CollectionView {
    pub fn build(self, key: impl Into<String>, sections: impl IntoIterator<Item = El>) -> El {
        ScrollView::Vertical
            .build(
                key,
                self.width,
                self.height,
                col().w(self.width).children(sections),
            )
            .role("list")
    }

    pub fn section(self, header: El, body: El) -> El {
        col().w(self.width).child(header.sticky_top(0.)).child(body)
    }

    pub fn cell<S: 'static>(
        key: impl Into<String>,
        label: impl Into<String>,
        selected: bool,
        tint: Color,
        content: El,
        on_select: impl Fn(&mut S) + 'static,
    ) -> El {
        content
            .key(key.into())
            .label(label)
            .role("checkbox")
            .checked(selected)
            .focusable(true)
            .focus_ring(2., -2., tint)
            .on_press(on_select)
            .child(
                el().absolute(0., 0.)
                    .w_full()
                    .h_full()
                    .fill(tint.alpha(if selected { 0.28 } else { 0. })),
            )
    }

    pub fn grid<T>(
        self,
        columns: usize,
        inset: f32,
        gap: f32,
        items: impl IntoIterator<Item = T>,
        mut cell: impl FnMut(T, f32) -> El,
    ) -> El {
        let columns = columns.max(1);
        let side = ((self.width - 2. * inset + gap) / columns as f32 - gap).max(0.);
        let mut grid = col().w(self.width).px(inset).gap(gap);
        let mut ids = items.into_iter().peekable();
        while ids.peek().is_some() {
            grid = grid.child(
                row().gap(gap).children(
                    ids.by_ref()
                        .take(columns)
                        .map(|id| cell(id, side).size(side, side)),
                ),
            );
        }
        grid
    }
}

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    ink: Color,
    secondary_ink: Color,
    background: Color,
    secondary: Color,
    tertiary: Color,
    grouped: Color,
    card: Color,
    blue: Color,
}

impl Palette {
    fn new(dark: bool) -> Self {
        let color = |light, night| Color::srgb(if dark { night } else { light });
        Self {
            dark,
            ink: color(0x000000, 0xffffff),
            secondary_ink: color(0x3c3c43, 0xebebf5).alpha(0.6),
            background: color(0xffffff, 0x000000),
            secondary: color(0xf2f2f7, 0x1c1c1e),
            tertiary: color(0xffffff, 0x2c2c2e),
            grouped: color(0xf2f2f7, 0x000000),
            card: color(0xffffff, 0x1c1c1e),
            blue: color(0x0088ff, 0x0091ff),
        }
    }

    fn label(self, title: impl IntoTextStr, weight: f32) -> El {
        text(title)
            .color(self.ink)
            .font(TextStyle::new(17., weight).lh(22.))
    }
}

const WALLPAPER_TITLES: [&str; 4] = ["iPadOS Waves", "Circles Blue", "Circles Pink", "iPad mini"];

static IMAGES: [OnceLock<Pixels>; 8] = [const { OnceLock::new() }; 8];

pub fn load_wallpapers(dir: &std::path::Path) {
    let names = [
        "ipados17_waves",
        "circles_blue",
        "circles_pink",
        "mini_purple",
    ];
    for (index, slot) in IMAGES.iter().enumerate() {
        let theme = if index < 4 { "light" } else { "dark" };
        let path = dir.join(format!("{}_{theme}.jpg", names[index % 4]));
        if let Ok(bytes) = std::fs::read(&path) {
            match rune::raster_rgba_contain(&bytes, 2048, 2048, rune::image::ImageLimits::new()) {
                Ok((w, h, rgba)) => {
                    slot.get_or_init(|| Pixels::from_rgba(w, h, rgba));
                }
                Err(e) => eprintln!("{}: {e}", path.display()),
            }
        }
    }
}

fn artwork(index: usize, dark: bool) -> &'static Pixels {
    let index = index % WALLPAPER_TITLES.len();
    IMAGES[index + if dark { 4 } else { 0 }].get_or_init(|| {
        let stops = match (index, dark) {
            (0, false) => [0x063565, 0x0a829b, 0x55d8bd, 0xf0f9ce, 0xf9b36a, 0xef635b],
            (0, true) => [0x081733, 0x0e385c, 0x126382, 0x56ccb3, 0xf2936e, 0x8d344e],
            (1, false) => [0x142373, 0x2755c7, 0x368fef, 0x7adcff, 0xbfe6ff, 0xf2f8ff],
            (1, true) => [0x03082c, 0x0e1658, 0x253d9c, 0x235dde, 0x2ca8e3, 0x94dfff],
            (2, false) => [0x922d79, 0xd64688, 0xff6894, 0xffadc2, 0xffddda, 0xfff7dc],
            (2, true) => [0x230924, 0x530e48, 0x862669, 0xd03b74, 0xff7498, 0xffcbb2],
            (_, false) => [0x240841, 0x50206b, 0x8b43a3, 0xb475da, 0xe3b8ff, 0xffedff],
            (_, true) => [0x10051d, 0x2e1049, 0x563078, 0x8d45c4, 0xcb77e3, 0xefbcff],
        };
        const N: usize = 512;
        let ramp: Vec<_> = (0..=1024)
            .map(|step| {
                let value = step as f32 * 5. / 1024.;
                let lo = (value as usize).min(4);
                let channel = |shift| {
                    let component = |idx: usize| ((stops[idx] >> shift) & 255) as f32;
                    let a = component(lo);
                    (a + (component(lo + 1) - a) * (value - lo as f32)).round() as u8
                };
                [channel(16), channel(8), channel(0), 255]
            })
            .collect();
        let blend = |a: f32, b: f32, edge: f32| {
            let t = (0.5 + 80. * edge).clamp(0., 1.);
            a + (b - a) * t * t * (3. - 2. * t)
        };
        let mut rgba = Vec::with_capacity(4 * N * N);
        for j in 0..N {
            let y = j as f32 / N as f32;
            for i in 0..N {
                let x = i as f32 / N as f32;
                let shade = match index {
                    0 => {
                        let near = y - 0.51 + 0.13 * (x * 5.8 + 0.3).sin();
                        let far = y - 0.45 + 0.09 * (x * 6.1 - 1.1).sin();
                        let sky = 4.9 - 2.0 * x + far * 3.;
                        let middle = blend(sky, 3.6 - far * 9., far);
                        blend(middle, 2.7 - near * 10., near)
                    }
                    1 | 2 => {
                        let left = (x - 0.15).hypot(y - 0.28);
                        let right = (x - 0.83).hypot(y - 0.78);
                        let back = blend(4.9 - 3.2 * x, 4.5 - 8.8 * right, 0.5 - right);
                        blend(back, 0.4 + 9.7 * left, 0.44 - left)
                    }
                    _ => {
                        let angle = 8. * (x + y * 0.36);
                        let ribbon = (y - 0.5 - 0.26 * angle.sin()).abs();
                        blend(0.3 + 2.8 * (1. - ribbon), 0.4 + 26. * ribbon, 0.17 - ribbon)
                    }
                }
                .clamp(0., 5.);
                rgba.extend_from_slice(&ramp[(shade * (1024. / 5.)) as usize]);
            }
        }
        Pixels::from_rgba(N as u32, N as u32, rgba)
    })
}

pub fn wallpaper(index: usize, dark: bool, width: f32, height: f32) -> El {
    ImageView {
        pixels: artwork(index, dark),
        gravity: SurfaceFit::Fill,
        radius: 0.,
    }
    .build(width, height)
    .label(WALLPAPER_TITLES[index % 4])
}

fn foundation(images: bool, palette: Palette, width: f32, height: f32) -> El {
    let mut root = el().size(width, height).fill(palette.secondary);
    for (index, gravity) in [SurfaceFit::Stretch, SurfaceFit::Fit, SurfaceFit::Fill]
        .into_iter()
        .enumerate()
    {
        let sample = if images {
            let fill = if palette.dark {
                Color::srgb(0x767680).alpha(0.24)
            } else {
                Color::srgb(0x767680).alpha(0.12)
            };
            ImageView {
                pixels: artwork(3, palette.dark),
                gravity,
                radius: 12.,
            }
            .build(160., 120.)
            .fill(fill)
            .label(format!("iPad mini, {gravity:?}"))
        } else {
            View {
                background: Color::srgb_u8(
                    (255. * (0.25 + 0.15 * index as f32)).round() as u8,
                    102,
                    179,
                ),
                radius: index as f32 * 18.,
                clips_to_bounds: index != 0,
            }
            .build(160., 120.)
            .child(
                el().size(80., 80.)
                    .absolute(80., 60.)
                    .fill(Color::srgb(0xffb34d).alpha(0.8)),
            )
        };
        root = root.child(
            sample
                .key(format!("sample-{index}"))
                .absolute(40. + 195. * index as f32, 100.),
        );
    }
    root
}

fn text_samples(p: Palette, width: f32, height: f32, scale: f32) -> El {
    let card_w = ((width - 36.) * 0.5).max(1.);
    let card_h = ((height - 48.) / 3.).max(1.);
    let text_w = (card_w - 28.).max(1.);
    let top = 20. + 13. * scale;
    let caption = Text {
        font: TextStyle::new(11. * scale, 700.).lh(13. * scale),
        color: p.secondary_ink,
        line_break: LineBreak::Clip,
    };
    let body = Text {
        font: TextStyle::new(17. * scale, 400.).lh(22. * scale),
        color: p.ink,
        line_break: LineBreak::WordWrap,
    };
    let headings = [
        "MULTILINGUAL & EMOJI",
        "STYLED RUNS",
        "BIDIRECTIONAL TEXT",
        "WORD WRAPPING",
        "TAIL TRUNCATION",
        "TYPOGRAPHIC BASELINE",
    ];
    let mut root = el().size(width, height).fill(p.grouped);
    for (index, heading) in headings.into_iter().enumerate() {
        let mut card = View {
            background: p.card,
            radius: 12.,
            clips_to_bounds: true,
        }
        .build(card_w, card_h)
        .key(format!("text-card-{index}"))
        .absolute(
            12. + (index % 2) as f32 * (card_w + 12.),
            12. + (index / 2) as f32 * (card_h + 12.),
        )
        .child(caption.build(heading).w(text_w).absolute(14., 12.));
        let label = match index {
            0 => body.build("Hello 世界 · 日本語\n👩‍💻 🌍 👨‍👩‍👧‍👦"),
            1 => body.attributed(
                "One layout. Bold blue.\nMixed sizes.",
                vec![
                    Span::new(12, 22).weight(700.).color(p.blue),
                    Span::new(23, 35).size(28. * scale),
                ],
            ),
            2 => body.build("مرحبا بالعالم\nשלום עולם · 123"),
            3 => {
                body.build("Native text layout wraps these words as you resize the gallery window.")
            }
            4 => Text {
                line_break: LineBreak::TruncateTail,
                ..body
            }
            .build("A single long line ends with a native ellipsis when space runs out."),
            _ => {
                let value = "Ag 世界 baseline";
                let runs = vec![
                    Span::new(0, 3).size(28. * scale),
                    Span::new("Ag 世界 ".len(), value.len())
                        .weight(700.)
                        .color(p.blue),
                ];
                let baseline = rune::text::measure_line_metrics_styled(
                    value,
                    &runs,
                    body.font,
                    Some(text_w),
                    Default::default(),
                );
                if let Some(line) = baseline.first() {
                    card = card.child(
                        el().key("baseline")
                            .absolute(14., top + line.baseline)
                            .size(text_w, 0.5)
                            .fill(p.blue.alpha(0.45)),
                    );
                }
                body.attributed(value, runs)
            }
        };
        root = root.child(
            card.child(
                label
                    .key(format!("text-body-{index}"))
                    .w(text_w)
                    .max_h((card_h - top - 12.).max(1.))
                    .absolute(14., top)
                    .selectable(true),
            ),
        );
    }
    root
}

#[derive(Debug)]
pub struct State {
    pub pager: PagePosition,
    pub selected: BTreeSet<usize>,
    messages: BTreeSet<usize>,
    revealed: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pager: PagePosition::default(),
            selected: BTreeSet::new(),
            messages: (300..304).collect(),
            revealed: None,
        }
    }
}

impl State {
    fn toggle(&mut self, id: usize) {
        if !self.selected.insert(id) {
            self.selected.remove(&id);
        }
    }

    fn delete(&mut self, id: usize, multiple: bool) {
        if multiple && self.selected.contains(&id) {
            if self.selected.is_subset(&self.messages) {
                self.messages.retain(|item| !self.selected.contains(item));
                self.selected.clear();
            }
        } else {
            self.messages.remove(&id);
            self.selected.remove(&id);
        }
        self.revealed = self.revealed.filter(|id| self.messages.contains(id));
    }
}

type Get<S> = fn(&mut S) -> &mut State;

fn banner(index: usize, featured: bool, dark: bool, width: f32) -> (El, String) {
    let (name, height, radius, pad, badge_h, size) = if featured {
        ("Featured", 150., 16., 12., 34., 19.)
    } else {
        ("Page", 142., 14., 16., 32., 17.)
    };
    let title = format!("{name} {} · {}", index + 1, WALLPAPER_TITLES[index % 4]);
    let mut badge = row()
        .absolute(pad, pad)
        .h(badge_h)
        .px(12.)
        .center_y()
        .radius(badge_h * 0.5)
        .continuous_corners()
        .fill(Color::BLACK.alpha(0.36))
        .child(
            text(title.clone())
                .font(TextStyle::new(size, 700.))
                .color(Color::WHITE),
        );
    if !featured {
        badge = badge.w(260.);
    }
    let card = el()
        .size(width, height)
        .radius(radius)
        .continuous_corners()
        .clip_rounded(radius)
        .child(wallpaper(index, dark, width, height).a11y_hidden())
        .child(badge);
    (card, title)
}

fn scroll_demo<S: 'static>(state: &State, get: Get<S>, p: Palette, width: f32, height: f32) -> El {
    let w = (width - 32.).max(0.);
    let h = (height - 32.).max(0.);
    let pager_w = (w - 24.).max(1.);
    let carousel = Carousel {
        width: pager_w,
        height: 146.,
        page_width: pager_w - 8.,
        spacing: 8.,
        scales_off_center: false,
    };
    let pages = (0..3).map(|index| {
        let (card, title) = banner(index, false, p.dark, carousel.page_width);
        card.key(format!("page-{index}")).label(title).role("img")
    });
    let strip = carousel
        .build(
            "scroll-pages",
            &state.pager,
            move |s: &mut S| &mut get(s).pager,
            pages,
        )
        .label("Wallpapers")
        .absolute(12., 12.);
    let content = el()
        .size(w, 174. + 18. * 80.)
        .child(strip)
        .children((1..=18).map(|i| {
            let title = format!("Scroll item {i}");
            row()
                .key(format!("scroll-item-{i}"))
                .role("listitem")
                .size((w - 32.).max(0.), 68.)
                .absolute(16., 174. + (i - 1) as f32 * 80.)
                .fill(p.tertiary)
                .radius(10.)
                .child(p.label(title, 400.).absolute(18., 21.))
        }));
    el().size(width, height).child(
        ScrollView::Vertical
            .build("scroll-view", w, h, content)
            .absolute(16., 16.)
            .fill(p.secondary)
            .radius(16.)
            .clip_rounded(16.)
            .role("list")
            .label("Scroll View")
            .always_bounce(true),
    )
}

fn messages<S: 'static>(state: &State, get: Get<S>, p: Palette, width: f32) -> El {
    static TRASH: Icon = Icon::svg(
        "lunicons-trash",
        r#"<svg width="24" height="24" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 6H20"/>
  <path d="M9 6V5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v1"/>
  <path d="M6 6v11a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V6"/>
</svg>"#,
    );
    let width = (width - 32.).max(1.);
    let rows = state.messages.iter().map(|&id| {
        let title = format!("Message {}", id - 299);
        let h = if id == 303 { 86. } else { 48. };
        let mut content = col()
            .size(width, h)
            .fill(p.card)
            .child(p.label(title.clone(), 400.).absolute(16., 12.));
        if id == 303 {
            content = content.child(
                text("Draft saved locally.\nLast edited yesterday.")
                    .font(TextStyle::new(15., 400.).lh(20.))
                    .color(p.secondary_ink)
                    .wrap()
                    .absolute(16., 35.),
            );
        }
        if Some(&id) != state.messages.last() {
            content = content.child(
                el().absolute(16., h - 0.5)
                    .size((width - 16.).max(0.), 0.5)
                    .fill(p.ink.alpha(0.2)),
            );
        }
        let selectable = CollectionView::cell(
            format!("cell-{id}"),
            title.clone(),
            state.selected.contains(&id),
            p.blue,
            content,
            move |s: &mut S| get(s).toggle(id),
        )
        .scroll_snap_align(ScrollSnapAlign::Start)
        .on_secondary_press(move |s: &mut S, point, tx| {
            let state = get(s);
            if state.selected.contains(&id) && !state.selected.is_subset(&state.messages) {
                return;
            }
            let menu = PopupMenu::new().item(PopupItem::new("delete", "Delete").destructive(true));
            tx.popup_menu(menu, point, move |s: &mut S, picked, _| {
                if picked == Some("delete") {
                    get(s).delete(id, true);
                }
            });
        });
        let mut action = col()
            .size(84., h)
            .key(format!("delete-{id}"))
            .role("button")
            .label(format!("Delete {title}"))
            .center()
            .fill(Color::srgb(0xff383c))
            .focusable(true)
            .focus_ring(2., -3., Color::WHITE)
            .scroll_snap_align(ScrollSnapAlign::End)
            .on_press(move |s: &mut S| get(s).delete(id, false));
        if id != 300 {
            action = action.child(icon(&TRASH, 22.).color(Color::WHITE).a11y_hidden());
        }
        if id != 301 {
            action = action.child(
                text("Delete")
                    .font(TextStyle::new(if id == 300 { 16. } else { 12. }, 500.))
                    .color(Color::WHITE),
            );
        }
        let strip = row().size(width + 84., h).child(selectable).child(action);
        let viewport = ScrollView::Horizontal
            .build(format!("message-{id}"), width, h, strip)
            .scroll_snap_type(ScrollSnapType::x_mandatory())
            .on_scroll_offset_state(move |s: &mut S, pos, tx| {
                let state = get(s);
                if pos.offset[0] > 1. && pos.source == rune::ScrollSource::Direct {
                    if let Some(previous) = state.revealed.replace(id)
                        && previous != id
                    {
                        tx.scroll_to(format!("message-{previous}"), 0., 0.);
                    }
                } else if pos.offset[0] <= 1. && state.revealed == Some(id) {
                    state.revealed = None;
                }
                tx.live_only();
            });
        viewport.on_any_press(move |s: &mut S, _, point, tx| {
            if get(s).revealed == Some(id)
                && (point.x < 0. || point.y < 0. || point.x > point.w || point.y > point.h)
            {
                tx.scroll_to(format!("message-{id}"), 0., 0.);
            }
            tx.live_only();
        })
    });
    col()
        .w_full()
        .px(16.)
        .pb(24.)
        .child(col().w(width).radius(12.).clip_rounded(12.).children(rows))
}

fn collection_demo<S: 'static>(
    state: &State,
    get: Get<S>,
    p: Palette,
    width: f32,
    height: f32,
) -> El {
    let collection = CollectionView { width, height };
    let header = |key, title: &'static str, inset: f32| {
        row()
            .key(key)
            .role("heading")
            .size(width, 42.)
            .fill(p.background.alpha(0.92))
            .child(p.label(title, 700.).absolute(inset + 4., 10.))
    };
    let cell = |id, title: String, content| {
        CollectionView::cell(
            format!("cell-{id}"),
            title,
            state.selected.contains(&id),
            p.blue,
            content,
            move |s: &mut S| get(s).toggle(id),
        )
    };
    let carousel = Carousel {
        width,
        height: 150.,
        page_width: width * 0.8,
        spacing: 12.,
        scales_off_center: true,
    };
    let banners = (0..8).map(|id| {
        let (card, title) = banner(id, true, p.dark, carousel.page_width);
        cell(id, title, card)
    });
    let featured = collection.section(
        header("featured-header", "Featured (group paging, centered)", 16.),
        col().w(width).pt(8.).pb(16.).child(
            carousel
                .build(
                    "featured-pages",
                    &state.pager,
                    move |s: &mut S| &mut get(s).pager,
                    banners,
                )
                .label("Featured"),
        ),
    );
    let item = |id, title: String, color| {
        let card = el()
            .fill(color)
            .radius(16.)
            .continuous_corners()
            .clip_rounded(16.)
            .child(p.label(title.clone(), 700.).absolute(14., 15.));
        cell(id, title, card)
    };
    let columns = if width > 600. { 4 } else { 3 };
    let grid = collection.grid(columns, 24., 8., 100..124, |id, _| {
        let hue = (id % 12) as f32 / 12.;
        let color = Color::srgb_u8(
            ((0.35 + 0.5 * hue) * 255.).round() as u8,
            140,
            ((0.95 - 0.5 * hue) * 255.).round() as u8,
        );
        item(id, (id - 99).to_string(), color)
    });
    let grid = collection.section(
        header("grid-header", "Grid (pinned header, background)", 20.),
        col()
            .w(width)
            .pt(12.)
            .pb(24.)
            .child(
                el().pin(Some(8.), Some(0.), Some(8.), Some(8.))
                    .fill(p.secondary)
                    .radius(18.),
            )
            .child(grid),
    );
    let list = collection.section(
        header("list-header", "List", 16.),
        col()
            .w(width)
            .pt(8.)
            .px(16.)
            .pb(24.)
            .gap(8.)
            .children((200..220).map(|id| {
                item(id, format!("Row {}", id - 199), p.tertiary).size((width - 32.).max(1.), 56.)
            })),
    );
    collection
        .build(
            "collection-view",
            [featured, grid, list, messages(state, get, p, width)],
        )
        .label("Collection View")
        .fill(p.background)
}

pub fn preview<S: 'static>(
    page: &str,
    state: &State,
    cx: &mut Cx<S>,
    get: fn(&mut S) -> &mut State,
    width: f32,
    height: f32,
) -> El {
    let p = Palette::new(cx.system_dark());
    match page {
        "Collection View" => collection_demo(state, get, p, width, height),
        "Scroll View" => scroll_demo(state, get, p, width, height),
        "Text" => text_samples(p, width, height, cx.system_text_scale()),
        "Image View" | "View" => foundation(page == "Image View", p, width, height),
        _ => el(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn gallery(page: &'static str) -> Runtime<(&'static str, State)> {
        let mut rt = Runtime::new(
            (page, State::default()),
            |(page, state), cx| preview(page, state, cx, |s| &mut s.1, 880., 636.),
            (880., 636.),
            Env::new(false, 2.),
        );
        rt.frame(0.);
        rt
    }

    fn settle<S: 'static>(rt: &mut Runtime<S>) {
        for _ in 0..60 {
            rt.frame(1. / 60.);
        }
    }

    fn press<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    #[test]
    fn collection_toggles_independent_items() {
        let mut rt = gallery("Collection View");
        for key in ["cell-100", "cell-101", "cell-100"] {
            press(&mut rt, key);
        }
        assert!(!rt.state.1.selected.contains(&100));
        assert!(rt.state.1.selected.contains(&101));
    }

    #[test]
    fn scroll_view_pages_by_drag_without_moving_rows() {
        let mut rt = gallery("Scroll View");
        let before = rt.find("scroll-item-1");
        rt.pointer_down(740., 104.);
        rt.pointer_move(180., 104.);
        rt.pointer_up(180., 104.);
        settle(&mut rt);
        assert_eq!(rt.state.1.pager.page, 1);
        assert_eq!(before, rt.find("scroll-item-1"));
        let (x, _) = rt.find("page-1").unwrap();
        assert!((x - 440.).abs() < 1.);
        rt.wheel(430., 125., -240.);
        settle(&mut rt);
        assert_eq!(before, rt.find("scroll-item-4"));
    }

    #[test]
    fn featured_drag_snaps_without_selecting_and_grid_header_pins() {
        let mut rt = gallery("Collection View");
        rt.pointer_down(700., 130.);
        rt.pointer_move(120., 130.);
        rt.pointer_up(120., 130.);
        settle(&mut rt);
        assert!(rt.state.1.selected.is_empty());
        assert_eq!(rt.state.1.pager.page, 1);
        assert!((rt.find("cell-1").unwrap().0 - 440.).abs() < 1.);
        press(&mut rt, "cell-1");
        assert!(rt.state.1.selected.contains(&1));
        rt.wheel(400., 340., -460.);
        settle(&mut rt);
        assert_eq!(rt.find("grid-header").unwrap().1, 21.);
    }

    #[test]
    fn message_swipe_reveals_delete_and_removes_only_that_row() {
        let mut rt = gallery("Collection View");
        rt.wheel(400., 340., -4000.);
        settle(&mut rt);
        let (x, y) = rt.find("cell-300").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x - 95., y);
        rt.pointer_up(x - 95., y);
        settle(&mut rt);
        assert!(rt.find("delete-300").unwrap().0 < 864.);
        press(&mut rt, "delete-300");
        settle(&mut rt);
        assert!(rt.find("cell-300").is_none());
        assert!(rt.find("cell-301").is_some());
    }

    #[test]
    fn context_action_deletes_selected_messages_together() {
        let mut rt = gallery("Collection View");
        rt.wheel(400., 340., -4000.);
        settle(&mut rt);
        press(&mut rt, "cell-301");
        press(&mut rt, "cell-302");
        let (x, y) = rt.find("cell-301").unwrap();
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        rt.frame(0.016);
        rt.resolve_popup(Some("delete")).unwrap();
        settle(&mut rt);
        assert_eq!(rt.state.1.messages, BTreeSet::from([300, 303]));
        assert!(rt.state.1.selected.is_empty());
    }

    #[test]
    fn original_view_samples_and_text_cards_are_positioned_in_preview_coordinates() {
        for name in ["Image View", "View"] {
            let rt = gallery(name);
            assert_eq!(rt.find("sample-0"), Some((120., 160.)));
            assert_eq!(rt.find("sample-2"), Some((510., 160.)));
        }
        let rt = gallery("Text");
        assert_eq!(rt.find("text-card-0"), Some((223., 110.)));
        assert_eq!(rt.find("text-card-5"), Some((657., 526.)));
        let y = rt.find("baseline").unwrap().1;
        assert!(y > 461. && y < 501.);
    }

    #[test]
    fn clipping_excludes_overhanging_content_from_hit_testing() {
        for clip in [false, true] {
            let mut rt = Runtime::new(
                (clip, 0),
                |s: &(bool, i32), _: &mut Cx<(bool, i32)>| {
                    let tile = View {
                        radius: 20.,
                        clips_to_bounds: s.0,
                        ..View::default()
                    };
                    el().size(200., 200.).child(
                        tile.build(100., 100.).child(
                            el().size(80., 80.)
                                .absolute(60., 60.)
                                .on_press(|s: &mut (bool, i32)| s.1 += 1),
                        ),
                    )
                },
                (200., 200.),
                Env::new(false, 2.),
            );
            rt.frame(0.);
            for point in [80., 122.] {
                rt.pointer_down(point, point);
                rt.pointer_up(point, point);
                rt.frame(0.016);
            }
            assert_eq!(rt.state.1, if clip { 1 } else { 2 });
        }
    }

    #[test]
    fn focused_pager_accepts_arrow_keys() {
        let mut rt = gallery("Scroll View");
        press(&mut rt, "page-0");
        rt.key(rune::KeyEvent {
            key: Key::Right,
            mods: Default::default(),
        });
        settle(&mut rt);
        assert_eq!(rt.state.1.pager.page, 1);
        rt.key(rune::KeyEvent {
            key: Key::Left,
            mods: Default::default(),
        });
        settle(&mut rt);
        assert_eq!(rt.state.1.pager.page, 0);
    }
}
