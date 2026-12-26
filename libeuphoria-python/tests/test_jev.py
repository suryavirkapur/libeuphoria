"""`search --jev` against a local stand-in for Jev. No request leaves the machine."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import threading

import pytest

CLI = str(Path(sys.executable).parent / 'libeuphoria')


@pytest.fixture
def vault(tmp_path):
    for name, body in [('tea', 'Deploy notes about tea'), ('coffee', 'Deploy notes about coffee'),
                       ('water', 'Deploy notes about water')]:
        (tmp_path / f'{name}.md').write_text(f'---\nid: {name}\ntype: procedure\ntags: []\n---\n\n{body}\n')
    return tmp_path


@pytest.fixture
def jev():
    """Likes coffee most and water not at all. `status` can be changed to make it fail."""
    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            server.asked.append((self.path, self.headers['Authorization'], body))
            odds = {'tea': 0.4, 'coffee': 0.9, 'water': 0.1}
            answers = {key: {'type': 'noul', 'noul': next(
                value for word, value in odds.items() if word in question['instructions']['note'])}
                for key, question in body['questions'].items()}
            answer = json.dumps({'answers': answers, 'usage': {'input_tokens': 42}}).encode()
            self.send_response(server.status)
            self.send_header('Content-Length', str(len(answer)))
            self.end_headers()
            self.wfile.write(answer)

        def log_message(self, *_):
            pass

    server = HTTPServer(('127.0.0.1', 0), Handler)
    server.asked, server.status = [], 200
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield server
    server.shutdown()
    server.server_close()


def search(vault, *args, **env):
    clean = {key: value for key, value in os.environ.items() if not key.startswith('JEV_')}
    return subprocess.run([CLI, '--vault', str(vault), 'search', 'deploy notes', '--text-only', '--json', *args],
                          env={**clean, **env}, capture_output=True, text=True, timeout=60)


def settings(jev):
    return {'JEV_API_KEY': 'test-key', 'JEV_BASE_URL': f'http://127.0.0.1:{jev.server_port}/v1'}


def ids(result):
    return [hit['note']['id'] for hit in json.loads(result.stdout)['matches']]


def test_jev_picks_and_orders_the_matches(vault, jev):
    result = search(vault, '--jev', **settings(jev))
    assert result.returncode == 0, result.stderr
    assert ids(result) == ['coffee', 'tea']
    found = json.loads(result.stdout)
    assert found['jev'] == {'asked': 3, 'tokens': 42}
    assert found['matches'][0]['score'] == pytest.approx(0.9)
    (path, key, body), = jev.asked
    assert (path, key) == ('/v1/systemone', 'Bearer test-key')
    assert body['state'] == {'message': 'deploy notes'}
    # The limit counts what is shown, not what is considered.
    assert ids(search(vault, '--jev', '--limit', '1', **settings(jev))) == ['coffee']
    assert len(jev.asked[1][2]['questions']) == 3


def test_a_failing_jev_leaves_the_ordinary_results(vault, jev):
    jev.status = 503
    result = search(vault, '--jev', **settings(jev))
    assert result.returncode == 0
    assert ids(result) == ids(search(vault))
    assert 'status 503' in result.stderr and 'test-key' not in result.stderr
    assert 'status 503' in json.loads(result.stdout)['jev']['error']


def test_nothing_is_sent_unless_asked_for(vault, jev):
    result = search(vault, **settings(jev))
    assert result.returncode == 0 and jev.asked == []
    assert 'jev' not in json.loads(result.stdout)
    missing = search(vault, '--jev')
    assert missing.returncode != 0 and 'JEV_API_KEY' in missing.stderr
