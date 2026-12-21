use super::*;
use MenuLayout::{List, Medium, Small};
use glyph::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Options,
    Recents,
    NavSort,
    Waves,
    Palette,
    Live,
    Organization,
    Sort,
    Move,
    Projects,
    Archive,
    Deferred,
    Scrolling,
    Leading,
    Trailing,
    Grid,
    Photo(usize),
}

impl Target {
    fn name(self) -> &'static str {
        match self {
            Self::Waves => "Waves card",
            Self::Palette => "Palette card",
            Self::Live => "Live Controls card",
            Self::Organization => "Submenus card",
            Self::Deferred => "Deferred card",
            Self::Scrolling => "Scrolling Menu card",
            Self::Leading | Self::Trailing => "Location target",
            Self::Grid => "contextmenu.collection.background",
            Self::Photo(_) => "contextmenu.collection.items",
            _ => "Navigation",
        }
    }
}

#[derive(Clone, Copy)]
enum Event {
    Open(Target),
    Back,
    Report(&'static str),
    Nav(&'static str),
    NavSort(&'static str),
    Recents(&'static str),
    Favorite,
    Pin,
    Reaction(&'static str),
    Increment,
    Decrement,
    Notifications,
    Mixed,
    Reset,
    Sort(&'static str),
    Ascending(bool),
    Folder(&'static str),
    Unread,
    Flagged,
    Cached,
    Fresh,
    ClearCache,
    Long(&'static str, usize),
    Add,
    SelectAll,
    ResetGrid,
    FavoritePhotos,
    Duplicate,
    Clear,
    Remove,
}

type Item = MenuAction<Event>;
type Section = MenuSection<Event>;
type Menu = ContextMenu<Event>;

fn list(actions: Vec<Item>) -> Section {
    Section::new(List, actions)
}
fn action(title: &'static str, icon: &'static Icon) -> Item {
    Item::new(title, Event::Report(title)).icon(icon)
}
fn sub(title: &str, icon: &'static Icon, branch: Target) -> Item {
    Item::new(title, Event::Open(branch)).icon(icon).submenu()
}

#[derive(Default)]
pub(super) struct Demo {
    status: Option<String>,
    waves: Waves,
    reaction: Option<&'static str>,
    controls: LiveControls,
    sort: SortOptions,
    cached: bool,
    due: Option<f64>,
    loads: usize,
    long: Option<String>,
    grid: PhotoGrid,
}

struct Waves {
    favorite: bool,
    pinned: bool,
}
impl Default for Waves {
    fn default() -> Self {
        Self {
            favorite: true,
            pinned: false,
        }
    }
}
impl Waves {
    fn badge(&self) -> &'static str {
        match (self.favorite, self.pinned) {
            (true, true) => "Favorited · Pinned",
            (true, false) => "Favorited",
            (false, true) => "Pinned",
            (false, false) => "Hold or Right-Click",
        }
    }
}
struct LiveControls {
    count: usize,
    notifications: bool,
    mixed: MenuState,
}
impl Default for LiveControls {
    fn default() -> Self {
        Self {
            count: 3,
            notifications: true,
            mixed: MenuState::Mixed,
        }
    }
}
struct SortOptions {
    field: &'static str,
    ascending: bool,
    folder: &'static str,
    flagged: bool,
    unread: bool,
}
impl Default for SortOptions {
    fn default() -> Self {
        Self {
            field: "Date",
            ascending: false,
            folder: "Inbox",
            flagged: true,
            unread: false,
        }
    }
}

#[derive(Clone)]
struct Photo {
    id: usize,
    title: String,
    wallpaper: usize,
    favorite: bool,
    selected: bool,
}
struct PhotoGrid {
    photos: Vec<Photo>,
    next: usize,
}

impl Default for PhotoGrid {
    fn default() -> Self {
        let photos = ["Waves", "Circles Blue", "Circles Pink", "Mini Purple"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Photo {
                id: i + 1,
                title: name.into(),
                wallpaper: i,
                favorite: i == 0,
                selected: false,
            })
            .collect();
        Self { photos, next: 5 }
    }
}
impl PhotoGrid {
    fn items(&self, id: usize) -> impl Iterator<Item = &Photo> {
        let batch = self.photos.iter().any(|p| p.id == id && p.selected);
        self.photos
            .iter()
            .filter(move |p| p.id == id || (batch && p.selected))
    }
    fn menu(&self, id: usize) -> Menu {
        let n = self.items(id).count();
        let title = if n == 1 {
            self.items(id)
                .next()
                .map(|p| p.title.clone())
                .unwrap_or_default()
        } else {
            format!("{n} Selected Photos")
        };
        let favorite = if self.items(id).all(|p| p.favorite) {
            "Unfavorite"
        } else {
            "Favorite"
        };
        let remove = if n == 1 {
            "Remove".into()
        } else {
            format!("Remove {n} Photos")
        };
        Menu::new(
            title,
            vec![
                Section::new(
                    Medium,
                    vec![
                        Item::new(favorite, Event::FavoritePhotos).icon(&HEART),
                        Item::new("Duplicate", Event::Duplicate).icon(&COPY),
                    ],
                ),
                list(vec![
                    Item::new("Clear Selection", Event::Clear).icon(&MINUS),
                    Item::new(remove, Event::Remove).icon(&TRASH).destructive(),
                ]),
            ],
        )
    }
    fn apply(&mut self, id: usize, event: Event) -> String {
        let ids: std::collections::HashSet<_> = self.items(id).map(|p| p.id).collect();
        let verb = match event {
            Event::FavoritePhotos => {
                let value = !self.items(id).all(|p| p.favorite);
                for photo in &mut self.photos {
                    if ids.contains(&photo.id) {
                        photo.favorite = value;
                    }
                }
                if value { "Favorited" } else { "Unfavorited" }
            }
            Event::Duplicate => {
                let mut copies = vec![];
                for photo in &self.photos {
                    if ids.contains(&photo.id) {
                        copies.push(Photo {
                            id: self.next,
                            title: format!("{} Copy", photo.title),
                            selected: false,
                            ..*photo
                        });
                        self.next += 1;
                    }
                }
                self.photos.extend(copies);
                "Duplicated"
            }
            Event::Remove => {
                self.photos.retain(|p| !ids.contains(&p.id));
                "Removed"
            }
            Event::Clear => {
                for p in &mut self.photos {
                    p.selected = false;
                }
                return "Cleared photo selection.".into();
            }
            _ => return String::new(),
        };
        format!(
            "{verb} {} photo{}.",
            ids.len(),
            if ids.len() == 1 { "" } else { "s" }
        )
    }
}
impl Demo {
    pub(super) fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let Some(due) = self.due else {
            return false;
        };
        if now < due {
            tx.wake_at(due);
            return false;
        }
        self.due = None;
        self.cached = true;
        self.loads += 1;
        true
    }
    fn reset_grid(&mut self) {
        self.grid = PhotoGrid::default();
        self.status = Some("Reset photo grid to 4 items.".into());
    }
}

pub(super) struct Popup {
    target: Target,
    path: Vec<Target>,
    rich: bool,
    anchor: [f32; 2],
    local: [f32; 2],
    drag: [f32; 2],
}

impl Popup {
    pub(super) fn compact(target: Target, anchor: [f32; 2]) -> Self {
        Self {
            target,
            path: vec![],
            rich: false,
            anchor,
            local: [0.0; 2],
            drag: [0.0; 2],
        }
    }
    fn current(&self) -> Target {
        self.path.last().copied().unwrap_or(self.target)
    }
    fn appearance(&self) -> &'static str {
        if self.rich { "Rich" } else { "Compact" }
    }
    fn menu(&self, state: &State) -> Menu {
        let d = &state.demo;
        let nav = state.nav.current();
        let folder = |name, icon| {
            Item::new(name, Event::Folder(name))
                .icon(icon)
                .checked(d.sort.folder == name)
        };
        let mut menu = match self.current() {
            Target::Options => {
                let nav_action = |name, icon| Item::new(name, Event::Nav(name)).icon(icon);
                Menu::new(
                    "Options",
                    vec![
                        list(vec![
                            nav_action("Copy", &COPY),
                            nav_action("Share", &SHARE).subtitle("Send to a contact"),
                            nav_action("Favorite", &HEART).checked(nav.favorite),
                        ]),
                        list(vec![sub("Sort By", &LIST, Target::NavSort)]),
                        Section::new(
                            Medium,
                            vec![
                                nav_action("Cut", &MINUS),
                                nav_action("Paste", &CLIPBOARD),
                                nav_action("Duplicate", &COPY),
                            ],
                        ),
                        list(vec![
                            nav_action("Archive", &ARCHIVE).disabled(),
                            nav_action("Delete", &TRASH).destructive(),
                            nav_action("Keep Open", &PIN),
                        ]),
                        list(vec![nav_action("Recent Item", &CLOCK)]),
                    ],
                )
            }
            Target::NavSort => Menu::new(
                "Sort By",
                vec![list(
                    ["Name", "Date", "Size"]
                        .into_iter()
                        .map(|s| Item::new(s, Event::NavSort(s)).checked(s == nav.sort))
                        .collect(),
                )],
            ),
            Target::Recents => Menu::new(
                "",
                vec![list(
                    ["Recents", "Name", "Size"]
                        .into_iter()
                        .map(|s| Item::new(s, Event::Recents(s)).checked(s == nav.popup))
                        .collect(),
                )],
            ),
            Target::Waves => Menu::new(
                "iPadOS Waves",
                vec![
                    Section::new(
                        Medium,
                        vec![
                            action("Copy", &COPY),
                            action("Share", &SHARE),
                            action("Duplicate", &PLUS),
                        ],
                    ),
                    list(vec![
                        Item::new(
                            if d.waves.favorite {
                                "Unfavorite"
                            } else {
                                "Favorite"
                            },
                            Event::Favorite,
                        )
                        .icon(&HEART)
                        .checked(d.waves.favorite),
                        Item::new(
                            if d.waves.pinned {
                                "Unpin"
                            } else {
                                "Pin to Top"
                            },
                            Event::Pin,
                        )
                        .icon(&PIN)
                        .checked(d.waves.pinned),
                        action("Download Original", &DOWNLOAD)
                            .subtitle("Full resolution · 12.4 MB"),
                    ]),
                    list(vec![
                        action("Archive", &ARCHIVE).disabled(),
                        action("Delete", &TRASH).destructive(),
                    ]),
                ],
            ),
            Target::Palette => Menu::new(
                "Palette & Small Row",
                vec![
                    Section::new(
                        MenuLayout::Palette,
                        [
                            ("Heart", &HEART),
                            ("Star", &STAR),
                            ("Bookmark", &BOOKMARK),
                            ("Flag", &FLAG),
                        ]
                        .into_iter()
                        .map(|(s, i)| {
                            Item::new(s, Event::Reaction(s))
                                .icon(i)
                                .checked(s == d.reaction.unwrap_or("Heart"))
                        })
                        .collect(),
                    ),
                    Section::new(
                        Small,
                        vec![
                            action("Cut", &MINUS),
                            action("Copy", &COPY),
                            action("Paste", &CLIPBOARD),
                            action("Delete", &TRASH).destructive(),
                        ],
                    ),
                    list(vec![
                        action("Tag Item", &TAG).subtitle("Apply quick label"),
                        action("Inspect", &SEARCH),
                    ])
                    .titled("More"),
                ],
            ),
            Target::Live => Menu::new(
                "Live Controls",
                vec![
                    list(vec![
                        Item::new("Increment (+1)", Event::Increment).icon(&PLUS),
                        Item::new("Decrement (-1)", Event::Decrement).icon(&MINUS),
                    ])
                    .titled("Counter (Stays Open)"),
                    list(vec![
                        Item::new("Notifications", Event::Notifications)
                            .icon(&BELL)
                            .checked(d.controls.notifications),
                        Item::new("Mixed Selection", Event::Mixed)
                            .icon(&LIST)
                            .checked(d.controls.mixed),
                    ])
                    .titled("Element States"),
                    list(vec![
                        Item::new("Reset Counter", Event::Reset)
                            .icon(&TRASH)
                            .destructive(),
                    ]),
                ],
            ),
            Target::Organization => Menu::new(
                "Organization",
                vec![
                    list(vec![
                        sub("Sort By", &LIST, Target::Sort),
                        sub("Move to Folder", &FOLDER, Target::Move),
                    ]),
                    list(vec![
                        Item::new("Unread Only", Event::Unread)
                            .icon(&BELL)
                            .checked(d.sort.unread),
                        Item::new("Flagged", Event::Flagged)
                            .icon(&FLAG)
                            .checked(d.sort.flagged),
                    ])
                    .titled("Quick Filters"),
                ],
            ),
            Target::Sort => Menu::new(
                "Sort By",
                vec![
                    list(
                        ["Name", "Date", "Size", "Kind"]
                            .into_iter()
                            .map(|s| Item::new(s, Event::Sort(s)).checked(d.sort.field == s))
                            .collect(),
                    ),
                    list(vec![
                        Item::new("Ascending", Event::Ascending(true)).checked(d.sort.ascending),
                        Item::new("Descending", Event::Ascending(false)).checked(!d.sort.ascending),
                    ])
                    .titled("Order"),
                ],
            ),
            Target::Move => Menu::new(
                "Move to Folder",
                vec![list(vec![
                    folder("Inbox", &HOME),
                    folder("Favorites", &STAR),
                    sub("Projects", &FOLDER, Target::Projects),
                ])],
            ),
            Target::Projects => Menu::new(
                "Projects",
                vec![list(vec![
                    folder("Design System", &SPARKLES),
                    folder("KitGallery", &IMAGE),
                    sub("Archive", &ARCHIVE, Target::Archive).destructive(),
                ])],
            ),
            Target::Archive => Menu::new(
                "Archive",
                vec![list(vec![
                    folder("Archive", &ARCHIVE),
                    action("Delete Permanently", &TRASH).destructive(),
                ])],
            ),
            Target::Deferred => {
                let loading = || Item::new("Loading…", Event::Back).icon(&CLOCK).disabled();
                Menu::new(
                    "Deferred Menu",
                    vec![
                        list(vec![if d.cached {
                            Item::new("Cached Result", Event::Cached)
                                .icon(&STAR)
                                .subtitle("Loaded once and reused")
                        } else {
                            loading()
                        }])
                        .titled("Cached"),
                        list(if d.due.is_some() {
                            vec![loading()]
                        } else {
                            vec![
                                Item::new(format!("Fresh Suggestion #{}", d.loads), Event::Fresh)
                                    .icon(&CLOCK),
                                action("Recent Contact", &USER),
                            ]
                        })
                        .titled("Uncached"),
                        list(vec![
                            Item::new("Clear Cached Result", Event::ClearCache)
                                .icon(&TRASH)
                                .destructive(),
                        ]),
                    ],
                )
            }
            Target::Scrolling => {
                let group = |header, name, n, icon| {
                    list(
                        (1..=n)
                            .map(|i| {
                                let title = format!("{name} {i}");
                                let checked = d.long.as_ref() == Some(&title);
                                Item::new(title, Event::Long(name, i))
                                    .icon(icon)
                                    .checked(checked)
                            })
                            .collect(),
                    )
                    .titled(header)
                };
                Menu::new(
                    "Scrolling Menu (20 Items)",
                    vec![
                        group("Bookmarks", "Bookmark", 7, &BOOKMARK),
                        group("Recent Files", "Recent Document", 7, &COPY),
                        group("Tags", "Tag Group", 6, &TAG),
                    ],
                )
            }
            Target::Leading | Target::Trailing => Menu::new(
                if self.target == Target::Leading {
                    "Leading Zone"
                } else {
                    "Trailing Zone"
                },
                vec![list(vec![
                    action("Inspect Point", &SEARCH)
                        .subtitle(format!("At ({:.0}, {:.0})", self.local[0], self.local[1])),
                    action("Copy Coordinates", &COPY),
                ])],
            ),
            Target::Grid => Menu::new(
                "Photo Grid",
                vec![list(vec![
                    Item::new("Add Photo", Event::Add).icon(&PLUS),
                    Item::new("Select All", Event::SelectAll).icon(&CHECK),
                    Item::new("Reset Grid", Event::ResetGrid).icon(&LIST),
                ])],
            ),
            Target::Photo(id) => d.grid.menu(id),
        };
        if !self.path.is_empty() {
            menu.back = Some(Event::Back);
        }
        menu
    }
}

impl State {
    fn close(&mut self) {
        self.popup = None;
        self.demo.due = None;
    }
    fn open(&mut self, popup: Popup, tx: &mut Tx) {
        self.close();
        if popup.target == Target::Deferred {
            let due = tx.clock() + 0.55;
            self.demo.due = Some(due);
            tx.wake_at(due);
        }
        let name = popup.target.name();
        self.demo.status = Some(if matches!(popup.target, Target::Grid | Target::Photo(_)) {
            format!("Presenting {name} (Collection View).")
        } else {
            format!("Opened {name} ({}).", popup.appearance())
        });
        self.popup = Some(popup);
    }
    fn choose(&mut self, event: Event) {
        let Some(popup) = self.popup.as_mut() else {
            return;
        };
        let kind = popup.appearance();
        let keep = matches!(
            event,
            Event::Reaction(_)
                | Event::Increment
                | Event::Decrement
                | Event::Notifications
                | Event::Mixed
                | Event::Nav("Keep Open")
        );
        let d = &mut self.demo;
        let nav = self.nav.current_mut();
        let status = match event {
            Event::Open(branch) => {
                popup.path.push(branch);
                return;
            }
            Event::Back => {
                if popup.path.pop().is_none() {
                    self.close();
                }
                return;
            }
            Event::Nav(title) | Event::NavSort(title) | Event::Recents(title) => {
                match event {
                    Event::Nav("Favorite") => nav.favorite = !nav.favorite,
                    Event::Recents(_) => nav.popup = title,
                    Event::NavSort(_) => nav.sort = title,
                    _ => {}
                }
                nav.last = Some(title.to_owned());
                if !keep {
                    self.close();
                }
                return;
            }
            Event::Report(title) => {
                let suffix = match popup.target {
                    Target::Waves => " on Waves card",
                    Target::Leading => " in Leading Zone",
                    Target::Trailing => " in Trailing Zone",
                    _ => "",
                };
                format!("Chose “{title}”{suffix} ({kind}).")
            }
            Event::Favorite => {
                d.waves.favorite = !d.waves.favorite;
                format!(
                    "{} Waves card ({kind}).",
                    if d.waves.favorite {
                        "Favorited"
                    } else {
                        "Unfavorited"
                    }
                )
            }
            Event::Pin => {
                d.waves.pinned = !d.waves.pinned;
                format!(
                    "{} Waves card ({kind}).",
                    if d.waves.pinned { "Pinned" } else { "Unpinned" }
                )
            }
            Event::Reaction(s) => {
                d.reaction = Some(s);
                format!("Palette selected “{s}” ({kind}).")
            }
            Event::Increment => {
                d.controls.count += 1;
                format!("Counter incremented to {} ({kind}).", d.controls.count)
            }
            Event::Decrement => {
                d.controls.count = d.controls.count.saturating_sub(1);
                format!("Counter decremented to {} ({kind}).", d.controls.count)
            }
            Event::Notifications => {
                d.controls.notifications = !d.controls.notifications;
                format!(
                    "Notifications {} ({kind}).",
                    if d.controls.notifications {
                        "enabled"
                    } else {
                        "disabled"
                    }
                )
            }
            Event::Mixed => {
                d.controls.mixed = match d.controls.mixed {
                    MenuState::Off => MenuState::Mixed,
                    MenuState::Mixed => MenuState::On,
                    MenuState::On => MenuState::Off,
                };
                format!("Mixed item set to {:?} ({kind}).", d.controls.mixed)
            }
            Event::Reset => {
                d.controls = LiveControls::default();
                format!("Reset live controls ({kind}).")
            }
            Event::Sort(field) => {
                d.sort.field = field;
                format!("Sort field set to {field} ({kind}).")
            }
            Event::Ascending(asc) => {
                d.sort.ascending = asc;
                format!(
                    "Sort order set to {} ({kind}).",
                    if asc { "Ascending" } else { "Descending" }
                )
            }
            Event::Folder(folder) => {
                d.sort.folder = folder;
                format!("Moved to “{folder}” ({kind}).")
            }
            Event::Unread => {
                d.sort.unread = !d.sort.unread;
                format!(
                    "Unread filter {} ({kind}).",
                    if d.sort.unread { "on" } else { "off" }
                )
            }
            Event::Flagged => {
                d.sort.flagged = !d.sort.flagged;
                format!(
                    "Flagged filter {} ({kind}).",
                    if d.sort.flagged { "on" } else { "off" }
                )
            }
            Event::Cached => "Chose “Cached Result” from DeferredMenuElement.".into(),
            Event::Fresh => format!("Chose “Fresh Suggestion #{}” ({kind}).", d.loads),
            Event::ClearCache => {
                d.cached = false;
                format!("Cleared cached deferred menu element ({kind}).")
            }
            Event::Long(label, n) => {
                let title = format!("{label} {n}");
                let message = format!("Chose “{title}” from scrolling menu ({kind}).");
                d.long = Some(title);
                message
            }
            Event::Add => {
                let id = d.grid.next;
                d.grid.photos.push(Photo {
                    id,
                    title: format!("Photo {id}"),
                    wallpaper: (id - 1) % 4,
                    favorite: false,
                    selected: false,
                });
                d.grid.next += 1;
                "Added a photo from Collection View background menu.".into()
            }
            Event::SelectAll => {
                for p in &mut d.grid.photos {
                    p.selected = true;
                }
                format!("Selected all {} photos.", d.grid.photos.len())
            }
            Event::ResetGrid => {
                d.reset_grid();
                self.close();
                return;
            }
            Event::FavoritePhotos | Event::Remove | Event::Duplicate | Event::Clear => {
                let Target::Photo(id) = popup.target else {
                    return;
                };
                d.grid.apply(id, event)
            }
        };
        d.status = Some(status);
        if !keep {
            self.close();
        }
    }
}

fn wallpaper(index: usize, w: f32, h: f32, p: Palette) -> El {
    crate::content::wallpaper(index, p.dark, w, h).a11y_hidden()
}

fn pill(title: &str, height: f32) -> El {
    row()
        .px(height - 16.0)
        .h(height)
        .center()
        .radius(height / 2.0)
        .fill(Color::BLACK.alpha(0.46))
        .child(label(title, 12.0, 650.0, Color::WHITE).truncate())
}

fn hero(w: f32, d: &Demo, p: Palette, expanded: bool) -> El {
    if expanded {
        let mut meta = String::from("3840 × 2160 · 12.4 MB");
        if d.waves.favorite {
            meta.push_str(" · Favorited");
        }
        if d.waves.pinned {
            meta.push_str(" · Pinned");
        }
        el().size(w, 276.0)
            .radius(22.0)
            .clip_rounded(22.0)
            .fill(p.secondary)
            .child(wallpaper(0, w, 196.0, p))
            .child(pill("Tap Preview to Open", 26.0).absolute(14.0, 14.0))
            .child(label("iPadOS Waves", 18.0, 700.0, p.ink).absolute(16.0, 208.0))
            .child(label(&meta, 13.0, 400.0, p.muted).absolute(16.0, 234.0))
    } else {
        el().size(w, 176.0)
            .radius(20.0)
            .clip_rounded(20.0)
            .child(wallpaper(0, w, 176.0, p))
            .child(
                el().absolute(0.0, 100.0)
                    .size(w, 76.0)
                    .fill(Color::BLACK.alpha(0.42)),
            )
            .child(pill(d.waves.badge(), 28.0).absolute(14.0, 14.0))
            .child(label("iPadOS Waves", 19.0, 700.0, Color::WHITE).absolute(16.0, 114.0))
            .child(
                label(
                    "Custom expanded preview · tap preview to open · drag to dismiss",
                    13.0,
                    400.0,
                    Color::WHITE.alpha(0.86),
                )
                .absolute(16.0, 140.0),
            )
    }
}

fn card(target: Target, w: f32, d: &Demo, p: Palette) -> El {
    let (g, accent, title, subtitle, status) = match target {
        Target::Palette => (
            &SPARKLES,
            if p.dark { "#db34f2" } else { "#cb30e0" },
            "Palette & Small Row",
            "Icon palette & compact 4-up actions",
            format!("Reaction: {}", d.reaction.unwrap_or("Heart")),
        ),
        Target::Live => (
            &BELL,
            if p.dark { "#ff9230" } else { "#ff8d28" },
            "Keep Open & States",
            "KeepsMenuPresented, On & Mixed checkmarks",
            format!(
                "Count: {} · {} · {:?}",
                d.controls.count,
                if d.controls.notifications {
                    "On"
                } else {
                    "Off"
                },
                d.controls.mixed
            ),
        ),
        Target::Organization => (
            &FOLDER,
            if p.dark { "#0091ff" } else { "#0088ff" },
            "Nested Submenus & Filters",
            "SingleSelection submenu, 3-level folder hierarchy & inline section headers",
            format!(
                "Sort: {} ({}) · {}{}{}",
                d.sort.field,
                if d.sort.ascending { "Asc" } else { "Desc" },
                d.sort.folder,
                if d.sort.flagged { " · Flagged" } else { "" },
                if d.sort.unread { " · Unread" } else { "" }
            ),
        ),
        Target::Deferred => (
            &CLOCK,
            if p.dark { "#00d2e0" } else { "#00c3d0" },
            "Deferred Elements",
            "Cached loads once; uncached reloads each open",
            format!("Uncached loads: {}", d.loads),
        ),
        Target::Scrolling => (
            &LIST,
            if p.dark { "#6d7cff" } else { "#6155f5" },
            "Scrolling Menu",
            "20 items across 3 sections exceeding 520 pt",
            format!("Selected: {}", d.long.as_deref().unwrap_or("None")),
        ),
        _ => return el(),
    };
    let h = if target == Target::Organization {
        148.0
    } else {
        162.0
    };
    let ink = c(accent);
    el().size(w, h)
        .radius(18.0)
        .continuous_corners()
        .fill(p.secondary)
        .label(format!("{title}, {status}"))
        .child(
            el().absolute(14.0, 14.0)
                .size(34.0, 34.0)
                .radius(10.0)
                .fill(ink.alpha(0.16))
                .center()
                .child(icon(g, 20.0).color(ink)),
        )
        .child(label(title, 15.0, 700.0, p.ink).absolute(14.0, 56.0))
        .child(
            label(subtitle, 12.0, 400.0, p.muted)
                .absolute(14.0, 79.0)
                .w(w - 28.0)
                .wrap(),
        )
        .child(
            label(&status, 12.0, 700.0, ink)
                .absolute(14.0, h - 35.0)
                .w(w - 28.0)
                .truncate(),
        )
}

fn tile(photo: &Photo, w: f32, h: f32, p: Palette) -> El {
    let mut view = el()
        .size(w, h)
        .clip_rounded(16.0)
        .radius(16.0)
        .label(photo.title.clone())
        .child(wallpaper(photo.wallpaper, w, h, p));
    if photo.selected {
        view = view
            .child(el().absolute(0.0, 0.0).size(w, h).fill(p.tint.alpha(0.28)))
            .child(
                el().absolute(w - 32.0, 8.0)
                    .size(24.0, 24.0)
                    .radius(12.0)
                    .fill(p.tint)
                    .center()
                    .child(icon(&CHECK, 15.0).color(Color::WHITE)),
            );
    }
    if photo.favorite {
        view = view.child(
            el().absolute(8.0, 8.0)
                .size(24.0, 24.0)
                .radius(12.0)
                .fill(Color::BLACK.alpha(0.42))
                .center()
                .child(icon(&HEART, 16.0).color(c("#ff2d55"))),
        );
    }
    view.child(
        pill(&photo.title, 24.0)
            .absolute(8.0, h - 32.0)
            .max_w(w - 16.0),
    )
}

impl Popup {
    fn expanded(&self, d: &Demo, w: f32, p: Palette) -> Option<(El, f32)> {
        let (content, h) = match self.target {
            Target::Waves => (hero(w, d, p, true), 276.0),
            Target::Photo(id) => (
                tile(
                    d.grid.photos.iter().find(|photo| photo.id == id)?,
                    w,
                    196.0,
                    p,
                ),
                196.0,
            ),
            Target::Organization => (card(self.target, w, d, p), 148.0),
            Target::Palette | Target::Live | Target::Deferred | Target::Scrolling => {
                (card(self.target, w, d, p), 162.0)
            }
            _ => return None,
        };
        Some((content, h))
    }

    pub(super) fn view<S: 'static>(
        &self,
        state: &State,
        get: Get<S>,
        cx: &Cx<S>,
        w: f32,
        h: f32,
        p: Palette,
    ) -> El {
        let menu = self.menu(state);
        let origin = cx.layout("uiui-presentation").unwrap_or_default();
        let mw = Menu::WIDTH;
        let mh = menu.height().min(520.0).min(h - 24.0);
        let pw = (w - mw - 44.0).clamp(160.0, 328.0);
        let expanded = if self.rich {
            self.expanded(&state.demo, pw, p)
        } else {
            None
        };
        let (x, y, bw, bh) = if let Some((_, ph)) = &expanded {
            let bw = pw + mw + 14.0;
            let bh = ph.max(mh);
            ((w - bw) / 2.0, (h - bh) / 2.0, bw, bh)
        } else {
            let [mut x, mut y] = self.anchor;
            if !matches!(self.target, Target::Recents | Target::Options) {
                x -= origin[0];
                y -= origin[1];
                if self.target == Target::Trailing {
                    x -= mw;
                }
            }
            (
                x.clamp(12.0, (w - mw - 12.0).max(12.0)),
                y.clamp(12.0, (h - mh - 12.0).max(12.0)),
                mw,
                mh,
            )
        };
        let mut group = el()
            .key("context-popup")
            .absolute(x, y)
            .offset(self.drag[0], self.drag[1])
            .size(bw, bh)
            .modal(true, move |s: &mut S| get(s).close())
            .modal_scope("uiui-presentation")
            .transition(Transition::scale(0.95).combined(Transition::opacity()))
            .motion(Spring::new(0.27, 0.0));
        if let Some((preview, ph)) = expanded {
            let target = self.target;
            group = group.child(
                preview
                    .key("context-preview")
                    .absolute(0.0, (bh - ph) / 2.0)
                    .role("button")
                    .label("Open preview")
                    .focusable(true)
                    .focus_ring(2.0, 2.0, p.tint)
                    .shadow(4.0, 28.0, Color::BLACK.alpha(0.18))
                    .on_drag(move |s: &mut S, drag, tx| {
                        let state = get(s);
                        if let Some(popup) = &mut state.popup {
                            match drag.phase {
                                Phase::Down => {}
                                Phase::Move => {
                                    tx.instant();
                                    popup.drag = [drag.dx, drag.dy];
                                }
                                Phase::Up if drag.dx.hypot(drag.dy) > 48.0 && !drag.cancelled() => {
                                    state.close()
                                }
                                Phase::Up => popup.drag = [0.0; 2],
                            }
                        }
                    })
                    .on_press(move |s: &mut S| {
                        let state = get(s);
                        let name = target.name();
                        state.demo.status = Some(if matches!(target, Target::Photo(_)) {
                            format!("Opened preview from Collection View ({name}).")
                        } else {
                            format!("Committed preview action on {name}.")
                        });
                        state.close();
                    }),
            );
        }
        group = group.child(
            menu.view(p.dark, h - 24.0, move |s: &mut S, e| get(s).choose(e))
                .absolute(bw - mw, (bh - mh) / 2.0),
        );
        let mut overlay = el()
            .absolute(0.0, 0.0)
            .size(w, h)
            .transition(Transition::opacity());
        if self.rich {
            overlay = overlay.fill(Color::BLACK.alpha(0.20)).backdrop_blur(6.0);
        }
        overlay.child(group)
    }
}

fn target<S: 'static>(view: El, key: &str, kind: Target, get: Get<S>, p: Palette) -> El {
    let show = move |s: &mut S, point: rune::PointerEvent, tx: &mut Tx, rich: bool| {
        let mut popup = Popup::compact(kind, [point.window_x, point.window_y]);
        popup.rich = rich;
        popup.local = [point.x, point.y];
        if kind == Target::Trailing {
            popup.local[0] += point.w * 2.0;
        }
        get(s).open(popup, tx);
    };
    let view = view
        .key(key)
        .role("button")
        .focusable(true)
        .focus_ring(2.0, 1.0, p.tint)
        .press_scale(0.985)
        .on_press_with(rune::Mods::CTRL, move |s: &mut S, tx: &mut Tx| {
            show(s, tx.press_point().unwrap_or_default(), tx, false)
        })
        .on_long_press(move |s: &mut S, point, tx| show(s, point, tx, true))
        .on_secondary_press_local(move |s: &mut S, point, tx| show(s, point, tx, false));
    if let Target::Photo(id) = kind {
        view.on_press(move |s: &mut S| {
            if let Some(photo) = get(s)
                .demo
                .grid
                .photos
                .iter_mut()
                .find(|photo| photo.id == id)
            {
                photo.selected = !photo.selected;
            }
        })
    } else {
        view.on_press(move |s: &mut S, tx: &mut Tx| {
            let point = tx.press_point().unwrap_or_default();
            show(s, point, tx, true);
        })
    }
}

fn grid<S: 'static>(d: &Demo, get: Get<S>, w: f32, p: Palette) -> El {
    let rows = d.grid.photos.len().div_ceil(2).max(1);
    let grid_h = rows as f32 * 126.0 + 46.0;
    let mut container = el().size(w, grid_h).fill(p.secondary).radius(18.0);
    let bg = el()
        .absolute(0.0, 0.0)
        .size(w, grid_h)
        .label("Photo grid menu");
    container = container.child(target(bg, "photo-grid", Target::Grid, get, p));
    let item_w = (w - 30.0) / 2.0;
    for (i, photo) in d.grid.photos.iter().enumerate() {
        let item = tile(photo, item_w, 116.0, p).absolute(
            10.0 + (i % 2) as f32 * (item_w + 10.0),
            10.0 + (i / 2) as f32 * 126.0,
        );
        container = container.child(
            target(
                item,
                &format!("photo-{}", photo.id),
                Target::Photo(photo.id),
                get,
                p,
            )
            .role("checkbox")
            .checked(photo.selected),
        );
    }
    container
}

fn zones<S: 'static>(w: f32, get: Get<S>, p: Palette) -> El {
    let mut strip = row().size(w, 104.0).fill(p.secondary).radius(18.0);
    for (i, (title, subtitle, color)) in [
        (
            "Leading Zone",
            "Left-aligned menu",
            c("#34c759").alpha(0.18),
        ),
        ("Disabled Zone", "Returns null\n(no menu)", p.fill),
        (
            "Trailing Zone",
            "Right-aligned menu",
            c("#ff2d55").alpha(0.18),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let face = col()
            .size(w / 3.0 - 16.0, 88.0)
            .fill(color)
            .radius(12.0)
            .center()
            .gap(4.0)
            .child(label(title, 13.0, 700.0, p.ink))
            .child(
                label(subtitle, 11.0, 400.0, p.muted)
                    .align(Align::Center)
                    .wrap(),
            );
        let area = el().size(w / 3.0, 104.0).center().child(face).label(title);
        let zone = match i {
            0 => target(area, "zone-leading", Target::Leading, get, p),
            2 => target(area, "zone-trailing", Target::Trailing, get, p),
            _ => {
                let decline = move |s: &mut S| {
                    get(s).demo.status =
                        Some("Middle zone returned null configuration (menu declined).".into())
                };
                area.key("zone-disabled")
                    .on_press(decline)
                    .on_secondary_press(move |s: &mut S, _, _| decline(s))
                    .on_long_press(move |s: &mut S, _, _| decline(s))
            }
        };
        strip = strip.child(zone);
    }
    strip
}

pub(super) fn demo<S: 'static>(
    state: &State,
    get: Get<S>,
    width: f32,
    height: f32,
    p: Palette,
) -> El {
    let d = &state.demo;
    let w = width - 40.0;
    let half = (w - 12.0) / 2.0;
    let status=d.status.as_deref().unwrap_or("Press and hold any card for a rich preview, or right-click / Control-click for a compact menu.");
    let notice = col()
        .w(w)
        .px(16.0)
        .py(14.0)
        .gap(4.0)
        .fill(p.secondary)
        .radius(16.0)
        .child(label("LAST CONTEXT MENU EVENT", 11.0, 700.0, p.muted).h(18.0))
        .child(
            label(status, 14.0, 400.0, p.ink)
                .role("status")
                .key("context-status")
                .w_full()
                .min_h(18.0)
                .wrap(),
        );
    let section = |title: &str| {
        col()
            .w(w)
            .gap(8.0)
            .child(label(title, 17.0, 700.0, p.ink).h(22.0).role("heading"))
    };
    let sample = |kind, key, width| target(card(kind, width, d, p), key, kind, get, p);
    let selected = d.grid.photos.iter().filter(|photo| photo.selected).count();
    let subtitle = if selected == 0 {
        "Tap items to multi-select, then hold or right-click a card or empty space.".to_string()
    } else {
        format!("{selected} selected — hold or right-click a selected card for batch menu.")
    };
    let list = col()
        .w(width)
        .px(20.0)
        .pt(16.0)
        .pb(32.0)
        .gap(24.0)
        .child(notice)
        .child(section("Rich Custom Preview & Standard Menu").child(target(
            hero(w, d, p, false).label("iPadOS Waves"),
            "context-waves",
            Target::Waves,
            get,
            p,
        )))
        .child(
            section("Element Layouts & Live States").child(
                row()
                    .gap(12.0)
                    .child(sample(Target::Palette, "context-palette", half))
                    .child(sample(Target::Live, "context-live", half)),
            ),
        )
        .child(section("Stacked Submenus & Single Selection").child(sample(
            Target::Organization,
            "context-submenus",
            w,
        )))
        .child(
            section("Deferred Loading & Scrolling").child(
                row()
                    .gap(12.0)
                    .child(sample(Target::Deferred, "context-deferred", half))
                    .child(sample(Target::Scrolling, "context-long", half)),
            ),
        )
        .child(section("Location-Aware Configuration").child(zones(w, get, p)))
        .child(
            section("Collection View Items")
                .child(
                    p.button("Reset Grid", 12.0)
                        .key("reset-grid")
                        .size(106.0, 30.0)
                        .fill(p.fill)
                        .radius(15.0)
                        .absolute(w - 106.0, 0.0)
                        .on_press(move |s: &mut S| get(s).demo.reset_grid()),
                )
                .child(label(&subtitle, 12.0, 400.0, p.muted).h(18.0))
                .child(grid(d, get, w, p)),
        );
    col()
        .size(width, height)
        .key("context-scroll")
        .scroll(ScrollSpec::default())
        .child(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn mounted() -> Runtime<State> {
        let mut rt = Runtime::new(
            State::default(),
            |s, cx| preview("Context Menu", s, cx, |s| s, 880.0, 636.0),
            (880.0, 636.0),
            Env::new(false, 1.0),
        );
        rt.poll = Some(poll);
        rt.frame(0.0);
        rt
    }

    fn wait(rt: &mut Runtime<State>, frames: usize) {
        for _ in 0..frames {
            rt.frame(1.0 / 60.0);
        }
    }

    fn dismiss(rt: &mut Runtime<State>) {
        rt.pointer_down(840.0, 625.0);
        rt.pointer_up(840.0, 625.0);
        wait(rt, 25);
        assert!(rt.state.popup.is_none());
    }

    #[test]
    fn deferred_loads_only_complete_while_presented() {
        let mut rt = mounted();
        rt.wheel(400.0, 400.0, -530.0);
        wait(&mut rt, 50);
        rt.click("context-deferred");
        wait(&mut rt, 20);
        assert!(!rt.state.demo.cached);
        dismiss(&mut rt);
        assert_eq!(rt.state.demo.loads, 0);
        rt.click("context-deferred");
        wait(&mut rt, 35);
        assert!(rt.state.demo.cached);
        dismiss(&mut rt);
        rt.click("context-deferred");
        assert!(rt.state.demo.cached);
        wait(&mut rt, 35);
        assert_eq!(rt.state.demo.loads, 2);
        rt.click("menu-Clear Cached Result");
        assert!(!rt.state.demo.cached);
    }

    #[test]
    fn long_menu_scroll_is_independent_of_the_gallery() {
        let mut rt = mounted();
        rt.wheel(400.0, 400.0, -530.0);
        wait(&mut rt, 50);
        rt.click("context-long");
        wait(&mut rt, 30);
        let scroll = rt.scroll_offset_f64("context-scroll");
        rt.wheel(600.0, 350.0, -900.0);
        wait(&mut rt, 60);
        rt.click("menu-Tag Group 6");
        assert_eq!(rt.state.demo.long.as_deref(), Some("Tag Group 6"));
        assert_eq!(rt.scroll_offset_f64("context-scroll"), scroll);
    }

    #[test]
    fn rich_preview_commits_on_tap() {
        let mut rt = mounted();
        rt.click("context-waves");
        rt.click("context-preview");
        assert_eq!(
            rt.state.demo.status.as_deref(),
            Some("Committed preview action on Waves card.")
        );
        assert!(rt.state.popup.is_none());
    }

    #[test]
    fn secondary_click_and_hold_have_distinct_presentations() {
        let mut rt = mounted();
        rt.secondary_down(50.0, 200.0);
        rt.secondary_up(50.0, 200.0);
        rt.frame(0.016);
        assert!(!rt.state.popup.as_ref().expect("compact menu").rich);
        dismiss(&mut rt);
        rt.pointer_down(70.0, 425.0);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.popup.as_ref().expect("rich menu").rich);
        rt.pointer_up(70.0, 425.0);
        rt.frame(0.016);
        assert_eq!(
            rt.state
                .popup
                .as_ref()
                .expect("held menu stays open")
                .target,
            Target::Palette
        );
    }

    #[test]
    fn photo_commands_use_batch_only_when_target_is_selected() {
        let mut rt = mounted();
        rt.wheel(380.0, 400.0, -1000.0);
        for _ in 0..50 {
            rt.frame(1.0 / 60.0);
        }
        rt.click("photo-1");
        rt.click("photo-3");
        let grid = &mut rt.state.demo.grid;
        assert_eq!(grid.items(1).count(), 2);
        assert_eq!(grid.items(2).count(), 1);
        grid.apply(1, Event::Duplicate);
        assert_eq!(grid.photos.len(), 6);
        assert_eq!(grid.photos[5].title, "Circles Pink Copy");
        assert!(!grid.photos[5].selected);
        grid.apply(1, Event::Remove);
        assert_eq!(grid.photos.len(), 4);
        assert!(!grid.photos.iter().any(|photo| photo.selected));
    }
}
