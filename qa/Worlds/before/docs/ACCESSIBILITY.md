# UNFOUND — Accessibility 2.0 Guide (`X50`)

UNFOUND includes full Accessibility 2.0 controls in **Settings** (`uf_save::Settings`, exposed in `crates/uf_game/src/interface.rs`):

## Visual & Sensory Controls
- **Quality & Render Scale:** Presets `Low` (`75%` internal, 60 fps target / 30 fps floor), `Medium` (`85%`), `High` (`100%`) plus fine `50%..100%` slider and **Adaptive resolution** (`MX-79` dynamic scaler).
- **Reduced flicker (`calm: bool`):** Dampens rapid luminance changes, disables unsafe portal/anomaly flashes, and filters hazardous dynamic world events (`events::active_event` falls back to `EV-073 Quiet Window` for any event with `!calm_safe` or `flash_hz > 2.0`).
- **Anomaly intensity (`0%..100%`):** Scales distortion, silhouette warps, and optical anomaly strength continuously without breaking puzzle or portal readability.
- **High contrast HUD (`high_contrast: bool`):** Raises UI row highlight alpha (`0.22`) and forces full white foreground labels on menu entries for legibility.
- **Color assist (`vision: u8`):** `Off`, `Cyan shift`, or `Muted` palette assist applied in `shaders/post.wgsl`.
- **Head movement (`bob: 0%..100%`):** Reduces or disables first-person view bobbing and sway.

## Narrative, Audio & Comfort Modes
- **Subtitle size (`70%..160%`) & Subtitle background (`caption_box: bool`):** Resizes English captions and adds a high-contrast backing plate.
- **Independent Audio Sliders:** `Master volume`, `Music`, and `Ambience`.
- **Presence mode (`presence_mode: u8`):** Switches crowd/inhabitant density and interaction pace (`Observer`, `Gentle`, `Grounded`).
- **Randomness mode (`randomness_mode: u8`):** `Personal`, `Shared`, or `Pure chaos` anomaly/world synthesis distribution (`X46` / `MX-70`).
- **Real visual preset (`real_preset: bool`):** Toggles the physically grounded lighting & tone calibration alongside the 24 stylized passes.
- **Full Key Remapping:** All 11 movement/action bindings (`Forward`, `Back`, `Left`, `Right`, `Jump / Rise`, `Run`, `Crouch / Dive`, `Interact`, `Atlas`, `Photo mode`, `Find threshold`) are remappable and gamepad-ready via `gilrs`.
