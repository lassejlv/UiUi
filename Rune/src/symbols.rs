use rune::Icon;

macro_rules! symbol {
    ($name:ident, $path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("uiui-", stringify!($name)),
            view: 24.0,
            body: $path,
        };
    };
}

symbol!(
    HOME,
    r#"<path d="M1 11.5 11.4 2q.6-.5 1.2 0L17 6V4h2.6v4.4l3.4 3.1" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.9"/><path d="M3.2 12 12 4.1 20.8 12v8q0 2-2 2h-4v-7H9.2v7h-4q-2 0-2-2Z"/>"#
);
symbol!(
    SEARCH,
    r#"<g stroke="currentColor" stroke-width="2.2" fill="none"><circle cx="10.1" cy="10.1" r="8"/><path d="m16 16 6 6" stroke-linecap="round" stroke-width="2.7"/></g>"#
);
symbol!(
    PROFILE,
    r#"<circle cx="12" cy="12" r="10.1" stroke="currentColor" stroke-width="2" fill="none"/><ellipse cx="12" cy="10" rx="3.8" ry="4.1"/><path d="M4.5 19.2C6 14 18 14 19.5 19.2Q12 26 4.5 19.2"/>"#
);
symbol!(
    PLUS,
    r#"<path d="M3 12h18M12 3v18" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#
);
symbol!(
    MINUS,
    r#"<path d="M3 12h18" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#
);
symbol!(
    STAR,
    r#"<path d="M14 7Q15 14 22 15Q15 16 14 23Q13 16 6 15Q13 14 14 7M6 3Q6 7 10 7Q6 8 6 11Q5 8 2 7Q5 7 6 3M11 0Q11 2.5 14 3Q11 3 11 6Q11 3 8 3Q11 2.5 11 0"/>"#
);
symbol!(
    PHOTO,
    r#"<rect x="1" y="3.5" width="22" height="17" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="7.6" cy="9.9" r="2.4"/><path d="m1 18 4-3.5q1-1 2 0l2 2 5-4.5q1-1 2 0l7 6v2H1Z"/>"#
);
symbol!(
    WAVE,
    r#"<path d="M2 10v4M6 5v14M10 1v22M14 7v10M18 3.5v17M22 9v6" stroke="currentColor" stroke-linecap="round" stroke-width="1.9"/>"#
);
symbol!(
    SHARE,
    r#"<path d="M8 8H6q-3 0-3 3v9q0 3 3 3h12q3 0 3-3v-9q0-3-3-3h-2M12 16V1m-4 4 4-4 4 4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#
);
symbol!(
    HEART,
    r#"<path d="M12 22C-7 10 4-3 12 6C20-3 31 10 12 22Z" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-width="2"/>"#
);
symbol!(
    MORE,
    r#"<circle cx="3.5" cy="12" r="2.4"/><circle cx="12" cy="12" r="2.4"/><circle cx="20.5" cy="12" r="2.4"/>"#
);
symbol!(
    BOOKMARK,
    r#"<path d="M5.5 22.5V4Q5.5 1.5 8 1.5h8q2.5 0 2.5 2.5v18.5L12 17Z" stroke="currentColor" stroke-linejoin="round" stroke-width="1.9" fill="none"/>"#
);
symbol!(
    DIM,
    r#"<g stroke="currentColor" stroke-width="1.9" stroke-linecap="round" fill="none"><circle cx="12" cy="12" r="5"/><path d="M12 2v.1M12 22v-.1M2 12h.1M22 12h-.1M5 5l.1.1M19 5l-.1.1M5 19l.1-.1M19 19l-.1-.1"/></g>"#
);
symbol!(
    BRIGHT,
    r#"<circle cx="12" cy="12" r="5.5"/><path d="M12 1v2.5M12 23v-2.5M1 12h2.5M23 12h-2.5M4.2 4.2 6 6M19.8 4.2 18 6M4.2 19.8 6 18M19.8 19.8 18 18" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#
);
symbol!(QUIET, r#"<path d="M4 8h4l6-5v18l-6-5H4Z"/>"#);
symbol!(
    LOUD,
    r#"<path d="M1 8h4l6-5v18l-6-5H1Z"/><path d="M14 9q3 3 0 6M17 6q5 6 0 12M20 3q6 9 0 18" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.7"/>"#
);
