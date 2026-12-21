use super::*;
use context::{Popup, Target};

#[derive(Debug, Clone)]
pub struct NavigationStack<T> {
    root: T,
    pushed: Vec<T>,
    progress: Option<f32>,
}

impl<T: Default> Default for NavigationStack<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> NavigationStack<T> {
    pub fn new(root: T) -> Self {
        Self {
            root,
            pushed: vec![],
            progress: None,
        }
    }
    pub fn current(&self) -> &T {
        self.pushed.last().unwrap_or(&self.root)
    }
    pub fn current_mut(&mut self) -> &mut T {
        self.pushed.last_mut().unwrap_or(&mut self.root)
    }
    pub fn depth(&self) -> usize {
        self.pushed.len() + 1
    }
    pub fn push(&mut self, page: T) {
        if self.progress.is_none() {
            self.pushed.push(page);
        }
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.progress.is_some() {
            return None;
        }
        self.pushed.pop()
    }
    pub fn pop_to_root(&mut self) {
        if self.progress.is_none() {
            self.pushed.clear();
        }
    }
    pub fn preview_back(&mut self, progress: f32) -> bool {
        if self.pushed.is_empty() || !progress.is_finite() {
            return false;
        }
        self.progress = Some(progress.clamp(0.0, 1.0));
        true
    }
    pub fn finish(&mut self) {
        if self.progress.take().is_some() {
            self.pop();
        }
    }
    pub fn cancel(&mut self) {
        self.progress = None;
    }
    pub fn view(&self, w: f32, h: f32, render: impl Fn(&T, usize) -> El) -> El {
        let mut pages = el().size(w, h).clip_rounded(0.0);
        let progress = self.progress.unwrap_or(0.0);
        let depth = self.depth();
        for (index, page) in std::iter::once(&self.root).chain(&self.pushed).enumerate() {
            let top = index + 1 == depth;
            let x = if top {
                w * progress
            } else {
                -0.30 * w * (1.0 - progress)
            };
            let mut card = el()
                .key(format!("nav-page-{}", index + 1))
                .absolute(0.0, 0.0)
                .offset(x, 0.0)
                .size(w, h)
                .transition(Transition::offset(w, 0.0))
                .motion(Spring::new(0.39, 0.0))
                .child(render(page, index + 1));
            if !top {
                card = card
                    .child(
                        el().size(w, h)
                            .absolute(0.0, 0.0)
                            .fill(Color::BLACK.alpha(0.13 * (1.0 - progress))),
                    )
                    .inert();
            } else if self.progress.is_some() {
                card = card.inert();
            }
            pages = pages.child(card);
        }
        pages
    }
}

pub(super) struct Page {
    pub sort: &'static str,
    pub popup: &'static str,
    pub favorite: bool,
    pub last: Option<String>,
}
impl Default for Page {
    fn default() -> Self {
        Self {
            sort: "Date",
            popup: "Recents",
            favorite: true,
            last: None,
        }
    }
}

