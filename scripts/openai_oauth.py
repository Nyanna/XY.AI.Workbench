from __future__ import annotations
import argparse
import base64
import hashlib
import html
import json
import os
import re
import secrets
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
import webbrowser
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
try:
    '# PyJWT'
    import jwt
except ImportError:
    sys.exit('PyJWT fehlt. Installieren mit: pip install "PyJWT[crypto]"')
'Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refresh.\n\nVerwendung:\n    openai_oauth.py login [--new] [--account ACCOUNT] [--enable-plan] [--no-browser]\n    openai_oauth.py refresh [--account ACCOUNT]\n    openai_oauth.py status\n\nAblage: ~/.xy.ai.workbench/\n    openai_host.json                         -> stabile ext_agent_host_id\n    openai_oauth_<client_id>_<subject>.json  -> Credential-Record je Account (0600)\n\nAbhängigkeit: pip install "PyJWT[crypto]"   (für die ID-Token-Signaturprüfung)\n'
ISSUER = 'https://auth.openai.com'
AUTHORIZE_URL = f'{ISSUER}/api/accounts/authorize'
TOKEN_URL = f'{ISSUER}/api/accounts/oauth/token'
DISCOVERY_URL = f'{ISSUER}/.well-known/openid-configuration'
DEFAULT_JWKS_URL = f'{ISSUER}/.well-known/jwks.json'
RESOURCE = 'https://api.openai.com/v1'
BOOTSTRAP_CLIENT_ID = 'dynamic_agent_client'
AGENT_NAME_HINT = 'xy.ai.workbench'
SCOPES = 'openid profile email offline_access resource.invoke chatgpt.tokens.use.direct'
PLAN_SCOPE = 'chatgpt.tokens.use.direct'
SCOPES_NO_PLAN = ' '.join((s for s in SCOPES.split() if s != PLAN_SCOPE))
PREFERRED_PORT = 1455
CALLBACK_PATH = '/auth/callback'
'# Sekunden'
CALLBACK_TIMEOUT = 300
USER_AGENT = 'xy-ai-workbench-oauth/0.1'
STORE_DIR = Path.home() / '.xy.ai.workbench'
HOST_FILE = STORE_DIR / 'openai_host.json'
'# Fehlercodes, bei denen der Refresh-Token unbrauchbar ist'
TERMINAL_REFRESH_ERRORS = {
    'invalid_grant',
    'invalid_refresh_token',
    'token_expired',
    'refresh_token_expired',
    'refresh_token_invalidated',
    'refresh_token_reused'}

class OAuthError(Exception):

    def __init__(self, message: str, code: str | None=None):
        super().__init__(message)
        self.code = code
'# --------------------------------------------------------------------------- #'
'# Speicher'
'# --------------------------------------------------------------------------- #'

def _write_private(path: Path, data: dict) -> None:
    """Atomar schreiben, nur Besitzer darf lesen/schreiben."""
    STORE_DIR.mkdir(mode=448, parents=True, exist_ok=True)
    os.chmod(STORE_DIR, 448)
    tmp = path.with_name(f'.{path.name}.{os.getpid()}.tmp')
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 384)
    try:
        with os.fdopen(fd, 'w', encoding='utf-8') as fh:
            json.dump(data, fh, indent=2)
            fh.flush()
            os.fsync(fh.fileno())
        os.replace(tmp, path)
    finally:
        if tmp.exists():
            tmp.unlink()

def get_host_id() -> str:
    if HOST_FILE.exists():
        return json.loads(HOST_FILE.read_text(encoding='utf-8'))['ext_agent_host_id']
    host_id = f'urn:uuid:{uuid.uuid4()}'
    _write_private(HOST_FILE, {'ext_agent_host_id': host_id})
    return host_id
PENDING_FILE = STORE_DIR / 'openai_pending.json'

def load_pending() -> str | None:
    """client_id einer Registrierung, deren Login noch nicht abgeschlossen wurde."""
    try:
        return json.loads(PENDING_FILE.read_text(encoding='utf-8')).get('client_id')
    except (OSError, json.JSONDecodeError):
        return None

def save_pending(client_id: str) -> None:
    _write_private(PENDING_FILE, {'client_id': client_id, 'saved_at': utc_now()})

