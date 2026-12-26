# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `libeuphoria-recall`: ranking for short notes kept in any storage, with Arabic and Hindi handling, pinned notes and a
  fixed order for equal ones.
- `libeuphoria search --jev`: Jev, a hosted model, picks among the matches. Off unless asked for; it sends the query and
  up to 50 notes to TypeSafe.

## [0.0.1] - 2026-12-25

### Added

- Initial Libeuphoria source release.
- Markdown-first knowledge vault with a rebuildable SQLite FTS5/vector index.
- Python CLI and PyO3 bindings.
- Shared agent learning and dream skills.
- Read-only external-source recall, bounded review, and local browser workspace.
