# Install toolchain

You need **Rust**, **uv**, and **just**. Optional but recommended: **git**.

We use [uv](https://docs.astral.sh/uv/) (a fast Python package manager from
Astral) to manage all Python-side tools — MkDocs (this docs site),
PlatformIO (firmware), markdownlint, pre-commit. One `uv sync` and you have
them all.

## TL;DR

```sh
# 1. Rust (rustup manages toolchains)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 2. uv (Python env manager) — one of these
curl -LsSf https://astral.sh/uv/install.sh | sh    # macOS / Linux
# or: winget install astral-sh.uv                   # Windows

# 3. just (task runner)
cargo install just
```

## Detailed steps

=== "Linux / macOS (shell)"

    ```sh
    # Rust
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source "$HOME/.cargo/env"

    # uv
    curl -LsSf https://astral.sh/uv/install.sh | sh
    source "$HOME/.local/bin/env"  # or restart your shell

    # just
    cargo install just
    ```

=== "Windows (PowerShell + winget)"

    ```powershell
    winget install Rustlang.Rustup
    winget install astral-sh.uv
    winget install Casey.Just
    ```

=== "macOS (Homebrew)"

    ```sh
    brew install rustup-init uv just
    rustup-init -y
    ```

## Verify

```sh
rustc --version    # 1.75 or newer
cargo --version
uv --version
just --version
```

If any command is missing, check that its install directory is on your
`PATH`. On Linux that's usually `~/.local/bin` and `~/.cargo/bin`.

## Next: sync Python tools

Once `uv` is installed, run **once** from the repo root:

```sh
uv sync
```

This creates a `.venv/` folder with `mkdocs`, `platformio`,
`markdownlint`, and `pre-commit` ready to go. `just` recipes use
`uv run <tool>` automatically, so you never have to manually activate
the venv.

To install the pre-commit hooks (so lint runs on every commit):

```sh
just setup
# or: uv run pre-commit install
```