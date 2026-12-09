# Changelog

All notable changes to **17track-sdk-rust** (`api/v1.0` — Deprecated (Tracking API 1.0)) are documented in this file.

Versioning follows `API_MAJOR.API_MINOR.SDK_PATCH`:
- `MAJOR.MINOR` matches the 17TRACK API version (`v1.0`).
- `PATCH` increments for backwards-compatible SDK bug fixes, serialization improvements, and documentation updates.

## [v1.0.0] - 2026-12-09

- Official release for **Deprecated (Tracking API 1.0)** (`/track/v1`).
- Includes strongly typed request/response models, automatic retries for transient `429`/`5xx` errors, typed API exceptions, and constant-time SHA-256 webhook signature verification.
- Aligned `cacheLevel` on `/getRealTimeTrackInfo` to integer (`0` = Standard, `1` = Instant) matching the live 17TRACK backend.
- Verified with bilingual README documentation (`README.md` & `README.zh-CN.md`) and automated GitHub Actions CI/publish workflows.
