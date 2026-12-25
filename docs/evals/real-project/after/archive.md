---
id: archive
type: procedure
tags: [libeuphoria, maintainer]
---

# Archive superseded notes and retain original evidence

libeuphoria archive <id> moves original note bytes into archive/ instead of destroying evidence. Archived Markdown is excluded from active indexing. Dream must preserve removed originals byte-for-byte in an archive or renamed note. Archived evidence is not a fresh consolidation candidate.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-core/src/vault.rs

## Related
- [[dream-validation]]