def clear_pending(client_id: str | None=None) -> None:
    """Ohne Argument immer löschen, sonst nur wenn die client_id übereinstimmt."""
    if client_id is None or load_pending() == client_id:
        PENDING_FILE.unlink(missing_ok=True)

def record_path(client_id: str, subject: str) -> Path:
    safe = lambda s: re.sub('[^A-Za-z0-9._-]', '_', s)
    return STORE_DIR / f'openai_oauth_{safe(client_id)}_{safe(subject)}.json'

def load_records() -> list[dict]:
    records = []
    for p in sorted(STORE_DIR.glob('openai_oauth_*.json')):
        try:
            records.append(json.loads(p.read_text(encoding='utf-8')))
        except (OSError, json.JSONDecodeError):
            print(f'Warnung: {p} nicht lesbar, übersprungen.', file=sys.stderr)
    return records

def select_record(selector: str | None) -> dict | None:
    records = load_records()
    if selector:
        for r in records:
            if selector in (r.get('client_id'), r.get('email'), r.get('subject')):
                return r
        raise OAuthError(f"Kein gespeicherter Account für '{selector}'.")
    if len(records) > 1:
        raise OAuthError('Mehrere Accounts vorhanden, bitte --account angeben (client_id, E-Mail oder subject).')
    return records[0] if records else None

def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec='seconds')
'# --------------------------------------------------------------------------- #'
'# HTTP / Token-Endpoint'
'# --------------------------------------------------------------------------- #'

def _http(url: str, data: dict | None=None) -> dict:
    body = urllib.parse.urlencode(data).encode() if data is not None else None
    req = urllib.request.Request(url,
                                 data=body,
                                 headers={'User-Agent': USER_AGENT,
                                          'Accept': 'application/json',
                                          **({'Content-Type': 'application/x-www-form-urlencoded'} if body else {})})
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            return json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:
        raw = e.read().decode(errors='replace')
        try:
            payload = json.loads(raw)
        except json.JSONDecodeError:
            payload = {}
        err = payload.get('error')
        '# {"error": {"code": ...}}'
        if isinstance(err, dict):
            code, desc = (err.get('code'), err.get('message'))
        else:
            code, desc = (err, payload.get('error_description') or payload.get('detail'))
        rid = e.headers.get('x-request-id')
        raise OAuthError(
            f'HTTP {e.code} von {url}: code={code} {desc or raw[:200]}{(' request-id=' + rid if rid else '')}', code=code) from None
    except urllib.error.URLError as e:
        raise OAuthError(f'Netzwerkfehler: {e.reason}') from None
'# --------------------------------------------------------------------------- #'
'# ID-Token-Validierung'
'# --------------------------------------------------------------------------- #'

def validate_id_token(id_token: str, client_id: str, nonce: str | None) -> dict:
    try:
        kid = jwt.get_unverified_header(id_token).get('kid')
        try:
            jwks_url = _http(DISCOVERY_URL).get('jwks_uri', DEFAULT_JWKS_URL)
        except OAuthError:
            jwks_url = DEFAULT_JWKS_URL
        keys = _http(jwks_url).get('keys', [])
        jwk = next((k for k in keys if k.get('kid') == kid), None)
        if jwk is None:
            raise OAuthError(f'Kein JWKS-Schlüssel für kid={kid}.')
        claims = jwt.decode(
            id_token,
            jwt.PyJWK(jwk).key,
            algorithms=['RS256'],
            audience=client_id,
            issuer=ISSUER,
            options={
                'require': [
                    'exp',
                    'iss',
                    'aud',
                    'sub']})
    except jwt.PyJWTError as e:
        raise OAuthError(f'ID-Token ungültig: {e}') from None
    if nonce is not None and claims.get('nonce') != nonce:
        raise OAuthError('ID-Token ungültig: nonce stimmt nicht überein.')
    return claims
'# --------------------------------------------------------------------------- #'
'# Loopback-Callback'
'# --------------------------------------------------------------------------- #'

class _CallbackServer(HTTPServer):
    result: dict | None = None

