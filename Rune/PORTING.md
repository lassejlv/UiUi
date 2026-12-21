# UiUi for Rune

The crate contains reusable Rune controls, a desktop port of the 22 previews in
[`GalleryScene.cpp`](../KitGallery/Darwin/KitGallery/Gallery/GalleryScene.cpp), and a separate interactive recreation of the [cover](../Documentation/Images/UiUi.webp). The cover is drawn with the same controls as the gallery. Neither executable links C++, IPR or a web view.

## Run

Run from `Rune/` with rustup. The toolchain file selects Rust 1.99.1. The three Rune dependencies use `anomalyco/rune` revision `1e5d03304502a6ab1e0d1896f06fcc160400852f` without patches.
On Ubuntu install `libwayland-dev libxkbcommon-dev libxkbcommon-x11-0` and a Vulkan driver (`mesa-vulkan-drivers` works for software rendering).

```sh
cargo run --locked
cargo run --locked --example cover
cargo run --locked --example cover -- --scene rest
cargo run --locked -- --list-scenes
cargo run --locked -- --scene visual-effect --theme dark --scale 2 --snap target/materials.png
```

Scroll the sidebar to reach every preview. **Reset Preview** recreates the active page, including its scroll state. In the cover example, the three glass lenses start lifted as in the reference. The surrounding icon buttons toggle their selected state; they don't open platform services.

## Component map

| UiUi views and interactions | Rust module | Behavior exercised |
| --- | --- | --- |
| Switch, Slider, Stepper, Page Control, Tab Bar | [controls](src/controls.rs) | Pointer capture, range and keyboard adjustments, cancellation, wrapping, autorepeat, paging and selection |
| Button, Segmented Control, Picker View | [selection](src/selection.rs) | Configurations, disabled and momentary items, variable widths, column choices and wheel snapping |
| Visual Effect, Liquid Lens | [effects](src/effects.rs), [glass](src/glass.rs) | Blur, vibrancy, paired glass, adjustable spacing and live backdrop refraction |
| Progress View, Activity Indicator, Control & Flex, Pointer | [feedback](src/feedback.rs) | Playback, flex, hover regions, nested scroll, zoom, rotation, pointer lock |
| View, Image View, Text, Scroll View, Collection View | [content](src/content.rs) | Clipping, image fit, rich text, paging, sticky headers, selection and swipe actions |
| Navigation, Alert, Context Menu | [presentation](src/presentation.rs) | Interactive pop, action ordering, cancellation, nested menus, previews and deferred results |

The crate uses core Rune. Keep control state in the parent and provide a stable key and a mutable state accessor. For example:

```rust
use rune::{Cx, El};
use uiui_rune::controls::Switch;

struct Settings {
    notifications: Switch,
}

fn view(s: &Settings, cx: &mut Cx<Settings>) -> El {
    s.notifications.view("notifications", "Notifications", cx.system_dark(),
        |s: &mut Settings| &mut s.notifications)
}
```

Initialize the field with `Switch::new(false)`. Read `notifications.on` for its committed value.
Install `glass::GlassCompositor::default()` with `App::compositor` to draw the GPU lenses.
Wire `Stepper::poll` into `AppSpec::poll` for autorepeat. The [gallery](src/main.rs) also polls momentary selection, picker settling and deferred menu actions. The [cover](examples/cover.rs) is a smaller example of wiring controls without the gallery.

## Fidelity and scope

- The port follows the gallery's point measurements and interaction model, not the entire UIKit-style framework or its ABI. Rune handles layout, input, text and spring integration. This is not a replacement for the C++ host, diffable data source, gesture recognizer engine or mobile platform adapters.
- The original wallpaper JPEGs are optional and ignored by Git. Place the files named in [KitGallery.json](../KitGallery/Resources/KitGallery.json) under `KitGallery/Resources/KitGallery/Wallpapers/` before launching the gallery to use them. Missing files use cached procedural artwork so the material samples have a backdrop.
- Icons use original vector drawings instead of Apple system symbol outlines. Fonts, glass optics, vibrancy, pointer shapes, drag projection and picker settling can differ from IPR. The collection swipe reveals Delete rather than automatically committing a full swipe. No platform haptics are synthesized.
- `--snap`, `--tree` and `--script` are available in debug builds. Add `--features tooling` for a release build with those flags.

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
cargo build --locked --all-targets
target/debug/uiui-rune --script scripts/controls.json --at mark:end --scale 2 \
  --snap target/controls.png --tree target/controls.json
target/debug/examples/cover --theme light --scale 2 --snap target/cover.png
```

The C++ suites test the original engine, not the KitGallery pages. The Rune tests characterize the previews directly: [control gestures](tests/controls.rs), per-module runtime tests, and [gallery navigation, reset and minimum-size layout](src/main.rs). The script exercises tab selection, dragging, switch toggling, reset and slider adjustment.
