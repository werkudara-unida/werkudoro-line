# Sharing tracks between sims

Wokwi and Webots are very different simulators, but they should run the
*same* track. We enforce this by:

1. Tracks are defined in [the `werk-track` Rust crate](https://github.com/<owner>/werkudoro-line/tree/main/werk-track).
2. Both sims import that crate (or the rendered artefacts it produces).
3. There is exactly one source of truth per track.

## The data path

```mermaid
flowchart LR
  JSON["track.json<br/>or Rust demo_loop()"] --> WERK["werk-track crate"]
  WERK --> RASTER["rasterize(width, height)<br/>-> Vec<bool>"]
  WERK --> SVG["to_svg(scale) <br/>-> String"]
  RASTER  --> WOKWI["Wokwi<br/>floor texture PNG"]
  RASTER  --> WEBOTS["Webots<br/>floor texture + walls"]
  SVG     --> STAT["station/static/track.svg<br/>(UI preview)"]
```

## Authoring a track

Two ways:

1. **In Rust** (good for programmatic / demo tracks): add a method to
   `werk-track/src/lib.rs` like `pub fn my_track() -> Track { … }`.
2. **As JSON** (good for human-authored tracks): write a file under
   `sim/wokwi/tracks/<name>.json` and load it with `serde_json::from_str`.

See [track format](../control/track-format.md) for the field reference.

## Exporting to Wokwi

The Wokwi floor is a flat plane with a PNG texture. To generate it:

1. `Track::rasterize(1024, 1024)` → `Vec<bool>`.
2. Pack into a `gray8` image: `0` where `true` (line), `255` where `false`.
3. Encode as PNG (Phase 1 helper crate: `image`).
4. Place the file under `sim/wokwi/tracks/<name>.png`.
5. Update `sim/wokwi/diagram.json` to load the new texture.

(Phase 1 will add a one-liner helper: `werk-track --out sim/wokwi/tracks/loop.png`.)

## Exporting to Webots

Same raster, but Webots wants the texture in `protos/.../textures/`. We
also *add walls* along both edges of the line for maze tracks — done by
walking each `Primitive` and emitting `Solid { geometry: Box { … } }`
children into the `.wbt` file.

## Editing the SVG preview

The station dashboard shows an SVG of the current track at
`track.svg`. Run the Webots controller once (or a small CLI) and it'll
regenerate the SVG into `station/static/track.svg`. The dashboard UI can
include it as `<img src="/track.svg">`.

## Verifying the same in both

A small integration test in `werk-track/tests/`:

- Loads `demo_loop`.
- Renders it to SVG.
- Rasterizes it.
- Both outputs should have non-empty "line" content.
- (Future) compares the raster's bounding box to the SVG's — they must
  match within a tolerance.

Helps us catch render-vs-rasterise drift early.