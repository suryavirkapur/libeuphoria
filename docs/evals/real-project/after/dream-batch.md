---
id: dream-batch
type: procedure
tags: [libeuphoria, maintainer]
---

# Acknowledge only successful consolidation batches

Dream compares current file hashes to .libeuphoria/dream-state.json from the last successful run. --max-notes bounds selected changed candidates and touched knowledge files. Other candidates stay pending. Archived paths are excluded from candidate selection. A second run without changes returns unchanged without launching an agent.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-python/python/libeuphoria_cli/dream.py

## Related
- [[dream-failure]]
