---
id: metadata
type: procedure
tags: [libeuphoria, maintainer]
---

# Keep note metadata simple and validate its shape

Notes have YAML frontmatter with id and optional type and tags. Libeuphoria validates metadata rather than requiring a separate graph schema. Commands such as libeuphoria add --type procedure --tag sqlite create short reusable procedures. Commands can live in Markdown code blocks with their preconditions and verification.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-core/src/vault.rs

## Related
- [[identity]]
