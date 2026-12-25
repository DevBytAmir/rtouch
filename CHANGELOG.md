# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.0] - 2026-12-25

### Added

- `resolve_times` and `touch_file_at` in the library, to pick the new times once and apply them to many files.
- End-to-end tests that run the `rtouch` binary: several files, a failing file, `-c`, conflicting flags, a bad date and no file at all.
- A short recording of rtouch in use at the top of the README (`docs/demo.gif`), made with `docs/demo.tape`.

### Changed

- A bad date or an unreadable reference file is reported once instead of once per file, and every file gets exactly the same time, like `touch`.
- The `-d` and `-r` tests check the exact access and modification times that were set, not only that the file exists.

### Fixed

- A `--date` without a time zone, such as `2024-12-25 12:00:00`, is now read as local time, like `touch -d`. It was read as UTC.
- The 1.0.0 entry named `--access-only` and `--modify-only`; the flags are `-a` and `-m`.

## [1.0.0] - 2026-01-03

### Added
- Initial release.
- File creation functionality.
- Timestamp updates for access and modification times.
- `--no-create` flag to skip file creation.
- `-a` flag to update only access time.
- `-m` flag to update only modification time.
- `--reference` option to copy timestamps from another file.
- `--date` option for setting specific timestamps.
- Date parsing for `YYYY-MM-DD HH:MM:SS` format.
- Date parsing for RFC 3339 / ISO 8601 format.
- Typed error handling with detailed messages.
- Cross-platform support.
- Pre-built binaries for Linux, macOS and Windows, on x86_64 and ARM64, attached to each release.
- Library API for programmatic use.
- Command-line interface.
- Test suite covering core functionality.

[Unreleased]: https://github.com/DevBytAmir/rtouch/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/DevBytAmir/rtouch/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/DevBytAmir/rtouch/releases/tag/v1.0.0