class _Handler(BaseHTTPRequestHandler):
    """# noqa: N802"""

    def do_GET(self):
        parsed = urllib.parse.urlparse(self.path)
        if parsed.path != CALLBACK_PATH:
            self.send_error(404)
            return
        params = {k: v[0] for k, v in urllib.parse.parse_qs(parsed.query).items()}
        '# type: ignore[attr-defined]'
        self.server.result = params
        ok = 'error' not in params
        msg = 'Anmeldung abgeschlossen. Dieses Fenster kann geschlossen werden.' if ok else f'Anmeldung fehlgeschlagen: {
            html.escape(
                params.get(
                    'error',
                    ''))}'
        body = f'<!doctype html><meta charset=utf-8><p>{msg}</p>'.encode()
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    '# nichts loggen (Codes in URLs)'

    def log_message(self, *args):
        pass

def start_listener() -> _CallbackServer:
    """# 0 = beliebiger freier Port"""
    for port in (PREFERRED_PORT, 0):
        try:
            srv = _CallbackServer(('127.0.0.1', port), _Handler)
            srv.timeout = 1
            return srv
        except OSError:
            continue
    raise OAuthError('Konnte keinen Loopback-Listener starten.')
'# --------------------------------------------------------------------------- #'
'# Login'
'# --------------------------------------------------------------------------- #'

def _b64url(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).rstrip(b'=').decode()

def _attempt(client_id: str | None, existing: dict | None, host_id: str, enable_plan: bool, open_browser: bool, debug: bool, no_plan: bool=False) -> dict:
    """Ein Autorisierungsversuch. client_id=None -> Erstregistrierung."""
    state = secrets.token_urlsafe(32)
    nonce = secrets.token_urlsafe(32)
    verifier = _b64url(secrets.token_bytes(64))
    challenge = _b64url(hashlib.sha256(verifier.encode()).digest())
    server = start_listener()
    redirect_uri = f'http://127.0.0.1:{server.server_address[1]}{CALLBACK_PATH}'
    try:
        params = {
            'client_id': client_id or BOOTSTRAP_CLIENT_ID,
            'ext_agent_host_id': host_id,
            'response_type': 'code',
            'redirect_uri': redirect_uri,
            'scope': SCOPES_NO_PLAN if no_plan else SCOPES,
            'resource': RESOURCE,
            'state': state,
            'nonce': nonce,
            'code_challenge_method': 'S256',
            'code_challenge': challenge}
        if existing:
            if existing.get('id_token'):
                params['id_token_hint'] = existing['id_token']
            if existing.get('email'):
                params['login_hint'] = existing['email']
        elif client_id is None:
            params['agent_name_hint'] = AGENT_NAME_HINT
        if enable_plan:
            params['prompt'] = 'consent'
        if debug:
            print(
                f'[debug] authorize: client_id={
                    params['client_id']} redirect_uri={redirect_uri} params={
                        sorted(params)}',
                file=sys.stderr)
        url = f'{AUTHORIZE_URL}?{urllib.parse.urlencode(params, quote_via=urllib.parse.quote)}'
        print('Öffne Browser zur Anmeldung bei ChatGPT ...')
        if not (open_browser and webbrowser.open(url)):
            print(f'Bitte diese URL im Browser öffnen:\n{url}')
        deadline = time.monotonic() + CALLBACK_TIMEOUT
        while server.result is None and time.monotonic() < deadline:
            server.handle_request()
        cb = server.result
    finally:
        server.server_close()
    if cb is None:
        raise OAuthError('Timeout: Kein Callback empfangen.')
    if debug:
        print(
            f'[debug] callback-Parameter: {
                sorted(cb)} client_id={
                    cb.get('client_id')} scope={
                        cb.get('scope')}',
            file=sys.stderr)
    if not secrets.compare_digest(cb.get('state', ''), state):
        raise OAuthError('Ungültiger state im Callback.')
    if cb.get('error'):
        raise OAuthError(
            f'Autorisierung abgelehnt/fehlgeschlagen: {cb['error']} {cb.get('error_description', '')}', code=cb['error'])
    code = cb.get('code')
    if not code:
        raise OAuthError('Callback enthält keinen code.')
    cb_client = cb.get('client_id')
    if client_id:
        if cb_client and cb_client != client_id:
            raise OAuthError('Callback liefert abweichende client_id, Ergebnis verworfen.')
        issued = client_id
    else:
        if not cb_client or cb_client == BOOTSTRAP_CLIENT_ID:
            raise OAuthError('Registrierung unvollständig: keine ausgestellte client_id.')
        issued = cb_client
        '# Registrierung sichern, bevor der Code getauscht wird'
        save_pending(issued)
    if debug:
        print(
            f'[debug] token-exchange: client_id={issued} redirect_uri={redirect_uri} resource={RESOURCE}',
            file=sys.stderr)
    try:
        tokens = _http(TOKEN_URL,
                       {'grant_type': 'authorization_code',
                        'client_id': issued,
                        'code': code,
                        'code_verifier': verifier,
                        'redirect_uri': redirect_uri,
                        'resource': RESOURCE})
    except OAuthError as e:
        if e.code == 'invalid_grant':
            '# type: ignore[attr-defined]'
            e.issued_client_id = issued
        raise
    for key in ('access_token', 'id_token'):
        if not tokens.get(key):
            raise OAuthError(f'Token-Antwort ohne {key}.')
    claims = validate_id_token(tokens['id_token'], issued, nonce)
    if existing and claims['sub'] != existing['subject']:
        raise OAuthError('Verifizierte Identität weicht vom gewählten Account ab; Credentials werden nicht ersetzt.')
    scopes = sorted(str(tokens.get('scope') or cb.get('scope') or '').split())
    record = {
        'email': claims.get('email') or (
            existing or {}).get('email'),
        'issuer': ISSUER,
        'subject': claims['sub'],
        'client_id': issued,
        'ext_agent_host_id': host_id,
        'id_token': tokens['id_token'],
        'access_token': tokens['access_token'],
        'refresh_token': tokens.get('refresh_token'),
        'token_type': tokens.get(
                'token_type',
                'Bearer'),
        'expires_in': tokens.get(
            'expires_in',
            3600),
        'scopes': scopes,
        'plan_usage_enabled': PLAN_SCOPE in scopes,
        'saved_at': utc_now()}
    _write_private(record_path(issued, claims['sub']), record)
    clear_pending(issued)
    return record

