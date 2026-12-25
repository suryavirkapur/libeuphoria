---
id: backlinks
type: procedure
tags: [libeuphoria, maintainer]
---

# Navigate incoming and outgoing knowledge links

Use libeuphoria show <id> to read a note with its outgoing links, derived backlinks and unresolved targets. Backlinks come from declared wiki links, not a graph database or semantic guesses. Search returns bounded one-hop linked context separately from ranked matches; it does not recursively expand the graph.

Source: https://github.com/suryavirkapur/libeuphoria/blob/9dd899af947b9261f0de7058fecbdd421bd769ff/libeuphoria-core/src/vault.rs

## Related
- [[links]]
