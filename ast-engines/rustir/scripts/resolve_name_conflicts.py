"""#!/usr/bin/env python3"""
import argparse
import http.client
import json
import queue
import re
import sys
import threading
import time
from pathlib import Path
import yaml
ROOT = Path(__file__).resolve().parent.parent
INDEX_RETRY_DELAYS = (1, 2, 4, 8, 16, 30)

class McpRequestError(RuntimeError):
    pass

class McpSseClient:

    def __init__(self, host, port, timeout=300):
        self.host, self.port, self.timeout = (host, port, timeout)
        self.events = queue.Queue()
        self.next_id = 0
        threading.Thread(target=self._read, daemon=True).start()
        kind, self.endpoint = self.events.get(timeout=30)
        if kind != 'endpoint':
            raise RuntimeError(f'unexpected first event: {kind}')
        self.request('initialize', {'protocolVersion': '2024-11-05', 'capabilities': {},
                     'clientInfo': {'name': 'resolve_name_conflicts', 'version': '1'}})
        self._post({'jsonrpc': '2.0', 'method': 'notifications/initialized'})

    def _read(self):
        conn = http.client.HTTPConnection(self.host, self.port, timeout=self.timeout)
        conn.request('GET', '/sse', headers={'Accept': 'text/event-stream'})
        resp = conn.getresponse()
        event = 'message'
        while True:
            line = resp.fp.readline()
            if not line:
                self.events.put(('closed', None))
                return
            line = line.decode().rstrip('\r\n')
            if line.startswith('event:'):
                event = line[6:].strip()
            elif line.startswith('data:'):
                self.events.put((event, line[5:].strip()))
                event = 'message'

    def _post(self, payload):
        conn = http.client.HTTPConnection(self.host, self.port, timeout=self.timeout)
        conn.request('POST', self.endpoint, json.dumps(payload), {'Content-Type': 'application/json'})
        resp = conn.getresponse()
        resp.read()
        if resp.status >= 300:
            raise RuntimeError(f'POST failed: {resp.status}')

    def request(self, method, params):
        self.next_id += 1
        rid = self.next_id
        self._post({'jsonrpc': '2.0', 'id': rid, 'method': method, 'params': params})
        while True:
            kind, data = self.events.get(timeout=self.timeout)
            if kind == 'closed':
                raise RuntimeError('SSE stream closed')
            if kind != 'message':
                continue
            msg = json.loads(data)
            if msg.get('id') == rid:
                if 'error' in msg:
                    raise McpRequestError(msg['error'])
                return msg['result']

    def call_tool(self, name, arguments):
        result = self.request('tools/call', {'name': name, 'arguments': arguments})
        text = '\n'.join((c.get('text', '') for c in result.get('content', [])))
        return (bool(result.get('isError')), text)

def rename_with_retry(client, arguments):
    for delay in (*INDEX_RETRY_DELAYS, None):
        try:
            is_error, text = client.call_tool('rename_refactoring', arguments)
        except McpRequestError as exc:
            text = str(exc)
            if 'IndexNotReadyException' not in text:
                raise
            is_error = True
        if not is_error or 'IndexNotReadyException' not in text or delay is None:
            return (is_error, text)
        symbol = arguments['symbolName']
        path = arguments['pathInProject']
        print(f'RETRY {symbol} in {path}: IDE index not ready; retrying in {delay}s', file=sys.stderr)
        time.sleep(delay)

def word_re(name):
    return re.compile(f'(?<![A-Za-z0-9_]){re.escape(name)}(?![A-Za-z0-9_])')

def collect_identifiers(project):
    idents = set()
    token = re.compile('[A-Za-z_][A-Za-z0-9_]*')
    for path in project.rglob('*.rs'):
        if 'target' in path.relative_to(project).parts:
            continue
        idents.update(token.findall(path.read_text(errors='replace')))
    return idents

def camel_parts(text):
    """Split on underscores and camelCase boundaries, capitalize each part."""
    parts = []
    for chunk in text.split('_'):
        for part in re.findall('[A-Z]+(?![a-z])|[A-Z]?[a-z]+|[0-9]+', chunk):
            parts.append(part[:1].upper() + part[1:])
    return parts

def candidates(name, path):
    """Candidate names, in order: growing file name suffix, then + package name.

    ClaimError + task_model.rs in dir b ->
      ClaimErrorTask, ClaimErrorTaskModel, ClaimErrorTaskModelB
    """
    file = Path(path)
    parts = camel_parts(file.stem)
    if file.stem == 'mod':
        parts = []
    package = ''.join(camel_parts(file.parent.name))
    result = [name + ''.join(parts[:i + 1]) for i in range(len(parts))]
    result.append(name + ''.join(parts) + package)
    seen = set()
    return [c for c in result if c != name and (not (c in seen or seen.add(c)))]

def plan(conflicts, project):
    used = collect_identifiers(project)
    steps = []
    unresolved = []
    for entry in conflicts:
        name = entry['name']
        for path in entry['files']:
            new = next((c for c in candidates(name, path) if c not in used), None)
            if new is None:
                unresolved.append((name, path))
                continue
            used.add(new)
            steps.append((name, new, path))
    return (steps, unresolved)

def main():
    ap = argparse.ArgumentParser(description='Resolve name conflicts via IDE rename refactoring.')
    ap.add_argument('--yaml', type=Path, default=ROOT / 'name-conflicts.yaml')
    ap.add_argument('--project', type=Path, default=Path('/home/user/xyan/xy.ai.workbench/rag/resident'))
    ap.add_argument('--host', default='127.0.0.1')
    ap.add_argument('--port', type=int, default=64522)
    ap.add_argument('--dry-run', action='store_true')
    args = ap.parse_args()
    project = args.project.resolve()
    conflicts = (yaml.safe_load(args.yaml.read_text()) or {}).get('conflicts', [])
    steps, unresolved = plan(conflicts, project)
    if unresolved:
        for name, path in unresolved:
            print(f'ERROR no free name for {name} in {path}; rename manually', file=sys.stderr)
        return 2
    client = None if args.dry_run else McpSseClient(args.host, args.port)
    failures = 0
    for old, new, path in steps:
        file = Path(path)
        rel = file.resolve().relative_to(project)
        if not file.is_file() or not word_re(old).search(file.read_text(errors='replace')):
            print(f'SKIP  {old} in {rel} (not present)')
            continue
        if client is None:
            print(f'PLAN  {old} -> {new} in {rel}')
            continue
        is_error, text = rename_with_retry(client, {'pathInProject': str(
            rel), 'symbolName': old, 'newName': new, 'projectPath': str(project)})
        status = 'FAIL' if is_error else 'OK'
        failures += is_error
        print(f'{status:5} {old} -> {new} in {rel} {text.strip()[:200]}')
    return 1 if failures else 0
if __name__ == '__main__':
    sys.exit(main())