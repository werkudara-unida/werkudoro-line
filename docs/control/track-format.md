# Track format

A *track* is the surface the robot drives on. We define tracks as data so
the same track can be loaded by both Wokwi and Webots — and also rendered as
an SVG you can print.

## TL;DR

A track is a JSON document (YAML support planned, see TODO at the bottom)
with a list of primitives — straight lines + circular arcs. Phase 2 will add
bezier curves and obstacles.

```json
{
  "name": "demo-loop",
  "width_mm": 18,
  "length_mm": 1500,
  "primitives": [
    { "type": "line", "ax": 250, "ay": 750, "bx": 1250, "by": 750, "width_mm": 18 },
    { "type": "line", "ax": 250, "ay": 250, "bx": 1250, "by": 250, "width_mm": 18 },
    { "type": "arc",  "cx": 1250, "cy": 500, "r": 250,
      "start_rad": -1.5708, "sweep_rad": 3.1416, "width_mm": 18 },
    { "type": "arc",  "cx":  250, "cy": 500, "r": 250,
      "start_rad":  1.5708, "sweep_rad": 3.1416, "width_mm": 18 }
  ]
}
```

## Fields

| Field | Type | Meaning |
|---|---|---|
| `name`        | string     | Display name. |
| `width_mm`    | float      | Default line width if a primitive omits it. |
| `length_mm`   | float      | Physical extent (largest dimension); used to scale rasterisation. |
| `primitives`  | list       | Strokes that compose the line. See below. |

## Primitives

### `line`

Straight line from `(ax, ay)` to `(bx, by)`, with optional `width_mm`.

### `arc`

Circular arc centred at `(cx, cy)`, radius `r`, starting at angle
`start_rad` (radians, math convention — 0° is +x, CCW) and sweeping by
`sweep_rad`. Positive `sweep_rad` = counterclockwise. Optional `width_mm`.

## How it's used

The Rust crate [`werk-track`](https://github.com/<owner>/werkudoro-line/tree/main/werk-track)
defines `Track` and `Primitive` with `serde`. Anyone can load the same JSON
file:

- Wokwi: the firmware sees the line via the (future) virtual IR sensor
  array, which queries the rasterised grid.
- Webots: the controller writes the rasterised grid as a floor texture
  PNG.
- The station: future use for "track preview" in the UI.

## Rasterisation

`Track::rasterize(width, height)` produces a `Vec<bool>` (row-major) where
`true` means "this pixel is black line". The pixel resolution is up to you;
256×256 is enough for sim, 1024×1024 for nice printouts.

## Rendering to SVG

`Track::to_svg(scale)` draws the track with Y flipped so the SVG looks like
a top-down view (origin top-left). The Webots controller writes this SVG
into `station/static/track.svg` so you can preview the current track in the
dashboard.

## Designing a new track

1. Sketch it on paper — coordinates are millimetres from the bottom-left
   corner.
2. Write the JSON into `sim/wokwi/tracks/<name>.json`.
3. Load it from Wokwi / Webots / the station (helpers land in Phase 1).
4. Print the SVG at scale `1.0` (1 mm per pixel) to get a physical copy.

For Phase 4 we'll add YAML authoring (friendlier than JSON) and a tiny
"TUI editor" for sketching tracks interactively.

## Why not just use a PNG image?

Because:

- It's editable as text (you can `git diff` a track).
- Lines and arcs can be analytically rasterised at any resolution for any
  sim.
- It's easy to programmatically generate tracks for fuzz-testing the
  algorithm.