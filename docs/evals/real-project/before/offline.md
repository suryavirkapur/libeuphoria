---
id: offline
type: procedure
tags: [libeuphoria, maintainer]
---

# Use keyword search without model inference

libeuphoria search "topic" --text-only avoids local model inference. libeuphoria index --text-only builds or refreshes the index without embedding generation. This keyword-only path supports offline operation without downloading the embedding model. Hybrid search may download its local model on first use.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/README.md

## Related
- [[embeddings]]
