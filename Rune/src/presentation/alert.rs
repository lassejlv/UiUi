use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertStyle {
    Default,
    Cancel,
    Destructive,
}

#[derive(Clone, Copy, Debug)]
pub struct AlertAction<'a> {
    pub title: &'a str,
    pub style: AlertStyle,
    pub enabled: bool,
    pub preferred: bool,
}

impl<'a> AlertAction<'a> {
    pub const fn new(title: &'a str) -> Self {
        Self {
            title,
            style: AlertStyle::Default,
            enabled: true,
            preferred: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Alert<'a> {
    pub title: &'a str,
    pub message: &'a str,
    pub actions: &'a [AlertAction<'a>],
}

impl<'a> Alert<'a> {
    pub const fn new(title: &'a str, message: &'a str, actions: &'a [AlertAction<'a>]) -> Self {
        Self {
            title,
            message,
            actions,
        }
    }
    pub(super) fn order(&self, horizontal: bool) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.actions.len()).collect();
        order.sort_by_key(|&idx| (self.actions[idx].style == AlertStyle::Cancel) != horizontal);
        order
    }
    pub fn view<S: 'static>(
        &self,
        dark: bool,
        choose: impl Fn(&mut S, Option<usize>) + Copy + 'static,
    ) -> El {
        let p = Palette::new(dark);
        let title = TextStyle::new(
            17.0,
            if self.message.is_empty() {
                400.0
            } else {
                600.0
            },
        );
        let body = TextStyle::new(if self.title.is_empty() { 17.0 } else { 15.0 }, 400.0);
        let fields = [
            (self.title, title, p.ink),
            (
                self.message,
                body,
                if self.title.is_empty() {
                    p.ink
                } else {
                    p.muted
                },
            ),
        ];
        let multiline = fields.iter().any(|(t, style, _)| {
            t.contains('\n') || rune::text::measure(t, &[], *style, None).0 > 260.0
        });
        let mut headings = col().w(260.0).gap(8.0);
        for (t, style, color) in fields {
            if !t.is_empty() {
                headings = headings.child(text(t).font(style).color(color).w_full().wrap().align(
                    if multiline {
                        Align::Start
                    } else {
                        Align::Center
                    },
                ));
            }
        }
        let horizontal = self.actions.len() <= 2
            && self.actions.iter().all(|a| {
                rune::text::measure(
                    a.title,
                    &[],
                    TextStyle::new(17.0, if a.preferred { 600.0 } else { 500.0 }),
                    None,
                )
                .0 + 24.0
                    <= if self.actions.len() == 2 {
                        140.0
                    } else {
                        288.0
                    }
            });
        let mut buttons = (if horizontal { row() } else { col() }).w(288.0).gap(8.0);
        for i in self.order(horizontal) {
            let a = self.actions[i];
            let emphasized = a.preferred && a.enabled && a.style != AlertStyle::Destructive;
            let ink = if !a.enabled {
                p.muted.alpha(0.3)
            } else if a.style == AlertStyle::Destructive {
                p.red
            } else if emphasized {
                Color::WHITE
            } else {
                p.ink
            };
            let mut b = el()
                .key(format!("alert-action-{i}"))
                .label(a.title)
                .role("button")
                .size(
                    if horizontal && self.actions.len() == 2 {
                        140.0
                    } else {
                        288.0
                    },
                    48.0,
                )
                .radius(24.0)
                .center()
                .fill(if emphasized { p.tint } else { p.fill })
                .disabled(!a.enabled)
                .child(
                    label(a.title, 17.0, if a.preferred { 600.0 } else { 500.0 }, ink).truncate(),
                );
            if a.enabled {
                b = b
                    .focusable(true)
                    .focus_ring(2.0, 1.0, p.tint)
                    .hover(p.ink.alpha(0.05))
                    .press(p.ink.alpha(0.13))
                    .on_press(move |s: &mut S| choose(s, Some(i)));
                if emphasized || self.actions.len() == 1 {
                    b = b.default_button();
                }
            }
            buttons = buttons.child(b);
        }
        let cancel = self
            .actions
            .iter()
            .position(|a| a.enabled && a.style == AlertStyle::Cancel);
        let panel = p
            .surface(34.0)
            .key("alert-dialog")
            .role("alertdialog")
            .label(if self.title.is_empty() {
                self.message
            } else {
                self.title
            })
            .w(320.0)
            .pt(23.0)
            .pb(16.0)
            .gap(19.0)
            .center()
            .modal(false, move |s: &mut S| choose(s, cancel))
            .transition(Transition::scale(0.94).combined(Transition::opacity()))
            .motion(Spring::new(0.404, 0.0))
            .child(headings)
            .child(buttons);
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .center()
            .fill(Color::BLACK.alpha(if dark { 0.48 } else { 0.20 }))
            .transition(Transition::opacity())
            .child(panel)
    }
}

