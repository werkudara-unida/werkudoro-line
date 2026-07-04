# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial monorepo skeleton:
  - PlatformIO firmware scaffold for ESP32-S3 (`firmware/`).
  - Wokwi diagram + track fixture (`sim/wokwi/`).
  - Webots world placeholder + Rust controller scaffold (`sim/webots/`).
  - Rust workspace: `protocol` crate, `werk-track` crate, `station` (axum) crate.
  - MkDocs Material docs site with architecture, BOM, wiring, protocol,
    PID tuning, roadmap, and ADRs.
  - CI workflow: build firmware, `cargo test` all crates, build docs.
  - Issue/PR templates, markdownlint config, pre-commit config, Justfile.

[Unreleased]: https://github.com/<owner>/werkudoro-line/compare/HEAD