use super::{Gallery, content, effects, feedback, presentation, selection, standard};
use rune::{Cx, El};

pub struct Page {
    pub slug: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub preview: fn(&Gallery, &mut Cx<Gallery>, f32, f32) -> El,
}

macro_rules! catalog {
    ($(($slug:literal, $title:literal, $module:ident, $description:literal)),+ $(,)?) => {
        pub static PAGES: &[Page] = &[$(
            Page {
                slug: $slug,
                title: $title,
                description: $description,
                preview: |s,cx,w,h| $module::preview($title, &s.$module, cx, |s| &mut s.$module, w,h),
            },
        )+];
        pub static SCENES: &[Scene] = &[$(
            ($slug, |s| s.page = PAGES.iter().position(|p|p.slug==$slug).unwrap()),
        )+];
    };
}

type Scene = (&'static str, fn(&mut Gallery));

catalog! {
    ("tab-bar", "Tab Bar", effects, "Tap a tab, or hold and drag the selection lens."),
    ("segmented-control", "Segmented Control", selection, "Selection, disabled segments, sizing and momentary interaction."),
    ("switch", "Switch", effects, "Tap or drag. Left: enabled off/on. Right: disabled off/on."),
    ("liquid-lens", "Liquid Lens", effects, "Shared liquid material in switches and the tab bar. Hold and drag to lift."),
    ("control-flex", "Control & Flex", feedback, "Press and drag to inspect deformation and spring recovery."),
    ("image-view", "Image View", content, "iPadOS wallpaper: resize, aspect fit and aspect fill (left to right)."),
    ("view", "View", content, "Hierarchy, corner radii and clipping. Left allows its child to overflow."),
    ("button", "Button", selection, "Stateful titles, configurations, selection toggles and disabled appearance."),
    ("text", "Text", content, "Native text layout: multilingual runs, wrapping, truncation and baselines. Resize to reflow."),
    ("scroll-view", "Scroll View", content, "Drag vertically, or swipe the horizontal pages. Grab a moving scroll to interrupt it."),
    ("navigation", "Navigation", presentation, "Push and pop pages. Preview Back lets you inspect progress, finish, or cancel."),
    ("collection-view", "Collection View", content, "Compositional layout: swipe the centered carousel, scroll past the pinned headers, tap to select."),
    ("alert", "Alert", presentation, "Present alerts with one to three actions, and preferred, destructive and disabled actions."),
    ("slider", "Slider", standard, "Drag the glass thumb, inspect Control Center platter blur, tinting and value icons."),
    ("visual-effect", "Visual Effect", effects, "All system, light, dark and classic blur materials, vibrancy hierarchy, and liquid glass over live wallpapers."),
    ("progress-view", "Progress View", feedback, "Animated determinate progress in default and bar styles with custom track and fill tints."),
    ("activity-indicator", "Activity Indicator", feedback, "Indeterminate 8-spoke spinner in medium and large styles with color overrides and playback."),
    ("stepper", "Stepper", standard, "Increment and decrement values with wrapping, autorepeat acceleration and disabled states."),
    ("page-control", "Page Control", standard, "Interactive capsule page dots with prominent platters, tap stepping and continuous scrubbing."),
    ("pointer", "Pointer", feedback, "Mouse and trackpad: pointer effects and shapes, regions, bar buttons, wheel scrolling, pinch, secondary click and pointer lock."),
    ("picker-view", "Picker View", selection, "Choose a column count and row style, then spin a wheel or tap a row."),
    ("context-menu", "Context Menu", presentation, "Long-press or right-click targets for rich previews, compact menus, layouts, submenus, deferred loading and collection items."),
}