const OK: AlertAction = AlertAction::new("OK");
const CANCEL: AlertAction = AlertAction {
    style: AlertStyle::Cancel,
    ..AlertAction::new("Cancel")
};
const DELETE: AlertAction = AlertAction {
    style: AlertStyle::Destructive,
    ..AlertAction::new("Delete")
};
pub(super) const SAMPLES: &[(&str, Alert)] = &[
    (
        "One Action",
        Alert::new("Saved", "Your changes have been saved.", &[OK]),
    ),
    (
        "Two Actions",
        Alert::new(
            "Title",
            "A message that explains what happens.",
            &[CANCEL, OK],
        ),
    ),
    (
        "Three Actions",
        Alert::new(
            "Title",
            "A message that explains what happens.",
            &[DELETE, CANCEL, OK],
        ),
    ),
    (
        "Long Action Titles",
        Alert::new(
            "Choose a Format",
            "Actions whose titles do not fit side by side are stacked.",
            &[
                AlertAction::new("Keep Original Format"),
                AlertAction::new("Convert to Most Compatible"),
            ],
        ),
    ),
    (
        "Preferred Action",
        Alert::new(
            "Save Changes?",
            "Your edits will be lost if you don't save them.",
            &[
                CANCEL,
                AlertAction {
                    preferred: true,
                    ..AlertAction::new("Save")
                },
            ],
        ),
    ),
    (
        "Destructive Action",
        Alert::new(
            "Delete Photo?",
            "This photo will be deleted from all your devices.",
            &[CANCEL, DELETE],
        ),
    ),
    (
        "Disabled Action",
        Alert::new(
            "Sign In Required",
            "Continue is unavailable until you sign in.",
            &[
                CANCEL,
                AlertAction {
                    enabled: false,
                    ..AlertAction::new("Continue")
                },
            ],
        ),
    ),
    (
        "Title Only",
        Alert::new(
            "Turn Off Notifications?",
            "",
            &[CANCEL, AlertAction::new("Turn Off")],
        ),
    ),
    (
        "Message Only",
        Alert::new(
            "",
            "A message without a title is set in the body style.",
            &[OK],
        ),
    ),
];

pub(super) fn demo<S: 'static>(state: &State, get: Get<S>, w: f32, h: f32, p: Palette) -> El {
    let mut body = el().size(w, h);
    let x = (w - 320.0) * 0.5;
    for (index, (name, _)) in SAMPLES.iter().enumerate() {
        body = body.child(
            p.button(name, 15.0)
                .key(format!("alert-{index}"))
                .size(320.0, 36.0)
                .absolute(x, 24.0 + index as f32 * 40.0)
                .on_press(move |s: &mut S| get(s).alert = Some(index)),
        );
    }
    let result = state.result.map_or_else(
        || "No action chosen yet.".to_owned(),
        |v| format!("Chose “{v}”."),
    );
    body = body.child(
        label(&result, 17.0, 400.0, p.muted)
            .key("alert-result")
            .role("status")
            .absolute(x, 396.0)
            .size(320.0, 22.0)
            .align(Align::Center),
    );
    if let Some(index) = state.alert {
        let alert = SAMPLES[index].1;
        body = body.child(alert.view(p.dark, move |s: &mut S, action| {
            let state = get(s);
            if let Some(i) = action {
                state.result = Some(alert.actions[i].title);
            }
            state.alert = None;
        }));
    }
    body
}
