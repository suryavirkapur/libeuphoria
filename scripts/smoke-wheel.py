"""Exercise a wheel-installed CLI, native vault and bundled skills without a model."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from libeuphoria import PyVault

cli = shutil.which('libeuphoria')
if not cli:
    raise SystemExit('Installed libeuphoria executable is missing from PATH')
with tempfile.TemporaryDirectory(prefix='libeuphoria-wheel-') as directory:
    root = Path(directory)
    vault = root / 'vault'
    env = dict(os.environ, LIBEUPHORIA_VAULT=str(vault))

    def run(*args):
        result = subprocess.run([cli, *args], env=env, text=True,
                                capture_output=True, check=True)
        return json.loads(result.stdout)

    run('init', '--json')
    note = run('add', 'Use a transaction for atomic SQLite writes.',
               '--type', 'procedure', '--text-only', '--json')
    hits = run('search', 'SQLite', '--text-only', '--json')
    assert hits['matches'], hits
    assert PyVault(str(vault)).show(hits['matches'][0]['note']['id'])['note']['content']
    for agent in ('codex', 'claude'):
        run('setup', '--agent', agent, '--project', str(root), '--json')
    assert (root / '.agents/skills/libeuphoria/SKILL.md').is_file()
    assert (root / '.claude/skills/libeuphoria-dream/SKILL.md').is_file()
    preview = run('dream', '--agent', 'codex', '--dry-run', '--json')
    assert preview['status'] == 'preview', preview
    assert (vault / '.libeuphoria/index.sqlite').is_file()
print('PASS: installed CLI, native vault, add/search, both packaged skills and dream preview')
