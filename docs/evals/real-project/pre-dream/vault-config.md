---
id: vault-config
type: procedure
tags: [libeuphoria, maintainer]
---

# Select the intended vault explicitly

libeuphoria --vault <directory> overrides LIBEUPHORIA_VAULT. Without either, the default vault is ./memory. libeuphoria init creates a vault and ignores .libeuphoria/ and .fastembed_cache/. init initializes a dedicated Git repository unless --no-git is requested, and does not change Git identity.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-python/python/libeuphoria_cli/__init__.py

## Related
- [[dream-git]]