def login(selector: str | None, force_new: bool, enable_plan: bool, open_browser: bool, debug: bool=False, no_plan: bool=False, discard_pending: bool=False) -> dict:
    existing = None if force_new else select_record(selector)
    host_id = get_host_id()
    if discard_pending:
        clear_pending()
    pending = None if existing else load_pending()
    if pending:
        print(f'Setze ausstehende Registrierung {pending} fort (verwerfen mit --discard-pending).')
    start_client = existing['client_id'] if existing else pending
    try:
        return _attempt(start_client, existing, host_id, enable_plan, open_browser, debug, no_plan)
    except OAuthError as e:
        issued = getattr(e, 'issued_client_id', None)
        if e.code == 'invalid_grant' and issued and (existing is None):
            '# Laut Doku: Code verwerfen, neu autorisieren mit der ausgestellten client_id'
            print(f'Code abgelehnt (invalid_grant). Neue Autorisierung mit der ausgestellten client_id {issued} ...')
            return _attempt(issued, None, host_id, enable_plan, open_browser, debug, no_plan)
        raise
'# --------------------------------------------------------------------------- #'
'# Refresh'
'# --------------------------------------------------------------------------- #'

def refresh(selector: str | None) -> dict:
    rec = select_record(selector)
    if rec is None:
        raise OAuthError("Kein gespeicherter Account. Zuerst 'login' ausführen.")
    if not rec.get('refresh_token'):
        raise OAuthError("Kein Refresh-Token vorhanden. Bitte erneut 'login' ausführen.")
    path = record_path(rec['client_id'], rec['subject'])
    try:
        tokens = _http(TOKEN_URL,
                       {'grant_type': 'refresh_token',
                        'client_id': rec['client_id'],
                        'refresh_token': rec['refresh_token']})
    except OAuthError as e:
        if e.code in TERMINAL_REFRESH_ERRORS:
            '# unbrauchbare Tokens löschen, id_token bleibt als id_token_hint erhalten'
            rec.update(access_token=None, refresh_token=None, saved_at=utc_now())
            _write_private(path, rec)
            raise OAuthError(f"{e} -> Tokens verworfen, bitte erneut 'login' ausführen.", code=e.code) from None
        if e.code == 'invalid_client':
            raise OAuthError(f'{e} -> Client-Konfiguration prüfen.', code=e.code) from None
        '# temporäre Fehler: Credentials unverändert lassen'
        raise
    if not tokens.get('access_token'):
        raise OAuthError('Refresh-Antwort ohne access_token.')
    id_token = rec.get('id_token')
    if tokens.get('id_token'):
        claims = validate_id_token(tokens['id_token'], rec['client_id'], None)
        if claims['sub'] != rec['subject']:
            raise OAuthError('Refresh lieferte abweichende Identität; verworfen.')
        id_token = tokens['id_token']
    scopes = sorted(tokens['scope'].split()) if tokens.get('scope') else rec.get('scopes', [])
    '# Access-Token, Ablauf, Scopes und rotierenden Refresh-Token gemeinsam ersetzen'
    rec.update(
        id_token=id_token,
        access_token=tokens['access_token'],
        refresh_token=tokens.get('refresh_token') or rec['refresh_token'],
        token_type=tokens.get(
            'token_type',
            rec.get(
                'token_type',
                'Bearer')),
        expires_in=tokens.get(
            'expires_in',
            3600),
        scopes=scopes,
        plan_usage_enabled=PLAN_SCOPE in scopes,
        saved_at=utc_now())
    _write_private(path, rec)
    return rec
