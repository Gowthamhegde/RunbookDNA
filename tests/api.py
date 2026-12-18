"""Run against a fresh temporary database after cargo build --locked."""
import json
from pathlib import Path
import subprocess
import tempfile
import time
import urllib.request as http
import sys

binary = Path(sys.argv[1]).resolve()
base = 'http://127.0.0.1:7878'
url = base + '/api/runs'
with tempfile.TemporaryDirectory() as folder:
    server = subprocess.Popen([binary, 'serve'], cwd=folder)
    try:
        time.sleep(1)
        assert server.poll() is None
        assert b'RunbookDNA' in http.urlopen(base, timeout=5).read()
        req = http.Request(url, b'[restore,replay,publish,audit]', {'X-Runbook':'1'})
        result = json.load(http.urlopen(req, timeout=5))
        assert len(result['trials']) == 12
        assert json.load(http.urlopen(url, timeout=5))[0]['passed'] == 5
        assert json.load(http.urlopen(url+'/'+str(result['id']), timeout=5)) == result
    finally:
        server.terminate()
        server.wait()
