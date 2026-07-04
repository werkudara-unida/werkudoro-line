# `werk-track` crate — track model shared by Wokwi & Webots.

A small library for defining, generating, rasterising and rendering line-tracer
tracks. Both simulations import this crate so a track defined once looks the
same in Wokwi (as an SVG fixture) and in Webots (as walls + a textured floor
patch).

See [`docs/track-format.md`](../docs/track-format.md) for the user-facing
format. This README is the developer note.

## Why a separate crate?

- Keeps the `station` binary small (no track rendering in the dashboard UI).
- Lets the Webots controller link without pulling in `axum`.
- Gives us one place to unit-test pure geometry.

## Architecture

```
                +-------------------+
   track.yaml ->|  load()           |--> Track
                +-------------------+
                          |
              +-----------+-----------+
              v                       v
        rasterize(width,height)   to_svg()
              |                       |
              v                       v
        2D grid [0..N][0..M]      <svg>...</svg>
              |
              v
          to_wokwi_floor()
          to_webots_world()
```