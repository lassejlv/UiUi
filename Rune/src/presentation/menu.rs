use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuState {
    #[default]
    Off,
    Mixed,
    On,
}

impl From<bool> for MenuState {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuLayout {
    List,
    Medium,
    Small,
    Palette,
}

#[derive(Clone, Debug)]
pub struct MenuAction<A> {
    pub title: String,
    pub subtitle: String,
    pub icon: Option<&'static Icon>,
    pub state: Option<MenuState>,
    pub enabled: bool,
    pub destructive: bool,
    pub submenu: bool,
    pub event: A,
}

impl<A> MenuAction<A> {
    pub fn new(title: impl Into<String>, event: A) -> Self {
        Self {
            title: title.into(),
            subtitle: String::new(),
            icon: None,
            state: None,
            enabled: true,
            destructive: false,
            submenu: false,
            event,
        }
    }
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }
    pub fn checked(mut self, state: impl Into<MenuState>) -> Self {
        self.state = Some(state.into());
        self
    }
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct MenuSection<A> {
    pub title: String,
    pub layout: MenuLayout,
    pub actions: Vec<MenuAction<A>>,
}

impl<A> MenuSection<A> {
    pub fn new(layout: MenuLayout, actions: Vec<MenuAction<A>>) -> Self {
        Self {
            title: String::new(),
            layout,
            actions,
        }
    }
    pub fn titled(mut self, title: &str) -> Self {
        self.title = title.to_owned();
        self
    }
    fn height(&self) -> f32 {
        let h = match self.layout {
            MenuLayout::List => self
                .actions
                .iter()
                .map(|a| if a.subtitle.is_empty() { 42.0 } else { 60.0 })
                .sum::<f32>(),
            MenuLayout::Medium => 77.0,
            MenuLayout::Small | MenuLayout::Palette => 52.0,
        };
        h + if self.title.is_empty() { 0.0 } else { 40.0 }
    }
}

#[derive(Debug, Clone)]
pub struct ContextMenu<A> {
    pub title: String,
    pub sections: Vec<MenuSection<A>>,
    pub back: Option<A>,
}

impl<A> ContextMenu<A> {
    pub const WIDTH: f32 = 250.0;
    pub fn new(title: impl Into<String>, sections: Vec<MenuSection<A>>) -> Self {
        Self {
            title: title.into(),
            sections,
            back: None,
        }
    }
    pub fn height(&self) -> f32 {
        let header = if self.title.is_empty() { 10.0 } else { 44.0 };
        header
            + self.sections.iter().map(MenuSection::height).sum::<f32>()
            + self.sections.len().saturating_sub(1) as f32 * 13.0
            + 10.0
    }
}

impl<A: Clone + 'static> ContextMenu<A> {
    pub fn view<S: 'static>(
        self,
        dark: bool,
        available: f32,
        choose: impl Fn(&mut S, A) + Copy + 'static,
    ) -> El {
        let p = Palette::new(dark);
        let w = Self::WIDTH;
        let total = self.height();
        let height = total.min(520.0).min(available);
        let mut body = col()
            .key(format!("menu-items-{}", self.title))
            .size(w, total)
            .role("menu")
            .label(self.title.clone())
            .focus_group();
        if self.title.is_empty() {
            body = body.pt(10.0);
        } else {
            let mut heading = row().w_full().h(44.0).px(21.0).gap(6.0).center_y();
            if let Some(back) = self.back {
                heading = heading
                    .key("menu-back")
                    .role("menuitem")
                    .label("Back")
                    .focusable(true)
                    .focus_ring(2.0, -2.0, p.tint)
                    .on_press(move |s: &mut S| choose(s, back.clone()))
                    .child(icon(&glyph::LEFT, 18.0).color(p.ink));
            }
            body = body.child(heading.child(label(&self.title, 14.0, 600.0, p.muted).truncate()));
        }
        let selection = self
            .sections
            .iter()
            .any(|s| s.layout == MenuLayout::List && s.actions.iter().any(|a| a.state.is_some()));
        for (i, section) in self.sections.into_iter().enumerate() {
            if i > 0 {
                body = body.child(
                    el().size(w, 13.0)
                        .center()
                        .child(el().size(w - 48.0, 1.0).fill(p.fill)),
                );
            }
            if !section.title.is_empty() {
                body = body.child(row().size(w, 40.0).px(24.0).center_y().child(label(
                    &section.title,
                    13.0,
                    600.0,
                    p.muted,
                )));
            }
            let list = section.layout == MenuLayout::List;
            let mut strip = (if list { col() } else { row() })
                .key(format!("menu-section-{i}"))
                .w_full()
                .px(10.0);
            let width = if list {
                w - 20.0
            } else {
                (w - 20.0) / section.actions.len().max(1) as f32
            };
            for a in section.actions {
                let color = if !a.enabled {
                    p.muted.alpha(0.32)
                } else if a.destructive {
                    p.red
                } else {
                    p.ink
                };
                let mut control = if list {
                    let mut content = row()
                        .px(12.0)
                        .gap(7.0)
                        .center_y()
                        .h(if a.subtitle.is_empty() { 42.0 } else { 60.0 });
                    if selection {
                        let mark = match a.state {
                            Some(MenuState::On) => icon(&glyph::CHECK, 15.0).color(color),
                            Some(MenuState::Mixed) => icon(&glyph::MINUS, 15.0).color(color),
                            _ => el().size(15.0, 15.0),
                        };
                        content = content.child(mark);
                    }
                    if let Some(g) = a.icon {
                        content = content.child(icon(g, 20.0).color(color));
                    }
                    let mut lines = col()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(label(&a.title, 16.0, 400.0, color).truncate());
                    if !a.subtitle.is_empty() {
                        lines = lines.child(label(&a.subtitle, 12.0, 400.0, p.muted).truncate());
                    }
                    content = content.child(lines);
                    if a.submenu {
                        content = content.child(icon(&glyph::RIGHT, 15.0).color(p.muted));
                    }
                    content
                } else {
                    let medium = section.layout == MenuLayout::Medium;
                    let selected = a.state == Some(MenuState::On);
                    let mut tile = col().h(if medium { 77.0 } else { 52.0 }).center().gap(5.0);
                    if let Some(g) = a.icon {
                        let mut face = el().size(36.0, 36.0).center().radius(12.0);
                        if selected {
                            face = face.fill(p.tint.alpha(0.16));
                        }
                        tile = tile.child(face.child(icon(g, 22.0).color(if selected {
                            p.tint
                        } else {
                            color
                        })));
                    }
                    if medium || a.icon.is_none() {
                        tile = tile.child(label(&a.title, 12.0, 500.0, color).truncate());
                    }
                    tile
                };
                control = control
                    .key(format!("menu-{}", a.title))
                    .role("menuitem")
                    .label(a.title)
                    .w(width)
                    .radius(20.0)
                    .disabled(!a.enabled);
                if let Some(mark) = a.state {
                    control = control.role("menuitemcheckbox");
                    control = if mark == MenuState::Mixed {
                        control.checked_mixed()
                    } else {
                        control.checked(mark == MenuState::On)
                    };
                }
                if a.enabled {
                    control = control
                        .focusable(true)
                        .focus_ring(2.0, -1.0, p.tint)
                        .hover(p.ink.alpha(0.06))
                        .press(p.ink.alpha(0.13))
                        .on_press(move |s: &mut S| choose(s, a.event.clone()));
                }
                strip = strip.child(control);
            }
            body = body.child(strip);
        }
        let pane = col().key("menu-scroll").size(w, height).clip_rounded(32.0);
        let pane = if total > height {
            pane.scroll(ScrollSpec::default())
        } else {
            pane
        };
        p.surface(32.0).size(w, height).child(pane.child(body))
    }
}
