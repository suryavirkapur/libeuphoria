# Libeuphoria contributor guide

Libeuphoria is a Markdown knowledge vault with a disposable SQLite search index. Existing Claude Code/Codex runtimes do learning and consolidation. Read README.md and docs/v2.md for the current product contract; docs/plans/libeuphoria-v2.md records the implementation scope.

## Build and verify

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p libeuphoria-core --release
cargo test -p libeuphoria-recall --all-features --release
cargo test -p libeuphoria-core --no-default-features --release --test vault_test --test relevance_test --test freshness_test
python3 scripts/sync-skills.py --check
# First create .venv with maturin and pytest, using a supported Python interpreter.
(cd libeuphoria-python && VIRTUAL_ENV="$PWD/../.venv" ../.venv/bin/maturin develop --release)
PATH="$PWD/.venv/bin:$PATH" .venv/bin/python -m pytest libeuphoria-python/tests -v
```

Tests use disposable files and real SQLite. CLI tests launch the environment's actual installed `libeuphoria`; rebuilding the native extension is required after Rust changes. Some tests initialize/download the embedding model. Headless runtime contract tests use controlled subprocesses; they do not establish real agent behavior. Keep live authenticated runs separate and record their actual outcomes and limitations.

## Module ownership

| Path | Responsibility |
| --- | --- |
| `libeuphoria-core/src/vault.rs` | Canonical Markdown parsing, writes, archives, hash indexing and explicit graph |
| `libeuphoria-core/src/search.rs` | Existing FTS5/vector/RRF retrieval and semantic gate |
| `libeuphoria-core/src/storage.rs` | Low-level SQLite engine operations, retained as retrieval plumbing |
| `libeuphoria-core/src/schema.rs` | Base v5 migrations and vault-only cache tables |
| `libeuphoria-core/src/embed.rs` | Lazy AllMiniLM-L6-V2 singleton; keep independent of vault policy |
| `libeuphoria-core/src/types.rs` | Shared engine records, queries and errors |
| `libeuphoria-recall/src/rank.rs` | Storage-free ranking of short notes, for servers that keep notes in their own database |
| `libeuphoria-recall/src/jev.rs` | Requests to and answers from Jev; the blocking client is behind the `client` feature |
| `libeuphoria-python/src/lib.rs` | PyO3 conversion, `PyVault` and low-level `PyLibeuphoria` binding |
| `libeuphoria-python/python/libeuphoria_cli/__init__.py` | Vault-first argparse commands and explicit local skill installation |
| `libeuphoria-python/python/libeuphoria_cli/dream.py` | One subprocess, batch checkpoint, validation and scoped Git finalization |
| `libeuphoria-python/python/libeuphoria_cli/recall.py` | Read-only complete source snapshots and a disposable provenance-aware recall index |
| `libeuphoria-python/python/libeuphoria_cli/review.py` | Bounded revision-aware review and explicit source-file drift watches |
| `libeuphoria-python/python/libeuphoria_cli/local_state.py` | Atomic private state writes and portable cross-process locks |
| `skills/libeuphoria/SKILL.md`, `skills/dream/SKILL.md` | Canonical shared agent behavior |

`python3 scripts/sync-skills.py` refreshes the two packaged skill copies. CI checks equality. Keep the source and packaged forms identical; installed wheels need the packaged files.

## Invariants

- Markdown is authoritative. Index loss must not lose knowledge or links. An index row never justifies silently overwriting a similar note.
- Parse/validate the complete active file set before changing cached rows. Preserve the old index on failure. File writes are atomic per file; no cross-filesystem/database transaction is implied.
- IDs are stable; filenames may change. Derive backlinks from declared wiki links. Report missing/ambiguous links. Graph context is one hop, separately labeled and globally bounded per search.
- `archive/` preserves original bytes and is excluded from active indexing. Hidden paths and symlinks do not extend the vault scope.
- Native editor writes do not acquire Libeuphoria locks. Document this limitation; do not claim general concurrent edit/merge guarantees.
- Dream uses a dedicated Git root and one installed headless agent. Preserve normal runtime permissions. Structural validation cannot prove retained semantic meaning.
- External source recall consumes a complete eligible snapshot and keeps its authority outside Libeuphoria. Source revisions and sync status are provenance, not semantic verification. Rebuild failures must not acknowledge partial indexes or serve removed source records. Personal adapters and cache contents stay out of this repository.
- Commit/checkpoint only a successful validated batch. Failures retain inspectable edits and leave acknowledgement unchanged. Pending candidates remain pending.
- Jev is the one hosted model, and only an opinion on which notes to read. It is asked only when the caller asks for it, never by default; ordinary results come back when it fails; it never writes, archives or deletes.
- Do not add another model API, a scheduler, event journal, orchestration framework or graph database to implement intelligence already provided by the agent.

## Retrieval details worth preserving

FTS5 external-content indexing uses `rowid` and metadata-aware triggers; its stored text includes raw JSON keys. Vectors are native-endian f32 BLOBs. Explicit supplied vectors bypass automatic embedding. The default model has 384 dimensions. The raw cosine gate is inclusive and precedes age/use adjustment. Hybrid literal matches remain eligible below that floor. RRF takes up to `3 * limit` candidates per leg and uses fallback rank `candidate_limit + 1` for a missing leg; returned scores are not probabilities.

The low-level engine still exposes its database-only clocks and methods for library consumers/tests. They are not a second canonical vault store. Keep API conversions in sync when shared Rust types change.

## Changes and release

This is a vault-first interface: no automatic personal DB migration, old dashboard, snippet injection or compatibility CLI. Reuse the engine while keeping the user-facing workflow coherent. Update README.md, this guide and affected operational docs when behavior changes. Run relevant checks before a PR; describe behavior, migration implications, evidence and limits. A PR request does not authorize merging or publishing a release.