fn page_view<S: 'static>(page: &Page, depth: usize, get: Get<S>, w: f32, h: f32, p: Palette) -> El {
    let odd = depth % 2 == 1;
    let title = if depth == 1 {
        "Library".to_owned()
    } else {
        format!("Page {depth}")
    };
    let push = move |s: &mut S| get(s).nav.push(Page::default());
    let next = if odd { "Next" } else { "Continue" };
    let action = page.last.as_ref().map_or_else(
        || "Scroll the cards under the glass, or open the ••• menu.".to_owned(),
        |title| format!("Last menu action: {title}"),
    );
    let mut content = col()
        .w(w)
        .h(946.0)
        .px(20.0)
        .pt(78.0)
        .child(
            col()
                .h(60.0)
                .pt(11.0)
                .child(label(
                    &format!("Navigation stack: {depth}"),
                    15.0,
                    400.0,
                    p.ink,
                ))
                .child(label(&action, 15.0, 400.0, p.ink)),
        )
        .child(el().h(16.0))
        .child(
            p.button("Push next page", 15.0)
                .key(format!("nav-push-{depth}"))
                .h(44.0)
                .on_press(push),
        )
        .child(el().h(12.0));
    let pop = if depth > 1 {
        p.button("Pop to first page", 15.0)
            .on_press(move |s: &mut S| get(s).nav.pop_to_root())
    } else {
        el().center()
            .role("button")
            .label("Pop to first page")
            .disabled(true)
            .child(label("Pop to first page", 15.0, 400.0, p.muted.alpha(0.33)))
    };
    content = content
        .child(pop.key(format!("nav-root-{depth}")).h(44.0))
        .child(el().h(24.0));
    let mut cards = col().w_full().gap(16.0);
    for color in [
        "#99ccfa", "#bfabf2", "#f7c491", "#a6dbc2", "#eba8ba", "#bac9f7",
    ] {
        cards = cards.child(el().size(w - 40.0, 92.0).fill(c(color)).radius(20.0));
    }
    let scroll = col()
        .key(format!("nav-scroll-{depth}"))
        .size(w, h)
        .scroll(ScrollSpec::default())
        .child(content.child(cards));
    let group = |width| p.surface(22.0).size(width, 44.0).center();
    let left = if depth == 1 {
        group(100.0)
            .key("nav-sort")
            .role("button")
            .label(page.popup)
            .focusable(true)
            .focus_ring(2.0, 1.0, p.tint)
            .child(
                row()
                    .gap(4.0)
                    .center_y()
                    .child(label(page.popup, 16.0, 500.0, p.ink))
                    .child(label("⌄", 15.0, 500.0, p.ink)),
            )
            .on_press(move |s: &mut S| {
                get(s).popup = Some(Popup::compact(Target::Recents, [16.0, 55.0]))
            })
    } else {
        group(44.0)
            .key(format!("nav-back-{depth}"))
            .role("button")
            .label("Back")
            .focusable(true)
            .focus_ring(2.0, 1.0, p.tint)
            .child(icon(&glyph::LEFT, 24.0).color(p.ink))
            .on_press(move |s: &mut S| {
                get(s).nav.pop();
            })
    };
    let right_width = if odd { 110.0 } else { 144.0 };
    let right = group(right_width)
        .absolute(w - right_width - 16.0, 5.0)
        .child(
            row()
                .size(right_width, 44.0)
                .child(
                    p.button(next, 16.0)
                        .key(format!("nav-next-{depth}"))
                        .size(right_width - 48.0, 44.0)
                        .on_press(push),
                )
                .child(
                    el().key(format!("nav-more-{depth}"))
                        .role("button")
                        .label("More")
                        .size(48.0, 44.0)
                        .center()
                        .focusable(true)
                        .focus_ring(2.0, -2.0, p.tint)
                        .radius(22.0)
                        .hover(p.ink.alpha(0.05))
                        .child(icon(&glyph::MORE, 24.0).color(p.ink))
                        .on_press(move |s: &mut S| {
                            get(s).popup = Some(Popup::compact(Target::Options, [w - 266.0, 55.0]))
                        }),
                ),
        );
    let bar = el()
        .size(w, 54.0)
        .absolute(0.0, 0.0)
        .center()
        .child(label(&title, 17.0, 600.0, p.ink).role("heading"))
        .child(left.absolute(16.0, 5.0))
        .child(right);
    el().size(w, h)
        .fill(if odd { p.ground } else { p.secondary })
        .child(scroll)
        .child(bar)
}

pub(super) fn demo<S: 'static>(state: &State, get: Get<S>, w: f32, h: f32, p: Palette) -> El {
    let height = (h - 60.0).max(0.0);
    let pages = state.nav.view(w, height, |page, depth| {
        page_view(page, depth, get, w, height, p)
    });
    let mut canvas = el().size(w, h).fill(p.secondary).child(pages);
    if state.nav.depth() > 1 {
        canvas = canvas.child(
            el().key("nav-edge")
                .absolute(0.0, 0.0)
                .size(18.0, height)
                .on_drag(move |s: &mut S, d, tx| {
                    let nav = &mut get(s).nav;
                    match d.phase {
                        Phase::Down => {
                            d.data = nav.progress.unwrap_or(0.0);
                        }
                        Phase::Move => {
                            tx.instant();
                            nav.preview_back(d.data + d.dx / w);
                        }
                        Phase::Up => {
                            if !d.cancelled() && d.data + (d.dx + d.velocity()[0] * 0.15) / w > 0.5
                            {
                                nav.finish();
                            } else {
                                nav.cancel();
                            }
                        }
                    }
                }),
        );
    }
    let mut controls = row().absolute(8.0, h - 52.0).size(w - 16.0, 44.0);
    for (i, title) in ["Preview Back", "50%", "Finish", "Cancel"]
        .into_iter()
        .enumerate()
    {
        controls = controls.child(
            p.button(title, 13.0)
                .key(format!("nav-control-{i}"))
                .size((w - 16.0) / 4.0, 44.0)
                .on_press(move |s: &mut S| {
                    let nav = &mut get(s).nav;
                    match i {
                        0 if nav.progress.is_none() => {
                            nav.preview_back(0.25);
                        }
                        1 if nav.progress.is_some() => {
                            nav.preview_back(0.5);
                        }
                        2 => nav.finish(),
                        3 => nav.cancel(),
                        _ => {}
                    }
                }),
        );
    }
    canvas.child(controls)
}
