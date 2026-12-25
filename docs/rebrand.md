# Project naming

**Local knowledge for humans and agents. Plain Markdown. Yours to keep.**

Libeuphoria is the project's sole current identity. Its user-facing interfaces are:

| Interface | Current |
| --- | --- |
| GitHub repository | `suryavirkapur/libeuphoria` |
| Command | `libeuphoria` |
| Python distribution/import | `libeuphoria` / `libeuphoria_cli` |
| Low-level Python binding | `PyLibeuphoria` |
| Rust package/import | `libeuphoria-core` / `libeuphoria_core` |
| Source directories | `libeuphoria-core`, `libeuphoria-python` |
| Vault environment variable | `LIBEUPHORIA_VAULT` |
| Local cache | `.libeuphoria/` |
| Installed skills | `libeuphoria`, `libeuphoria-dream` |

No compatibility command or import aliases are installed. Markdown notes and stable IDs remain portable: point `libeuphoria --vault <directory> index` at a vault to rebuild its disposable cache.

Run `libeuphoria setup --agent codex` or `libeuphoria setup --agent claude` to install the agent skills. Setup refuses to replace customized skill files unless `--force` is explicit.
