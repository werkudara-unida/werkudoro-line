# Read the docs locally

You're reading them on the internet right now. To browse offline (or preview
your changes before pushing), build the site with MkDocs Material.

## TL;DR

```sh
uv sync                          # install mkdocs-material into .venv
just docs                        # serve at http://127.0.0.1:8000
# or: uv run mkdocs serve -f docs/mkdocs.yml -a 127.0.0.1:8000
```

`just docs` invokes `uv run mkdocs serve`, which uses the project's
locked Python environment — no `pip install` needed. Files rebuild live
as you save.

## Building the static site

```sh
just docs-build
# output goes to ./site/
```

Deploy by copying `site/` to any static host (GitHub Pages, Netlify, etc.).

## Structure

Each section lives in its own folder under `docs/`:

```
docs/
├── index.md                 Home page
├── getting-started/         Setup walkthrough
├── roadmap/                 Phase-by-phase plan
├── architecture/            How modules fit together
├── hardware/                BOM, wiring, safety
├── control/                 PID, track format, calibration
├── sim/                     Wokwi / Webots guides
├── reference/               Wire protocol, config, glossary
└── adr/                     Architecture Decision Records
```

If you add a new page, remember to add it to `nav:` in
[`docs/mkdocs.yml`](https://github.com/<owner>/werkudoro-line/blob/main/docs/mkdocs.yml).