'# --------------------------------------------------------------------------- #'
'# CLI'
'# --------------------------------------------------------------------------- #'

def _summary(rec: dict) -> str:
    saved = datetime.fromisoformat(rec['saved_at'])
    expires = saved.timestamp() + int(rec.get('expires_in') or 0)
    left = int(expires - time.time())
    state = f'läuft in {left}s ab' if left > 0 else 'abgelaufen'
    if not rec.get('access_token'):
        state = 'kein Token (Login nötig)'
    plan = 'ja' if rec.get('plan_usage_enabled') else 'NEIN'
    return f'{rec.get('email')}  client_id={rec['client_id']}  access_token: {state}  ChatGPT-Plan-Nutzung: {plan}'

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    p_login = sub.add_parser('login', help='Anmeldung mit ChatGPT')
    p_login.add_argument('--new', action='store_true', help='neuen Account registrieren')
    p_login.add_argument('--account', help='client_id, E-Mail oder subject')
    p_login.add_argument(
        '--enable-plan',
        action='store_true',
        help='ChatGPT-Plan-Nutzung erneut anfragen (prompt=consent)')
    p_login.add_argument('--no-browser', action='store_true', help='URL nur ausgeben')
    p_login.add_argument(
        '--no-plan',
        action='store_true',
        help='chatgpt.tokens.use.direct nicht anfordern (nur Identität)')
    p_login.add_argument(
        '--discard-pending',
        action='store_true',
        help='ausstehende (unfertige) Registrierung verwerfen und neu registrieren')
    p_login.add_argument('--debug', action='store_true', help='Ablaufdetails ohne Geheimnisse auf stderr ausgeben')
    p_ref = sub.add_parser('refresh', help='Tokens erneuern')
    p_ref.add_argument('--account', help='client_id, E-Mail oder subject')
    sub.add_parser('status', help='gespeicherte Accounts anzeigen')
    args = ap.parse_args()
    try:
        if args.cmd == 'login':
            if args.no_plan and args.enable_plan:
                raise OAuthError('--no-plan und --enable-plan schließen sich aus.')
            rec = login(
                args.account,
                args.new,
                args.enable_plan,
                not args.no_browser,
                args.debug,
                args.no_plan,
                args.discard_pending)
            print('Login erfolgreich:', _summary(rec))
            if not rec['plan_usage_enabled']:
                print(f"Hinweis: Scope {PLAN_SCOPE} nicht gewährt - keine Inferenz über den ChatGPT-Plan. Mit 'login --enable-plan' erneut anfragen oder anderen Abrechnungsweg (API-Key) nutzen.")
        elif args.cmd == 'refresh':
            print('Refresh erfolgreich:', _summary(refresh(args.account)))
        else:
            records = load_records()
            if not records:
                print('Keine Accounts gespeichert.')
            for r in records:
                print(_summary(r))
    except OAuthError as e:
        print(f'Fehler: {e}', file=sys.stderr)
        return 1
    return 0
if __name__ == '__main__':
    sys.exit(main())