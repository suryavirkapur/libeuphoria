---
id: dream-validation
type: procedure
tags: [libeuphoria, maintainer]
---

# Validate scope and evidence before committing dream edits

After the headless agent exits, dream rejects changes to non-knowledge files, Git staging/history, too many knowledge files, or deletion of an original whose bytes were not preserved. It validates and reindexes notes before its scoped commit. Structural validation cannot prove semantic truth or completeness.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-python/python/libeuphoria_cli/dream.py

## Related
- [[archive]]
