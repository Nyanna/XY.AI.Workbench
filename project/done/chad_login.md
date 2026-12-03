Ich benötige ein rudimentäres Python Script das die OpenAI Anforderungen für einen Login erfüllt und das Ergebnis in einer Datei speichert.
Das Ergebnis soll in `~/.xy.ai.workbench` gespeichert werden.
Das Script soll auch einen Refresh durchführen können.
Das Script als `/home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py` erstellen.

# Registration and sign-in
Register an open-source client, validate the ID token and permissions, and store the user’s basic account info and credentials.

Start first-time registration with client_id=dynamic_agent_client, include the host’s ext_agent_host_id, and set agent_name_hint to your app’s actual name, used consistently across installations. After the user names and authorizes the agent, the callback returns its issued client_id. Save it with the registration for that ChatGPT account and reuse it for later sign-ins to the same account. Send the same ext_agent_host_id for the same host. dynamic_agent_client is the first-time registration entrypoint, not the client ID to save or use for token exchange. This direct flow needs neither a client secret nor a partner API key.

1. Choose a ChatGPT account and prepare the host

When the user first opens your tool, show a Sign in with ChatGPT button labeled Continue with ChatGPT, following the UI/UX Guidelines for approved OpenAI branding. On later launches, let them choose a saved ChatGPT account or add another account or workspace. Keep a new sign-in attempt separate from the active account until its identity is validated.

Choose and persist this host’s ext_agent_host_id before its first sign-in, or reuse its existing value for the same host. For initial dynamic registration, use your app’s actual name consistently as agent_name_hint. See A client vs. an agent host and Managing ChatGPT accounts for these choices.

2. Start authorization

Start your callback listener and generate a fresh random state, OIDC nonce, and PKCE verifier for each attempt. Keep those values and the exact callback URI until the callback completes.

For a new ChatGPT account, send client_id=dynamic_agent_client. Include your app’s agent_name_hint as well as the host’s ext_agent_host_id.

For a previously registered account, use its saved issued client_id instead of client_id=dynamic_agent_client. A retained id_token_hint identifies the original account; a saved email can also be sent as login_hint.

Expected returning sign-in: For routine reauthorization with an issued dynamic-client ID, without id_token_hint the user sees the account selector screen, then redirects, with no workspace selection or consent screen. With id_token_hint, the flow skips account selection and redirects. The client stays bound to its registered workspace.

Open the system browser at https://auth.openai.com/api/accounts/authorize and URL-encode each query parameter value. Send the following parameters in the authorization request:

Parameter	Value and purpose
client_id	dynamic_agent_client when the user registers their client for the first time. For future reauthorization through the regular OAuth flow, reuse the same issued client ID returned during registration.
agent_name_hint	Your app’s actual name, such as OpenClaw. Use it consistently across installations and include it only on initial dynamic-registration requests. Omit it from reauthorization with an issued client ID. The user can edit the name before approval; it is display metadata, not identity.
ext_agent_host_id	Required host identifier, distinct for each host.
id_token_hint	For reauthorization, the ID token retained from this account’s previous successful sign-in. The hint may be expired; it identifies the account, not a valid authenticated session. Omit it after signing out or if none was retained. Under the expected returning sign-in, it skips the unified session selector.
login_hint	For reauthorization, optional email hint, saved from this account’s validated ID token. For example, login_hint=user%40example.com. If you also send id_token_hint, keep both hints associated with the same selected ChatGPT account. Used to pre-select the user account as part of the OAuth flow.
response_type	code
redirect_uri	Use an HTTP loopback callback on 127.0.0.1 from initial registration onward, for example http://127.0.0.1:1455/auth/callback. Start the listener before opening the browser. Later sign-ins may use another available port, such as http://127.0.0.1:54321/auth/callback; only the port may vary. Keep the scheme, host, and path unchanged: /callback does not match /auth/callback. Within each authorization attempt, send the exact same URI, including its selected port, in the authorization request and code exchange. Do not substitute with localhost.
scope	Identity scopes: openid profile email. ChatGPT plan usage scopes: offline_access resource.invoke chatgpt.tokens.use.direct.
resource	https://api.openai.com/v1
state	A fresh random value bound to this authorization attempt; validate it on return.
nonce	A fresh random value for ID-token validation.
code_challenge_method	S256
code_challenge	The base64url-encoded SHA-256 digest of the PKCE verifier, without padding.
For a new registration, the user signs in and reviews the requested permissions in the browser. Returning sign-in follows the expected flow above. The browser then returns to your loopback callback.

3. Handle the callback and exchange the code

If the callback contains error=access_denied, validate state, stop the attempt, and do not exchange a code. See ChatGPT plan use isn’t enabled for authorizing it later. The new-registration callback supplies the client ID used in the exchange. A successful new registration returns code, state, and the issued client_id. The callback may also include scope, as shown below. On reauthorization, the callback may omit client_id; retain the exact client ID already associated with the pending request. If the callback supplies a different client ID, reject the result rather than replacing the selected account’s registration. Use the token response’s granted scopes when deciding whether ChatGPT plan usage is enabled:

YOUR_CALLBACK
  ?code=<AUTHORIZATION_CODE>
  &scope=chatgpt.tokens.use.direct+email+offline_access+openid+profile+resource.invoke
  &state=<ORIGINAL_STATE>
  &client_id=<ISSUED_CLIENT_ID>

Validate state against the pending authorization attempt and handle an OAuth error before using the result.
For new registration, retain the issued client_id, such as oaiapp_.... Do not save dynamic_agent_client as the connection’s issued ID. If a new-registration callback does not include an issued ID, treat registration as incomplete.
Exchange the code. POST a form-encoded authorization_code grant to https://auth.openai.com/api/accounts/oauth/token with the issued client_id, code, code_verifier, the same redirect_uri, and the same resource. No client secret is required.
If code exchange returns invalid_grant, discard that code and start a fresh authorization with the issued client ID retained for this attempt. The token endpoint returns the credentials and granted scopes used in the next steps.

4. Validate the ID token and ChatGPT plan permission

Validate the ID token. Verify its signature against OpenAI’s published JWKS. Check the issuer, audience against the issued client ID, expiration, and the nonce saved for this attempt. Use its validated sub as the account identity. Email and sub are not workspace identifiers; retain the issued client ID with the verified identity to keep registrations separate. The signature-validation example in On your website also applies here; this OSS flow remains a public client without a secret.

For a returning account, confirm the new ID token’s verified identity matches the selected account before replacing credentials. Check the token response’s granted scopes for chatgpt.tokens.use.direct before proceeding to inference. A valid ID token alone does not authorize ChatGPT plan usage.

5. Store credentials in a local file

Keep a separate protected credential record for each issued client ID and its verified account identity. Save the validated identity, tokens, granted scopes, and expiry information so the tool can resume and refresh after restart. Retain the ID token so your tool can provide id_token_hint on a later sign-in. Keep the stable host ID with the runtime it identifies. The example below shows one local credential record; paths and filenames are app-defined. The issued client ID comes from the new-registration callback. Build scopes from the returned, space-separated scope value.

{
  "email": "user@example.com",
  "issuer": "https://auth.openai.com",
  "subject": "<VALIDATED_ID_TOKEN_SUBJECT>",
  "client_id": "<ISSUED_CLIENT_ID>",
  "ext_agent_host_id": "urn:uuid:...",
  "id_token": "<ID_TOKEN>",
  "access_token": "<ACCESS_TOKEN>",
  "refresh_token": "<REFRESH_TOKEN>",
  "token_type": "Bearer",
  "expires_in": 3600,
  "scopes": [
    "chatgpt.tokens.use.direct",
    "email",
    "offline_access",
    "openid",
    "profile",
    "resource.invoke"
  ],
  "saved_at": "<UTC timestamp when your app receives this token response>"
}

Store credential files under an app-defined path such as ~/.config/YOUR_TOOL/. Write files atomically with owner-only permissions (0600 on Unix), and never commit or log them. Replace the access token, expiry, granted scopes, and rotating refresh token together after a successful refresh.

# Errors and recovery

Copy Page

Handle declined consent, admission failures, Responses errors, and revoked sessions.

## ChatGPT plan use isn’t enabled

This branch applies when consent is declined or the OAuth result lacks permission to use the user’s ChatGPT plan. Do not proceed to inference on this path.

After a successful OAuth exchange, check the returned scopes for `chatgpt.tokens.use.direct`. If the result contains a valid ID token without that permission, retain the sign-in but mark ChatGPT plan usage as disabled. A coding harness still needs a way to pay for inference, so offer a clear choice: enable ChatGPT plan usage or configure another supported billing path, such as the user’s own API key.

When the user explicitly chooses to enable ChatGPT plan usage from your tool’s settings, including after an earlier decline, repeat OAuth with the saved client ID and the **complete requested scope set**, explicitly including `chatgpt.tokens.use.direct`. Request consent with `force_reconsent=true` only after OpenAI confirms deployment for your integration; the existing OAuth `prompt=consent` mechanism remains supported before that rollout. Your app should not force consent on every ordinary sign-in. Recheck the granted scopes afterward. These are OAuth authorization parameters, not the unsupported Responses request-body `prompt` field.

## Errors and connection recovery

ChatGPT plan usage errors stop inference. OpenAI does not silently switch the request to another billing path. Preserve the actual HTTP status, response body shape, error code when present, and request ID.

### Before a stream opens

Do not assume every failure has the standard API `error` object. Direct-route admission can return a body such as `{"detail":"..."}` before a Responses request starts. Treat the message as diagnostic text, not a stable machine-readable code.

| Direct-admission status | Recovery                                                                                                                                     |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `401`                   | The required signed identity or direct permission was not accepted. Check the selected ChatGPT account and granted scopes.                   |
| `403`                   | A policy or permission check, such as the permitted serving region, prevented admission. Surface the restriction and verify the integration. |
| `503`                   | Direct routing is unavailable or not enabled. Preserve credentials and use bounded backoff for temporary failures.                           |

### Structured Responses errors

When a Responses-layer error object is returned, use its exact `error.code` and `error.param`. The following codes have specific recovery actions; they are not an exhaustive list of authentication, routing, or transport failures.

| Returned code                                                                     | HTTP status | What to do                                                                                                                                                                                                                                               |
| --------------------------------------------------------------------------------- | ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `subscription_sharing_user_not_eligible`                                          | 403         | ChatGPT plan usage is unavailable for the selected user, workspace, or policy. Explain the restriction; do not repeat the same request or loop through OAuth.                                                                                            |
| `subscription_sharing_usage_limit_exceeded`                                       | 429         | Pause new requests that use the user’s ChatGPT plan and link to [ChatGPT settings → Usage](https://chatgpt.com/settings/usage). Do not assume the entire plan is empty or infer a reset time from this code alone; an app-specific limit can also apply. |
| `subscription_sharing_usage_unavailable`                                          | 503         | Usage availability could not be checked. Preserve credentials and retry later with bounded backoff.                                                                                                                                                      |
| `subscription_sharing_unsupported_capability`                                     | 400         | Inspect `error.param` and remove the unsupported input, tool, execution feature, model, or service-tier override. Do not retry the same invalid body.                                                                                                    |
| `subscription_sharing_route_not_supported`                                        | 403         | Check the exact HTTP method and endpoint. The examples in [Models and inference](/siwc/token-sharing-open-source/models-and-inference) use `POST /v1/responses`; support for another client type or route is not permission to use it here.              |
| `subscription_sharing_invalid_user`                                               | 401         | The subscriber context could not be validated. Preserve the request ID and diagnose the credential failure. Ask the user to sign in again after confirmed revocation or a terminal refresh error.                                                        |
| `chatpass_v2_scope_not_authorized` or `chatpass_v2_invalid_authorization_context` | 403         | The signed permission context does not authorize the operation. Check the client and grant configuration rather than retrying or changing billing.                                                                                                       |
| `subscription_sharing_user_unavailable`                                           | 503         | User/workspace information is temporarily unavailable. Preserve credentials and retry with bounded backoff.                                                                                                                                              |

### Disconnection

OpenAI does not currently notify your tool when a user disconnects the app in ChatGPT settings. When a request or refresh confirms the disconnection, stop using the invalid token set and ask the user to sign in again. Do not erase credentials solely because of a temporary network or infrastructure failure.

## Refresh errors

Handle errors by their machine-readable code:

* **Unusable refresh token:** `invalid_grant` on refresh, `invalid_refresh_token`, `token_expired`, `refresh_token_expired`, `refresh_token_invalidated`, or `refresh_token_reused`. Clear unusable tokens and repeat OAuth with the saved issued client ID.
* **Invalid client:** `invalid_client`. Fix the client configuration.

SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 2044
Control Request:
```yaml
id: e9b8-8f-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    overwrite: false
    source: |
      #!/usr/bin/env python3
      """Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refresh.

      Verwendung:
          openai_oauth.py login [--new] [--account ACCOUNT] [--enable-plan] [--no-browser]
          openai_oauth.py refresh [--account ACCOUNT]
          openai_oauth.py status

      Ablage: ~/.xy.ai.workbench/
          openai_host.json                         -> stabile ext_agent_host_id
          openai_oauth_<client_id>_<subject>.json  -> Credential-Record je Account (0600)

      Abhängigkeit: pip install "PyJWT[crypto]"   (für die ID-Token-Signaturprüfung)
      """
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
          import jwt  # PyJWT
      except ImportError:
          sys.exit('PyJWT fehlt. Installieren mit: pip install "PyJWT[crypto]"')

      ISSUER = "https://auth.openai.com"
      AUTHORIZE_URL = f"{ISSUER}/api/accounts/authorize"
      TOKEN_URL = f"{ISSUER}/api/accounts/oauth/token"
      DISCOVERY_URL = f"{ISSUER}/.well-known/openid-configuration"
      DEFAULT_JWKS_URL = f"{ISSUER}/.well-known/jwks.json"
      RESOURCE = "https://api.openai.com/v1"
      BOOTSTRAP_CLIENT_ID = "dynamic_agent_client"
      AGENT_NAME_HINT = "xy.ai.workbench"
      SCOPES = ("openid profile email offline_access resource.invoke "
                "chatgpt.tokens.use.direct")
      PLAN_SCOPE = "chatgpt.tokens.use.direct"
      PREFERRED_PORT = 1455
      CALLBACK_PATH = "/auth/callback"
      CALLBACK_TIMEOUT = 300  # Sekunden
      USER_AGENT = "xy-ai-workbench-oauth/0.1"

      STORE_DIR = Path.home() / ".xy.ai.workbench"
      HOST_FILE = STORE_DIR / "openai_host.json"

      # Fehlercodes, bei denen der Refresh-Token unbrauchbar ist
      TERMINAL_REFRESH_ERRORS = {
          "invalid_grant", "invalid_refresh_token", "token_expired",
          "refresh_token_expired", "refresh_token_invalidated", "refresh_token_reused",
      }


      class OAuthError(Exception):
          def __init__(self, message: str, code: str | None = None):
              super().__init__(message)
              self.code = code


      # --------------------------------------------------------------------------- #
      # Speicher
      # --------------------------------------------------------------------------- #
      def _write_private(path: Path, data: dict) -> None:
          """Atomar schreiben, nur Besitzer darf lesen/schreiben."""
          STORE_DIR.mkdir(mode=0o700, parents=True, exist_ok=True)
          os.chmod(STORE_DIR, 0o700)
          tmp = path.with_name(f".{path.name}.{os.getpid()}.tmp")
          fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
          try:
              with os.fdopen(fd, "w", encoding="utf-8") as fh:
                  json.dump(data, fh, indent=2)
                  fh.flush()
                  os.fsync(fh.fileno())
              os.replace(tmp, path)
          finally:
              if tmp.exists():
                  tmp.unlink()


      def get_host_id() -> str:
          if HOST_FILE.exists():
              return json.loads(HOST_FILE.read_text(encoding="utf-8"))["ext_agent_host_id"]
          host_id = f"urn:uuid:{uuid.uuid4()}"
          _write_private(HOST_FILE, {"ext_agent_host_id": host_id})
          return host_id


      def record_path(client_id: str, subject: str) -> Path:
          safe = lambda s: re.sub(r"[^A-Za-z0-9._-]", "_", s)
          return STORE_DIR / f"openai_oauth_{safe(client_id)}_{safe(subject)}.json"


      def load_records() -> list[dict]:
          records = []
          for p in sorted(STORE_DIR.glob("openai_oauth_*.json")):
              try:
                  records.append(json.loads(p.read_text(encoding="utf-8")))
              except (OSError, json.JSONDecodeError):
                  print(f"Warnung: {p} nicht lesbar, übersprungen.", file=sys.stderr)
          return records


      def select_record(selector: str | None) -> dict | None:
          records = load_records()
          if selector:
              for r in records:
                  if selector in (r.get("client_id"), r.get("email"), r.get("subject")):
                      return r
              raise OAuthError(f"Kein gespeicherter Account für '{selector}'.")
          if len(records) > 1:
              raise OAuthError("Mehrere Accounts vorhanden, bitte --account angeben "
                               "(client_id, E-Mail oder subject).")
          return records[0] if records else None


      def utc_now() -> str:
          return datetime.now(timezone.utc).isoformat(timespec="seconds")


      # --------------------------------------------------------------------------- #
      # HTTP / Token-Endpoint
      # --------------------------------------------------------------------------- #
      def _http(url: str, data: dict | None = None) -> dict:
          body = urllib.parse.urlencode(data).encode() if data is not None else None
          req = urllib.request.Request(url, data=body, headers={
              "User-Agent": USER_AGENT,
              "Accept": "application/json",
              **({"Content-Type": "application/x-www-form-urlencoded"} if body else {}),
          })
          try:
              with urllib.request.urlopen(req, timeout=30) as resp:
                  return json.loads(resp.read().decode())
          except urllib.error.HTTPError as e:
              raw = e.read().decode(errors="replace")
              try:
                  payload = json.loads(raw)
              except json.JSONDecodeError:
                  payload = {}
              err = payload.get("error")
              if isinstance(err, dict):  # {"error": {"code": ...}}
                  code, desc = err.get("code"), err.get("message")
              else:
                  code, desc = err, payload.get("error_description") or payload.get("detail")
              rid = e.headers.get("x-request-id")
              raise OAuthError(f"HTTP {e.code} von {url}: code={code} {desc or raw[:200]}"
                               f"{' request-id=' + rid if rid else ''}", code=code) from None
          except urllib.error.URLError as e:
              raise OAuthError(f"Netzwerkfehler: {e.reason}") from None


      # --------------------------------------------------------------------------- #
      # ID-Token-Validierung
      # --------------------------------------------------------------------------- #
      def validate_id_token(id_token: str, client_id: str, nonce: str | None) -> dict:
          try:
              kid = jwt.get_unverified_header(id_token).get("kid")
              try:
                  jwks_url = _http(DISCOVERY_URL).get("jwks_uri", DEFAULT_JWKS_URL)
              except OAuthError:
                  jwks_url = DEFAULT_JWKS_URL
              keys = _http(jwks_url).get("keys", [])
              jwk = next((k for k in keys if k.get("kid") == kid), None)
              if jwk is None:
                  raise OAuthError(f"Kein JWKS-Schlüssel für kid={kid}.")
              claims = jwt.decode(
                  id_token,
                  jwt.PyJWK(jwk).key,
                  algorithms=["RS256"],
                  audience=client_id,
                  issuer=ISSUER,
                  options={"require": ["exp", "iss", "aud", "sub"]},
              )
          except jwt.PyJWTError as e:
              raise OAuthError(f"ID-Token ungültig: {e}") from None
          if nonce is not None and claims.get("nonce") != nonce:
              raise OAuthError("ID-Token ungültig: nonce stimmt nicht überein.")
          return claims


      # --------------------------------------------------------------------------- #
      # Loopback-Callback
      # --------------------------------------------------------------------------- #
      class _CallbackServer(HTTPServer):
          result: dict | None = None


      class _Handler(BaseHTTPRequestHandler):
          def do_GET(self):  # noqa: N802
              parsed = urllib.parse.urlparse(self.path)
              if parsed.path != CALLBACK_PATH:
                  self.send_error(404)
                  return
              params = {k: v[0] for k, v in urllib.parse.parse_qs(parsed.query).items()}
              self.server.result = params  # type: ignore[attr-defined]
              ok = "error" not in params
              msg = "Anmeldung abgeschlossen. Dieses Fenster kann geschlossen werden." if ok \
                  else f"Anmeldung fehlgeschlagen: {html.escape(params.get('error', ''))}"
              body = f"<!doctype html><meta charset=utf-8><p>{msg}</p>".encode()
              self.send_response(200)
              self.send_header("Content-Type", "text/html; charset=utf-8")
              self.send_header("Content-Length", str(len(body)))
              self.end_headers()
              self.wfile.write(body)

          def log_message(self, *args):  # nichts loggen (Codes in URLs)
              pass


      def start_listener() -> _CallbackServer:
          for port in (PREFERRED_PORT, 0):  # 0 = beliebiger freier Port
              try:
                  srv = _CallbackServer(("127.0.0.1", port), _Handler)
                  srv.timeout = 1
                  return srv
              except OSError:
                  continue
          raise OAuthError("Konnte keinen Loopback-Listener starten.")


      # --------------------------------------------------------------------------- #
      # Login
      # --------------------------------------------------------------------------- #
      def _b64url(b: bytes) -> str:
          return base64.urlsafe_b64encode(b).rstrip(b"=").decode()


      def login(selector: str | None, force_new: bool, enable_plan: bool, open_browser: bool) -> dict:
          existing = None if force_new else select_record(selector)
          host_id = get_host_id()

          state = secrets.token_urlsafe(32)
          nonce = secrets.token_urlsafe(32)
          verifier = _b64url(secrets.token_bytes(64))
          challenge = _b64url(hashlib.sha256(verifier.encode()).digest())

          server = start_listener()
          redirect_uri = f"http://127.0.0.1:{server.server_address[1]}{CALLBACK_PATH}"
          try:
              params = {
                  "client_id": existing["client_id"] if existing else BOOTSTRAP_CLIENT_ID,
                  "ext_agent_host_id": host_id,
                  "response_type": "code",
                  "redirect_uri": redirect_uri,
                  "scope": SCOPES,
                  "resource": RESOURCE,
                  "state": state,
                  "nonce": nonce,
                  "code_challenge_method": "S256",
                  "code_challenge": challenge,
              }
              if existing:
                  if existing.get("id_token"):
                      params["id_token_hint"] = existing["id_token"]
                  if existing.get("email"):
                      params["login_hint"] = existing["email"]
              else:
                  params["agent_name_hint"] = AGENT_NAME_HINT
              if enable_plan:
                  params["prompt"] = "consent"

              url = f"{AUTHORIZE_URL}?{urllib.parse.urlencode(params, quote_via=urllib.parse.quote)}"
              print("Öffne Browser zur Anmeldung bei ChatGPT ...")
              if not (open_browser and webbrowser.open(url)):
                  print(f"Bitte diese URL im Browser öffnen:\n{url}")

              deadline = time.monotonic() + CALLBACK_TIMEOUT
              while server.result is None and time.monotonic() < deadline:
                  server.handle_request()
              cb = server.result
          finally:
              server.server_close()

          if cb is None:
              raise OAuthError("Timeout: Kein Callback empfangen.")
          if not secrets.compare_digest(cb.get("state", ""), state):
              raise OAuthError("Ungültiger state im Callback.")
          if cb.get("error"):
              raise OAuthError(f"Autorisierung abgelehnt/fehlgeschlagen: {cb['error']} "
                               f"{cb.get('error_description', '')}", code=cb["error"])
          code = cb.get("code")
          if not code:
              raise OAuthError("Callback enthält keinen code.")

          cb_client = cb.get("client_id")
          if existing:
              client_id = existing["client_id"]
              if cb_client and cb_client != client_id:
                  raise OAuthError("Callback liefert abweichende client_id, Ergebnis verworfen.")
          else:
              if not cb_client or cb_client == BOOTSTRAP_CLIENT_ID:
                  raise OAuthError("Registrierung unvollständig: keine ausgestellte client_id.")
              client_id = cb_client

          tokens = _http(TOKEN_URL, {
              "grant_type": "authorization_code",
              "client_id": client_id,
              "code": code,
              "code_verifier": verifier,
              "redirect_uri": redirect_uri,
              "resource": RESOURCE,
          })
          for key in ("access_token", "id_token"):
              if not tokens.get(key):
                  raise OAuthError(f"Token-Antwort ohne {key}.")

          claims = validate_id_token(tokens["id_token"], client_id, nonce)
          if existing and claims["sub"] != existing["subject"]:
              raise OAuthError("Verifizierte Identität weicht vom gewählten Account ab; "
                               "Credentials werden nicht ersetzt.")

          scopes = sorted(str(tokens.get("scope") or cb.get("scope") or "").split())
          record = {
              "email": claims.get("email") or (existing or {}).get("email"),
              "issuer": ISSUER,
              "subject": claims["sub"],
              "client_id": client_id,
              "ext_agent_host_id": host_id,
              "id_token": tokens["id_token"],
              "access_token": tokens["access_token"],
              "refresh_token": tokens.get("refresh_token"),
              "token_type": tokens.get("token_type", "Bearer"),
              "expires_in": tokens.get("expires_in", 3600),
              "scopes": scopes,
              "plan_usage_enabled": PLAN_SCOPE in scopes,
              "saved_at": utc_now(),
          }
          _write_private(record_path(client_id, claims["sub"]), record)
          return record


      # --------------------------------------------------------------------------- #
      # Refresh
      # --------------------------------------------------------------------------- #
      def refresh(selector: str | None) -> dict:
          rec = select_record(selector)
          if rec is None:
              raise OAuthError("Kein gespeicherter Account. Zuerst 'login' ausführen.")
          if not rec.get("refresh_token"):
              raise OAuthError("Kein Refresh-Token vorhanden. Bitte erneut 'login' ausführen.")

          path = record_path(rec["client_id"], rec["subject"])
          try:
              tokens = _http(TOKEN_URL, {
                  "grant_type": "refresh_token",
                  "client_id": rec["client_id"],
                  "refresh_token": rec["refresh_token"],
              })
          except OAuthError as e:
              if e.code in TERMINAL_REFRESH_ERRORS:
                  # unbrauchbare Tokens löschen, id_token bleibt als id_token_hint erhalten
                  rec.update(access_token=None, refresh_token=None, saved_at=utc_now())
                  _write_private(path, rec)
                  raise OAuthError(f"{e} -> Tokens verworfen, bitte erneut 'login' ausführen.",
                                   code=e.code) from None
              if e.code == "invalid_client":
                  raise OAuthError(f"{e} -> Client-Konfiguration prüfen.", code=e.code) from None
              raise  # temporäre Fehler: Credentials unverändert lassen

          if not tokens.get("access_token"):
              raise OAuthError("Refresh-Antwort ohne access_token.")

          id_token = rec.get("id_token")
          if tokens.get("id_token"):
              claims = validate_id_token(tokens["id_token"], rec["client_id"], None)
              if claims["sub"] != rec["subject"]:
                  raise OAuthError("Refresh lieferte abweichende Identität; verworfen.")
              id_token = tokens["id_token"]

          scopes = (sorted(tokens["scope"].split()) if tokens.get("scope") else rec.get("scopes", []))
          # Access-Token, Ablauf, Scopes und rotierenden Refresh-Token gemeinsam ersetzen
          rec.update(
              id_token=id_token,
              access_token=tokens["access_token"],
              refresh_token=tokens.get("refresh_token") or rec["refresh_token"],
              token_type=tokens.get("token_type", rec.get("token_type", "Bearer")),
              expires_in=tokens.get("expires_in", 3600),
              scopes=scopes,
              plan_usage_enabled=PLAN_SCOPE in scopes,
              saved_at=utc_now(),
          )
          _write_private(path, rec)
          return rec


      # --------------------------------------------------------------------------- #
      # CLI
      # --------------------------------------------------------------------------- #
      def _summary(rec: dict) -> str:
          saved = datetime.fromisoformat(rec["saved_at"])
          expires = saved.timestamp() + int(rec.get("expires_in") or 0)
          left = int(expires - time.time())
          state = f"läuft in {left}s ab" if left > 0 else "abgelaufen"
          if not rec.get("access_token"):
              state = "kein Token (Login nötig)"
          plan = "ja" if rec.get("plan_usage_enabled") else "NEIN"
          return (f"{rec.get('email')}  client_id={rec['client_id']}  "
                  f"access_token: {state}  ChatGPT-Plan-Nutzung: {plan}")


      def main() -> int:
          ap = argparse.ArgumentParser(description=__doc__,
                                       formatter_class=argparse.RawDescriptionHelpFormatter)
          sub = ap.add_subparsers(dest="cmd", required=True)

          p_login = sub.add_parser("login", help="Anmeldung mit ChatGPT")
          p_login.add_argument("--new", action="store_true", help="neuen Account registrieren")
          p_login.add_argument("--account", help="client_id, E-Mail oder subject")
          p_login.add_argument("--enable-plan", action="store_true",
                               help="ChatGPT-Plan-Nutzung erneut anfragen (prompt=consent)")
          p_login.add_argument("--no-browser", action="store_true", help="URL nur ausgeben")

          p_ref = sub.add_parser("refresh", help="Tokens erneuern")
          p_ref.add_argument("--account", help="client_id, E-Mail oder subject")

          sub.add_parser("status", help="gespeicherte Accounts anzeigen")
          args = ap.parse_args()

          try:
              if args.cmd == "login":
                  rec = login(args.account, args.new, args.enable_plan, not args.no_browser)
                  print("Login erfolgreich:", _summary(rec))
                  if not rec["plan_usage_enabled"]:
                      print(f"Hinweis: Scope {PLAN_SCOPE} nicht gewährt - keine Inferenz über den "
                            "ChatGPT-Plan. Mit 'login --enable-plan' erneut anfragen oder "
                            "anderen Abrechnungsweg (API-Key) nutzen.")
              elif args.cmd == "refresh":
                  print("Refresh erfolgreich:", _summary(refresh(args.account)))
              else:
                  records = load_records()
                  if not records:
                      print("Keine Accounts gespeichert.")
                  for r in records:
                      print(_summary(r))
          except OAuthError as e:
              print(f"Fehler: {e}", file=sys.stderr)
              return 1
          return 0


      if __name__ == "__main__":
          sys.exit(main())
  reason: Das gewünschte OAuth-Script (Login + Refresh) unter dem angegebenen Pfad anlegen.
```
/answer e9b8-8f-0 allow
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 34475, in: 4, out: 12304, reason: 0, read: 11161, write: 22167, start: 1796335821188, end: 1796335832829, time: 11572, total: 72369, io: 0, control: 69, sent: 0, recv: 276
Ich habe das Script unter `/home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py` angelegt. Ich habe es weder ausgeführt noch getestet.

**Voraussetzung:** `pip install "PyJWT[crypto]"`. Es prüft die Signatur des ID-Tokens gegen das JWKS von OpenAI. Alles andere nutzt nur die Standardbibliothek.

**Aufruf**
```bash
python3 scripts/openai_oauth.py login                # erste Registrierung oder Re-Login des gespeicherten Accounts
python3 scripts/openai_oauth.py login --new          # weiteren Account registrieren
python3 scripts/openai_oauth.py login --enable-plan  # ChatGPT-Plan-Nutzung erneut anfragen (prompt=consent)
python3 scripts/openai_oauth.py refresh              # Tokens erneuern
python3 scripts/openai_oauth.py status
```
Bei mehreren Accounts wählst du mit `--account` (`client_id`, E-Mail oder `subject`). Mit `--no-browser` gibt `login` nur die URL aus.

**Ablauf beim Login**
- **Start:** Das Script startet einen Listener auf `127.0.0.1:1455` und weicht auf einen freien Port aus, falls 1455 belegt ist. Für jeden Versuch erzeugt es `state`, `nonce` und einen PKCE-Verifier (S256) neu.
- **Erste Registrierung:** Sie läuft mit `client_id=dynamic_agent_client`, `agent_name_hint=xy.ai.workbench` und der `ext_agent_host_id`. Gespeichert wird die im Callback ausgestellte `client_id`. Fehlt sie, bricht das Script ab.
- **Wiederholter Login:** Er nutzt die gespeicherte `client_id`. `id_token_hint` und `login_hint` kommen aus dem gespeicherten Record, `agent_name_hint` entfällt.
- **Callback:** Das Script prüft `state`, `error` und eine abweichende `client_id`. Danach tauscht es den Code gegen Tokens.
- **ID-Token:** Das Script prüft Signatur, Issuer, Audience, Ablaufzeit und `nonce`. Bei einem erneuten Login muss `sub` zum gewählten Account passen, sonst werden die Credentials nicht überschrieben.
- **Scope:** Fehlt `chatgpt.tokens.use.direct`, speichert das Script die Anmeldung mit `plan_usage_enabled: false` und gibt einen Hinweis aus.

**Refresh**
- **Ersetzt:** Er ersetzt Access-Token, Ablaufzeit, Scopes und den rotierenden Refresh-Token zusammen. Das ID-Token bleibt erhalten, wenn die Antwort keins liefert.
- **Unbrauchbarer Refresh-Token:** Bei `invalid_grant`, `invalid_refresh_token`, `token_expired`, `refresh_token_expired`, `refresh_token_invalidated` oder `refresh_token_reused` löscht das Script Access- und Refresh-Token. Das ID-Token bleibt als `id_token_hint` erhalten, und du musst `login` neu ausführen.
- **Temporäre Fehler:** Bei Netzwerk- oder Serverfehlern bleiben die Credentials unverändert.
- **`invalid_client`:** Das Script meldet nur den Konfigurationsfehler.

**Speicherort**
Du hast `~/.xy.ai.workbench` angegeben und von einer Datei gesprochen. Ich habe das als Verzeichnis (Modus 0700) umgesetzt, mit zwei Arten von Dateien darin:
- `openai_host.json` enthält die stabile `ext_agent_host_id`.
- `openai_oauth_<client_id>_<sub>.json` ist der Credential-Record im Format aus der Doku. Pro Account gibt es eine eigene Datei, und `plan_usage_enabled` ist zusätzlich enthalten.

Alle Dateien werden atomar mit 0600 geschrieben. Tokens werden nicht geloggt.

Wenn `~/.xy.ai.workbench` selbst eine einzelne Datei sein soll, sag Bescheid, dann passe ich das an.
user@xy:~/xyan/xy.ai.workbench/scripts$ python3 openai_oauth.py login
  File "/home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py", line 3
    from __future__ import annotations
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
SyntaxError: from __future__ imports must occur at the beginning of the file
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 155
Control Request:
```yaml
id: e9b8-90-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/scripts
    pattern: ^
    file_include_mask:
    - openai_oauth.py
    limit: 30
    intent: locate_error
  reason: "Kopf der Datei prüfen, um die Ursache des SyntaxError bei `from __future__` zu finden."
```
/answer e9b8-90-0 allow
Control Request:
```yaml
id: e9b8-91-90
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/scripts
```
/answer e9b8-91-90 allow
Control Request:
```yaml
id: e9b8-92-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
  reason: "Outline und Anfang der Datei lesen, um zu sehen, was vor dem __future__-Import steht."
```
/answer e9b8-92-0 allow
Control Request:
```yaml
id: e9b8-93-92
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: fwGBve|36FcS4
          excert: '''#!/usr/bin/env python3'''
        - id: g7S1mj|xjxJog
          excert: "'Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refre…"
        - id: 5VUlLh|Faw5ll
          excert: from __future__ import annotations
        - id: h2Mt33|xwa15a
          excert: "try:"
        - id: 6GnT56|Kac1CJ
          excert: SCOPES = 'openid profile email offline_access resource.invoke chatgpt.tokens.us…
        - id: mp1BBi|0hVLkT
          excert: "TERMINAL_REFRESH_ERRORS = {"
        - id: OAuthError
          excert: "class OAuthError(Exception):"
          children:
          - id: OAuthError.init
            excert: "def __init__(self, message: str, code: str | None=None):"
        - id: iz0N40|abMngQ
          excert: '''# --------------------------------------------------------------------------- …'
        - id: write_private
          excert: "def _write_private(path: Path, data: dict) -> None:"
          docstring: "Atomar schreiben, nur Besitzer darf lesen/schreiben."
        - id: get_host_id
          excert: "def get_host_id() -> str:"
        - id: record_path
          excert: "def record_path(client_id: str, subject: str) -> Path:"
        - id: load_records
          excert: "def load_records() -> list[dict]:"
        - id: select_record
          excert: "def select_record(selector: str | None) -> dict | None:"
        - id: utc_now
          excert: "def utc_now() -> str:"
        - id: iz0N40|QYQcuQ
          excert: '''# --------------------------------------------------------------------------- …'
        - id: http
          excert: "def _http(url: str, data: dict | None=None) -> dict:"
        - id: iz0N40|D4erdO
          excert: '''# --------------------------------------------------------------------------- …'
        - id: validate_id_token
          excert: "def validate_id_token(id_token: str, client_id: str, nonce: str | None) -> dict:"
        - id: iz0N40|L5avkK
          excert: '''# --------------------------------------------------------------------------- …'
        - id: CallbackServer
          excert: "class _CallbackServer(HTTPServer):"
        - id: Handler
          excert: "class _Handler(BaseHTTPRequestHandler):"
          docstring: "# noqa: N802"
          children:
          - id: Handler.f8vhJV|4oIfa3
            excert: "'# noqa: N802'"
          - id: Handler.do_GET
            excert: "def do_GET(self):"
          - id: Handler.VRi672|KE15nu
            excert: '''# nichts loggen (Codes in URLs)'''
          - id: Handler.log_message
            excert: "def log_message(self, *args):"
        - id: start_listener
          excert: "def start_listener() -> _CallbackServer:"
          docstring: "# 0 = beliebiger freier Port"
        - id: iz0N40|JPYfOZ
          excert: '''# --------------------------------------------------------------------------- …'
        - id: b64url
          excert: "def _b64url(b: bytes) -> str:"
        - id: login
          excert: "def login(selector: str | None, force_new: bool, enable_plan: bool, open_browser: bool) -> dict:"
        - id: iz0N40|FgCWR8
          excert: '''# --------------------------------------------------------------------------- …'
        - id: refresh
          excert: "def refresh(selector: str | None) -> dict:"
        - id: iz0N40|VvEGiB
          excert: '''# --------------------------------------------------------------------------- …'
        - id: summary
          excert: "def _summary(rec: dict) -> str:"
        - id: main
          excert: "def main() -> int:"
        - id: ehLeJq|07g9mi
          excert: "if __name__ == '__main__':"
```
/answer e9b8-93-92 allow
ReasoningToken: 301
Control Request:
```yaml
id: e9b8-94-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    ids:
    - fwGBve|36FcS4
    - g7S1mj|xjxJog
    - 5VUlLh|Faw5ll
  reason: "Den Docstring-Knoten und den __future__-Import im Volltext lesen, um die tatsächliche Dateistruktur zu sehen."
```
/answer e9b8-94-0 allow
Control Request:
```yaml
id: e9b8-95-94
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: fwGBve|36FcS4
          type: statements
          code: '''#!/usr/bin/env python3'''
        - id: g7S1mj|xjxJog
          type: statements
          code: "'Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refresh.\\n\\nVerwendung:\\n    openai_oauth.py login [--new] [--account ACCOUNT] [--enable-plan] [--no-browser]\\n    openai_oauth.py refresh [--account ACCOUNT]\\n    openai_oauth.py status\\n\\nAblage: ~/.xy.ai.workbench/\\n    openai_host.json                         -> stabile ext_agent_host_id\\n    openai_oauth_<client_id>_<subject>.json  -> Credential-Record je Account (0600)\\n\\nAbhängigkeit: pip install \"PyJWT[crypto]\"   (für die ID-Token-Signaturprüfung)\\n'"
        - id: 5VUlLh|Faw5ll
          type: imports
          code: |-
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
```
/answer e9b8-95-94 allow
ReasoningToken: 358
Control Request:
```yaml
id: e9b8-96-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/scripts
    pattern: ^(#!|'|"|from __future__|Rudiment)
    file_include_mask:
    - openai_oauth.py
    limit: 10
    intent: locate_error
  reason: Die tatsächlichen ersten Zeilen der Datei auf der Platte prüfen (Shebang/Docstring).
```
/answer e9b8-96-0 allow
Control Request:
```yaml
id: e9b8-97-96
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/scripts
```
/answer e9b8-97-96 allow
ReasoningToken: 21
Control Request:
```yaml
id: e9b8-98-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    lineno: 1
    end_lineno: 3
  reason: "Zeilen 1–3 der Datei als Knoten abrufen, um die echte Quelltextgestalt zu sehen."
```
/answer e9b8-98-0 allow
Control Request:
```yaml
id: e9b8-99-98
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: fwGBve|36FcS4
          code: '''#!/usr/bin/env python3'''
        - id: g7S1mj|xjxJog
          code: "'Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refresh.\\n\\nVerwendung:\\n    openai_oauth.py login [--new] [--account ACCOUNT] [--enable-plan] [--no-browser]\\n    openai_oauth.py refresh [--account ACCOUNT]\\n    openai_oauth.py status\\n\\nAblage: ~/.xy.ai.workbench/\\n    openai_host.json                         -> stabile ext_agent_host_id\\n    openai_oauth_<client_id>_<subject>.json  -> Credential-Record je Account (0600)\\n\\nAbhängigkeit: pip install \"PyJWT[crypto]\"   (für die ID-Token-Signaturprüfung)\\n'"
        - id: 5VUlLh|Faw5ll
          code: |-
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
```
/answer e9b8-99-98 allow
Thinking:
Die Ursache liegt bei der Shebang-Zeile, die beim Anlegen als String-Statement gespeichert wurde und `from __future__` unzulässig macht. Ich entferne sie jetzt.


Control Request:
```yaml
id: e9b8-9a-0
tool: ast_edit
arguments:
  delete:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: fwGBve|36FcS4
  reason: "Die fälschlich als String-Statement abgelegte Shebang-Zeile entfernen, damit der Docstring wieder an erster Stelle steht und `from __future__` gültig ist."
```
/answer e9b8-9a-0 allow
ReasoningToken: 176
Control Request:
```yaml
id: e9b8-9b-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    lineno: 1
    end_lineno: 2
  reason: "Prüfen, dass der Docstring jetzt das erste Statement der Datei ist."
```
/answer e9b8-9b-0 allow
Control Request:
```yaml
id: e9b8-9c-9b
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: g7S1mj|xjxJog
          code: "'Rudimentärer OpenAI-/ChatGPT-OAuth-Login (öffentlicher Client, PKCE) mit Refresh.\\n\\nVerwendung:\\n    openai_oauth.py login [--new] [--account ACCOUNT] [--enable-plan] [--no-browser]\\n    openai_oauth.py refresh [--account ACCOUNT]\\n    openai_oauth.py status\\n\\nAblage: ~/.xy.ai.workbench/\\n    openai_host.json                         -> stabile ext_agent_host_id\\n    openai_oauth_<client_id>_<subject>.json  -> Credential-Record je Account (0600)\\n\\nAbhängigkeit: pip install \"PyJWT[crypto]\"   (für die ID-Token-Signaturprüfung)\\n'"
```
/answer e9b8-9c-9b allow
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 0, in: 0, out: 0, reason: 0, read: 0, write: 0, start: 1796336030062, end: 1796336031161, time: 1058, total: 101200, io: 0, control: 41, sent: 0, recv: 2
Cannot read STDOUT: the CLI process is not started (uuid=7587c05f-5697-45b3-b809-f5b4fc72a37b, processAlive=false). A prompt must be sent (writeLine) before reading.
user@xy:~/xyan/xy.ai.workbench/scripts$ python3 openai_oauth.py login
Öffne Browser zur Anmeldung bei ChatGPT ...
Fehler: HTTP 400 von https://auth.openai.com/api/accounts/oauth/token: code=invalid_grant {
  "error": "invalid_grant"
} request-id=cf8bba0e-ea4a-498a-897d-b68d7fc22846
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Der Token-Endpunkt hat den Code mit `invalid_grant` abgelehnt. Die Doku nennt für diesen Fall einen festen Ablauf: den Code verwerfen und die Autorisierung mit der ausgestellten `client_id` neu starten. Mein Script bricht stattdessen ab. Ich baue den automatischen Retry ein und füge eine `--debug`-Option ohne geheime Werte hinzu.
Control Request:
```yaml
id: e9b8-9d-0
tool: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: login
    source: |-
      def _attempt(client_id: str | None, existing: dict | None, host_id: str,
                   enable_plan: bool, open_browser: bool, debug: bool) -> dict:
          """Ein Autorisierungsversuch. client_id=None -> Erstregistrierung."""
          state = secrets.token_urlsafe(32)
          nonce = secrets.token_urlsafe(32)
          verifier = _b64url(secrets.token_bytes(64))
          challenge = _b64url(hashlib.sha256(verifier.encode()).digest())

          server = start_listener()
          redirect_uri = f"http://127.0.0.1:{server.server_address[1]}{CALLBACK_PATH}"
          try:
              params = {
                  "client_id": client_id or BOOTSTRAP_CLIENT_ID,
                  "ext_agent_host_id": host_id,
                  "response_type": "code",
                  "redirect_uri": redirect_uri,
                  "scope": SCOPES,
                  "resource": RESOURCE,
                  "state": state,
                  "nonce": nonce,
                  "code_challenge_method": "S256",
                  "code_challenge": challenge,
              }
              if existing:
                  if existing.get("id_token"):
                      params["id_token_hint"] = existing["id_token"]
                  if existing.get("email"):
                      params["login_hint"] = existing["email"]
              elif client_id is None:
                  params["agent_name_hint"] = AGENT_NAME_HINT
              if enable_plan:
                  params["prompt"] = "consent"

              if debug:
                  print(f"[debug] authorize: client_id={params['client_id']} "
                        f"redirect_uri={redirect_uri} params={sorted(params)}", file=sys.stderr)
              url = f"{AUTHORIZE_URL}?{urllib.parse.urlencode(params, quote_via=urllib.parse.quote)}"
              print("Öffne Browser zur Anmeldung bei ChatGPT ...")
              if not (open_browser and webbrowser.open(url)):
                  print(f"Bitte diese URL im Browser öffnen:\n{url}")

              deadline = time.monotonic() + CALLBACK_TIMEOUT
              while server.result is None and time.monotonic() < deadline:
                  server.handle_request()
              cb = server.result
          finally:
              server.server_close()

          if cb is None:
              raise OAuthError("Timeout: Kein Callback empfangen.")
          if debug:
              print(f"[debug] callback-Parameter: {sorted(cb)} client_id={cb.get('client_id')} "
                    f"scope={cb.get('scope')}", file=sys.stderr)
          if not secrets.compare_digest(cb.get("state", ""), state):
              raise OAuthError("Ungültiger state im Callback.")
          if cb.get("error"):
              raise OAuthError(f"Autorisierung abgelehnt/fehlgeschlagen: {cb['error']} "
                               f"{cb.get('error_description', '')}", code=cb["error"])
          code = cb.get("code")
          if not code:
              raise OAuthError("Callback enthält keinen code.")

          cb_client = cb.get("client_id")
          if client_id:
              if cb_client and cb_client != client_id:
                  raise OAuthError("Callback liefert abweichende client_id, Ergebnis verworfen.")
              issued = client_id
          else:
              if not cb_client or cb_client == BOOTSTRAP_CLIENT_ID:
                  raise OAuthError("Registrierung unvollständig: keine ausgestellte client_id.")
              issued = cb_client

          if debug:
              print(f"[debug] token-exchange: client_id={issued} redirect_uri={redirect_uri} "
                    f"resource={RESOURCE}", file=sys.stderr)
          try:
              tokens = _http(TOKEN_URL, {
                  "grant_type": "authorization_code",
                  "client_id": issued,
                  "code": code,
                  "code_verifier": verifier,
                  "redirect_uri": redirect_uri,
                  "resource": RESOURCE,
              })
          except OAuthError as e:
              if e.code == "invalid_grant":
                  e.issued_client_id = issued  # type: ignore[attr-defined]
              raise
          for key in ("access_token", "id_token"):
              if not tokens.get(key):
                  raise OAuthError(f"Token-Antwort ohne {key}.")

          claims = validate_id_token(tokens["id_token"], issued, nonce)
          if existing and claims["sub"] != existing["subject"]:
              raise OAuthError("Verifizierte Identität weicht vom gewählten Account ab; "
                               "Credentials werden nicht ersetzt.")

          scopes = sorted(str(tokens.get("scope") or cb.get("scope") or "").split())
          record = {
              "email": claims.get("email") or (existing or {}).get("email"),
              "issuer": ISSUER,
              "subject": claims["sub"],
              "client_id": issued,
              "ext_agent_host_id": host_id,
              "id_token": tokens["id_token"],
              "access_token": tokens["access_token"],
              "refresh_token": tokens.get("refresh_token"),
              "token_type": tokens.get("token_type", "Bearer"),
              "expires_in": tokens.get("expires_in", 3600),
              "scopes": scopes,
              "plan_usage_enabled": PLAN_SCOPE in scopes,
              "saved_at": utc_now(),
          }
          _write_private(record_path(issued, claims["sub"]), record)
          return record


      def login(selector: str | None, force_new: bool, enable_plan: bool,
                open_browser: bool, debug: bool = False) -> dict:
          existing = None if force_new else select_record(selector)
          host_id = get_host_id()
          try:
              return _attempt(existing["client_id"] if existing else None, existing,
                              host_id, enable_plan, open_browser, debug)
          except OAuthError as e:
              issued = getattr(e, "issued_client_id", None)
              if e.code == "invalid_grant" and issued and existing is None:
                  # Laut Doku: Code verwerfen, neu autorisieren mit der ausgestellten client_id
                  print("Code abgelehnt (invalid_grant). Neue Autorisierung mit der "
                        f"ausgestellten client_id {issued} ...")
                  return _attempt(issued, None, host_id, enable_plan, open_browser, debug)
              raise
  reason: "login() umbauen: bei invalid_grant nach Neuregistrierung automatisch einmal mit der ausgestellten client_id neu autorisieren (laut Doku), plus --debug-Ausgabe ohne Geheimnisse."
```
/answer e9b8-9d-0 allow
ReasoningToken: 1548
Control Request:
```yaml
id: e9b8-9e-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "    p_login.add_argument(\"--no-browser\", action=\"store_true\", help=\"URL nur ausgeben\")"
    new_text: |2-
          p_login.add_argument("--no-browser", action="store_true", help="URL nur ausgeben")
          p_login.add_argument("--debug", action="store_true",
                               help="Ablaufdetails ohne Geheimnisse auf stderr ausgeben")
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "rec = login(args.account, args.new, args.enable_plan, not args.no_browser)"
    new_text: |-
      rec = login(args.account, args.new, args.enable_plan,
                              not args.no_browser, args.debug)
  reason: CLI um --debug erweitern und an login() durchreichen.
```
/answer e9b8-9e-0 allow
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 55799, in: 20, out: 20455, reason: 0, read: 221098, write: 35324, start: 1796336195978, end: 1796336204233, time: 8190, total: 138920, io: 0, control: 65, sent: 0, recv: 139
Ich habe das Script angepasst, aber nicht ausgeführt. Ob der Retry das Problem löst, weiß ich deshalb noch nicht.

**Was passiert war:** Der Browser-Teil lief durch, denn der Callback kam an und `state` stimmte. Erst der Tausch des Codes am Token-Endpunkt wurde mit `invalid_grant` abgelehnt. Die Doku sagt für diesen Fall: den Code verwerfen und neu autorisieren, und zwar mit der ausgestellten `client_id`, nicht mehr mit `dynamic_agent_client`. Das hat mein Script nicht gemacht.

**Was jetzt anders ist:**
- Wenn der Tausch nach einer Erstregistrierung mit `invalid_grant` scheitert, startet `login` automatisch einen zweiten Versuch. Er läuft mit der ausgestellten `client_id` aus dem Callback und ohne `agent_name_hint`. Wegen der bestehenden Browser-Sitzung sollte er nur kurz durchlaufen.
- Der Retry läuft genau einmal. Scheitert auch der zweite Versuch, bricht das Script mit dem Fehler ab.
- Mit `--debug` gibt `login` auf stderr den Ablauf aus: `client_id`, `redirect_uri`, die Namen der Callback-Parameter und der gesendeten Parameter. Tokens, Code und Verifier stehen nicht darin.

**Nächster Schritt:**
```bash
python3 openai_oauth.py login --debug
```
Wenn es weiterhin scheitert, schick mir die `[debug]`-Zeilen und die Fehlermeldung mit der request-id. Die Zeilen enthalten keine Geheimnisse. Daran sehe ich, ob der Callback eine `client_id` geliefert hat und ob `redirect_uri` und `resource` in beiden Schritten gleich waren.
Eine Minute
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 56570, in: 22, out: 20513, reason: 0, read: 256422, write: 36035, start: 1796336401245, end: 1796336403702, time: 2414, total: 141334, io: 0, control: 43, sent: 1, recv: 25
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Alles klar, ich warte. Sag Bescheid, wenn du den Lauf mit `login --debug` gemacht hast oder etwas anderes brauchst.

Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 56690, in: 24, out: 20540, reason: 0, read: 292457, write: 36126, start: 1796336650742, end: 1796336652697, time: 1910, total: 143244, io: 0, control: 45, sent: 1, recv: 14
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Ich warte weiter. Melde dich, wenn du so weit bist.
Welcher scope wird angefordert?
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 57065, in: 26, out: 20846, reason: 0, read: 328583, write: 36193, start: 1796336726434, end: 1796336729761, time: 3284, total: 146528, io: 0, control: 43, sent: 1, recv: 65
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Das Script fordert diese sechs Scopes an, als eine durch Leerzeichen getrennte Liste:

```
openid profile email offline_access resource.invoke chatgpt.tokens.use.direct
```

- **Identität:** `openid`, `profile`, `email`.
- **ChatGPT-Plan-Nutzung:** `offline_access` (liefert den Refresh-Token), `resource.invoke` und `chatgpt.tokens.use.direct`.

Dazu sendet das Script `resource=https://api.openai.com/v1`.

Im Script steht das in der Konstante `SCOPES`. Der Scope `chatgpt.tokens.use.direct` ist nur angefragt. Ob er gewährt wurde, zeigt erst die Token-Antwort. Das Script speichert die gewährten Scopes im Record und setzt `plan_usage_enabled` danach.
user@xy:~/xyan/xy.ai.workbench/scripts$ python3 openai_oauth.py login --debug
[debug] authorize: client_id=dynamic_agent_client redirect_uri=http://127.0.0.1:1455/auth/callback params=['agent_name_hint', 'client_id', 'code_challenge', 'code_challenge_method', 'ext_agent_host_id', 'nonce', 'redirect_uri', 'resource', 'response_type', 'scope', 'state']
Öffne Browser zur Anmeldung bei ChatGPT ...
[debug] callback-Parameter: ['client_id', 'code', 'iss', 'scope', 'state'] client_id=oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2 scope=chatgpt.tokens.use.direct email offline_access openid profile resource.invoke
[debug] token-exchange: client_id=oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2 redirect_uri=http://127.0.0.1:1455/auth/callback resource=https://api.openai.com/v1
Code abgelehnt (invalid_grant). Neue Autorisierung mit der ausgestellten client_id oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2 ...
[debug] authorize: client_id=oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2 redirect_uri=http://127.0.0.1:1455/auth/callback params=['client_id', 'code_challenge', 'code_challenge_method', 'ext_agent_host_id', 'nonce', 'redirect_uri', 'resource', 'response_type', 'scope', 'state']
Öffne Browser zur Anmeldung bei ChatGPT ...
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 59012, in: 28, out: 21822, reason: 170, read: 364776, write: 37162, start: 1796336772879, end: 1796336781433, time: 8509, total: 155037, io: 0, control: 45, sent: 1, recv: 179
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 170
Das ist bisher der erwartete Ablauf. Die Ausgabe endet im Wartezustand, also fehlt noch das Ergebnis.

**Was die Debug-Ausgabe zeigt**
- **Registrierung:** Sie hat funktioniert. Der Callback lieferte `client_id=oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2`.
- **Gewährte Scopes:** Der Callback enthält `chatgpt.tokens.use.direct`, `offline_access`, `resource.invoke` und die Identitäts-Scopes. Die Plan-Nutzung ist also freigegeben.
- **Erster Tausch:** Er schlug fehl, obwohl `client_id`, `redirect_uri` und `resource` zur Autorisierung passten. Ich sehe darin keinen Fehler im Script. Das passt zur Doku, nach der der Code aus der Erstregistrierung mit `invalid_grant` abgelehnt werden kann und dann der Retry mit der ausgestellten `client_id` folgt.
- **Zweiter Versuch:** Er läuft jetzt mit der ausgestellten `client_id`, ohne `agent_name_hint`, und wartet auf den Browser-Callback. Dort sollte nur der Account-Selector erscheinen, ohne Consent-Screen. Das Script wartet bis zu 300 Sekunden.

**Was ich von dir brauche**
- **Browser:** Schau nach, ob sich ein zweites Browser-Fenster oder ein zweiter Tab geöffnet hat. Falls ja, wähle dort deinen Account aus.
- **Falls es erfolgreich endet:** Die Zeile `Login erfolgreich: ...` zeigt den Account. Dann kannst du `python3 openai_oauth.py refresh` testen.
- **Falls es mit einer Fehlermeldung endet:** Schick mir die Meldung samt request-id.

Wenn auch der zweite Tausch `invalid_grant` liefert, vermute ich den `resource`-Parameter im Token-Request. Ihn habe ich nach der Doku mitgeschickt. Ich würde ihn dann gezielt weglassen. Das ändere ich aber erst, wenn der Lauf wirklich daran scheitert.
"A required permission is unavailable. You can’t continue with this workspace and plan."
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 61315, in: 30, out: 23094, reason: 389, read: 401938, write: 38191, start: 1796336817734, end: 1796336828249, time: 10471, total: 165508, io: 0, control: 44, sent: 1, recv: 196
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 389
Die Meldung kommt von OpenAI im Browser, nicht aus dem Script. Der Login kann so nicht weiterlaufen. Der Fehler liegt auch nicht im Code: Die Autorisierung kommt gar nicht erst zum Callback.

**Was die Meldung vermutlich bedeutet**
Das Script fordert unter anderem `chatgpt.tokens.use.direct` an, also die Nutzung des ChatGPT-Plans. Die Meldung lässt sich so lesen, dass diese Berechtigung für den gewählten Workspace oder Plan nicht verfügbar ist. Das ist eine Vermutung. Die Doku nennt als mögliche Gründe eine Richtlinie des Workspaces (zum Beispiel bei Business oder Enterprise), einen nicht berechtigten Plan oder eine Beschränkung der Region.

**Mögliche Auswege**
1. **Anderer Account oder Workspace:** Starte mit `python3 openai_oauth.py login --new` und wähle im Browser einen persönlichen Account mit passendem Plan. Der Client `oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2` bleibt an den Workspace gebunden, in dem er registriert wurde. Ein Re-Login mit ihm wechselt den Workspace also nicht.
2. **Workspace-Admin fragen:** Wenn du den Workspace brauchst, muss ein Admin prüfen, ob die Plan-Nutzung durch Dritt-Apps erlaubt ist.
3. **Nur Identität ohne Plan-Nutzung:** Ich kann eine Option `--no-plan` ergänzen, die `chatgpt.tokens.use.direct` nicht anfordert. Der Login liefe dann vermutlich durch, aber ohne ChatGPT-Plan-Nutzung. Für Inferenz bräuchtest du einen anderen Abrechnungsweg, etwa einen eigenen API-Key. Ob die Anmeldung ohne den Scope akzeptiert wird, ist offen.

**Zwei Fragen an dich**
- Welchen Account oder Workspace hattest du ausgewählt (privat, Team, Business oder Enterprise)?
- Soll ich die Option `--no-plan` einbauen?

Der Fehler beim ersten Code-Tausch (`invalid_grant`) hing vermutlich ebenfalls mit dieser fehlenden Berechtigung zusammen. Sicher ist das nicht.
Gib mir eine Minute
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 62688, in: 32, out: 23156, reason: 0, read: 440129, write: 39500, start: 1796337046079, end: 1796337047984, time: 1863, total: 167371, io: 0, control: 42, sent: 1, recv: 23
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Klar, nimm dir die Zeit. Ich warte auf deine Antwort zu Account und Workspace und dazu, ob ich `--no-plan` einbauen soll.
Einen Moment
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 62793, in: 34, out: 23164, reason: 0, read: 479629, write: 39595, start: 1796337307164, end: 1796337308665, time: 1459, total: 168830, io: 0, control: 42, sent: 1, recv: 10
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Ich warte.
Bau mal --no-plan ein
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 1075
Control Request:
```yaml
id: e9b8-9f-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: 6GnT56|Kac1CJ
    old_text: PLAN_SCOPE = 'chatgpt.tokens.use.direct'
    new_text: |-
      PLAN_SCOPE = 'chatgpt.tokens.use.direct'
      SCOPES_NO_PLAN = ' '.join((s for s in SCOPES.split() if s != PLAN_SCOPE))
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: attempt
    old_text: "enable_plan: bool, open_browser: bool, debug: bool) -> dict:"
    new_text: |-
      enable_plan: bool, open_browser: bool, debug: bool,
                   no_plan: bool = False) -> dict:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: attempt
    old_text: "\"scope\": SCOPES,"
    new_text: "\"scope\": SCOPES_NO_PLAN if no_plan else SCOPES,"
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: login
    old_text: "open_browser: bool, debug: bool = False) -> dict:"
    new_text: "open_browser: bool, debug: bool = False, no_plan: bool = False) -> dict:"
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: login
    old_text: "enable_plan, open_browser, debug)"
    new_text: "enable_plan, open_browser, debug, no_plan)"
    replaceAll: true
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "    p_login.add_argument(\"--debug\", action=\"store_true\","
    new_text: |2-
          p_login.add_argument("--no-plan", action="store_true",
                               help="chatgpt.tokens.use.direct nicht anfordern (nur Identität)")
          p_login.add_argument("--debug", action="store_true",
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "                        not args.no_browser, args.debug)"
    new_text: "                        not args.no_browser, args.debug, args.no_plan)"
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: |2
              if args.cmd == "login":
    new_text: |2
              if args.cmd == "login":
                  if args.no_plan and args.enable_plan:
                      raise OAuthError("--no-plan und --enable-plan schließen sich aus.")
  reason: "--no-plan einbauen: Scope-Liste ohne chatgpt.tokens.use.direct, durch login/_attempt/CLI durchreichen."
```
/answer e9b8-9f-0 allow
Control Request:
```yaml
id: e9b8-a0-9f
result:
  structuredContent:
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: 6GnT56|Kac1CJ
        new_id: r86oGd|d5Ywm4
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: attempt
        new_id: attempt
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: attempt
        new_id: attempt
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: login
        new_id: login
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: main
        new_id: main
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: main
        new_id: main
      errors:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: login
        error: Text not found in node.
        reason: not_found
        next_step: reread_node
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        id: main
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: "            rec = login(args.account, args.new, args.enable_plan, not args.no_browser, args.debug)"
```
/answer e9b8-a0-9f allow
Text:
 Zwei Edits sind fehlgeschlagen, weil die Datei intern anders formatiert ist. Ich lese die Stellen neu.
ReasoningToken: 34
Control Request:
```yaml
id: e9b8-a1-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    name: login
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    regexp: args\.cmd == .login.
  reason: "Aktuellen Code von login() und die login-Verzweigung in main() lesen, um die fehlgeschlagenen Edits passend zu wiederholen."
```
/answer e9b8-a1-0 allow
Control Request:
```yaml
id: e9b8-a2-a1
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: login
          code: |-
            def login(selector: str | None, force_new: bool, enable_plan: bool, open_browser: bool, debug: bool=False) -> dict:
                existing = None if force_new else select_record(selector)
                host_id = get_host_id()
                try:
                    return _attempt(existing['client_id'] if existing else None, existing,
                                    host_id, enable_plan, open_browser, debug, no_plan)
                except OAuthError as e:
                    issued = getattr(e, 'issued_client_id', None)
                    if e.code == 'invalid_grant' and issued and (existing is None):
                        '# Laut Doku: Code verwerfen, neu autorisieren mit der ausgestellten client_id'
                        print(f'Code abgelehnt (invalid_grant). Neue Autorisierung mit der ausgestellten client_id {issued} ...')
                        return _attempt(issued, None, host_id, enable_plan, open_browser, debug, no_plan)
                    raise
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: main.4FYAzB|dCo7xv
          code: |-
            try:
                if args.cmd == 'login':
                    if args.no_plan and args.enable_plan:
                        raise OAuthError('--no-plan und --enable-plan schließen sich aus.')
                    rec = login(args.account, args.new, args.enable_plan, not args.no_browser, args.debug)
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
```
/answer e9b8-a2-a1 allow
Text:
 Das `no_plan` in den Aufrufen ist schon drin. Es fehlen noch die Signatur von `login` und der Aufruf in `main`.
Control Request:
```yaml
id: e9b8-a3-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: login
    old_text: "open_browser: bool, debug: bool=False) -> dict:"
    new_text: "open_browser: bool, debug: bool=False, no_plan: bool=False) -> dict:"
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main.4FYAzB|dCo7xv
    old_text: "not args.no_browser, args.debug)"
    new_text: "not args.no_browser, args.debug, args.no_plan)"
  reason: "Fehlende Stellen ergänzen: no_plan-Parameter in login() und Durchreichen aus main()."
```
/answer e9b8-a3-0 allow
ReasoningToken: 38
Control Request:
```yaml
id: e9b8-a4-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/scripts
    pattern: no_plan|no-plan|SCOPES_NO_PLAN
    file_include_mask:
    - openai_oauth.py
    intent: check_existence
  reason: "Kontrolle, dass --no-plan überall konsistent verdrahtet ist (Konstante, Argument, Aufrufe)."
```
/answer e9b8-a4-0 allow
Control Request:
```yaml
id: e9b8-a5-a4
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/scripts
```
/answer e9b8-a5-a4 allow
ReasoningToken: 23
Control Request:
```yaml
id: e9b8-a6-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    regexp: no_plan|SCOPES_NO_PLAN
  reason: "Per AST-Suche prüfen, wo no_plan / SCOPES_NO_PLAN im Script vorkommt, da die Textsuche nichts liefert."
```
/answer e9b8-a6-0 allow
Control Request:
```yaml
id: e9b8-a7-a6
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: nHVNzt|2OVHNi
          code: |-
            SCOPES_NO_PLAN = ' '.join((s for s in SCOPES.split() if s != PLAN_SCOPE))
            PREFERRED_PORT = 1455
            CALLBACK_PATH = '/auth/callback'
            '# Sekunden'
            CALLBACK_TIMEOUT = 300
            USER_AGENT = 'xy-ai-workbench-oauth/0.1'
            STORE_DIR = Path.home() / '.xy.ai.workbench'
            HOST_FILE = STORE_DIR / 'openai_host.json'
            '# Fehlercodes, bei denen der Refresh-Token unbrauchbar ist'
        - id: attempt
          code: |-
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
                return record
        - id: login
          code: |-
            def login(selector: str | None, force_new: bool, enable_plan: bool, open_browser: bool, debug: bool=False, no_plan: bool=False) -> dict:
                existing = None if force_new else select_record(selector)
                host_id = get_host_id()
                try:
                    return _attempt(existing['client_id'] if existing else None, existing,
                                    host_id, enable_plan, open_browser, debug, no_plan)
                except OAuthError as e:
                    issued = getattr(e, 'issued_client_id', None)
                    if e.code == 'invalid_grant' and issued and (existing is None):
                        '# Laut Doku: Code verwerfen, neu autorisieren mit der ausgestellten client_id'
                        print(f'Code abgelehnt (invalid_grant). Neue Autorisierung mit der ausgestellten client_id {issued} ...')
                        return _attempt(issued, None, host_id, enable_plan, open_browser, debug, no_plan)
                    raise
        - id: main.4FYAzB|ht9kzW
          code: |-
            try:
                if args.cmd == 'login':
                    if args.no_plan and args.enable_plan:
                        raise OAuthError('--no-plan und --enable-plan schließen sich aus.')
                    rec = login(args.account, args.new, args.enable_plan, not args.no_browser, args.debug, args.no_plan)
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
```
/answer e9b8-a7-a6 allow
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 75809, in: 44, out: 27670, reason: 323, read: 689650, write: 48095, start: 1796337729148, end: 1796337737595, time: 8402, total: 215246, io: 0, control: 45, sent: 0, recv: 153
ReasoningToken: 323
`--no-plan` ist eingebaut. Ausgeführt habe ich das Script danach nicht.

**Aufruf**
```bash
python3 openai_oauth.py login --new --no-plan --debug
```

**Was die Option macht**
- Sie lässt `chatgpt.tokens.use.direct` aus der Scope-Anfrage weg. Angefordert werden dann `openid profile email offline_access resource.invoke`.
- Der Record wird mit `plan_usage_enabled: false` gespeichert. Danach funktioniert `refresh` wie gewohnt.
- Zusammen mit `--enable-plan` geht sie nicht. Das Script bricht dann mit einer Fehlermeldung ab.
- Ohne `--new` würde `login` weiterhin versuchen, einen gespeicherten Account zu verwenden. Das ist hier nicht der Fall, weil bisher nichts gespeichert wurde. Die Client-ID `oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2` ist nur auf OpenAI-Seite registriert.

**Offen**
- Ob OpenAI den Login ohne den Plan-Scope akzeptiert, weiß ich nicht. Die Doku beschreibt nur, dass eine Anmeldung ohne diese Berechtigung möglich ist. Sie sagt aber nicht, ob die Erstregistrierung ohne den Scope durchgeht.
- Falls dieselbe Meldung wieder erscheint ("A required permission is unavailable"), liegt es nicht am Scope. Dann ist der Workspace oder Plan insgesamt gesperrt, und nur ein anderer Account hilft.
- Mit der Option kannst du dich anmelden, aber keine Inferenz über deinen ChatGPT-Plan machen. Dafür bräuchtest du einen eigenen API-Key.
- Die Debug-Ausgabe nutzt verschachtelte Anführungszeichen in f-Strings. Das läuft ab Python 3.12 und hat bei dir schon funktioniert.

Schau mal hier:
# Integrating Sign in with ChatGPT in your open-source app

[![Vignesh Ramesh](https://avatars.slack-edge.com/2025-12-17/10144795629958_dfe4cfef0ff466a562e5_original.jpg) VR ](https://github.com/vignesh-oai)

[Vignesh Ramesh (OpenAI)](https://github.com/vignesh-oai)

[View on GitHub](https://github.com/openai/sign-in-with-chatgpt-devkit)

[Sign in with ChatGPT](/siwc) lets users sign in to your app with their ChatGPT account and, when eligible, use their ChatGPT plan to power its AI features. Eligible ChatGPT Plus and Pro users can try your tool with the account and plan they already have, without creating or configuring an API key.

The integration supports two distinct capabilities. **Identity** provides verified account information so users can sign up or sign in to your app. **[ChatGPT plan usage](/siwc/token-sharing-open-source)** is an optional permission to complete eligible AI requests with usage included in the user’s ChatGPT plan or available credits. Users choose whether to grant that permission and manage app access and usage in ChatGPT settings. Neither capability grants access to their ChatGPT conversations.

For open-source developers, this removes a setup hurdle between sharing a tool and someone using it. You can focus on building a useful **harness**—the tools, context, and workflows around a model—whether that’s a coding assistant, a research tool, or a desktop utility. Supporting these integrations is part of our commitment to open source: developers can build and share new experiences, and users can bring their existing plan to the tools they choose.

**At launch**, ChatGPT plan usage is available to open-source projects, personal projects that run locally, and selected private apps. Identity-only integration is currently offered to a select group of commercial partners. See the [Sign in with ChatGPT quickstart](/siwc/quickstart) for integration options and availability.

## Add ChatGPT sign-in to Paste Perfect

Say you’ve built **Paste Perfect**, an open-source desktop app that rewrites copied text before pasting it. A user copies some text, chooses a recipe, and pastes the rewritten result into the app they’re using. You want to share it with your friends, but asking them to create and configure an OpenAI API key, set up billing, and pay for usage adds significant friction, especially for people who aren’t technical.

![Paste Perfect before sign-in, showing the Continue with ChatGPT button.](/cookbook/assets/articles/images/sign-in-with-chatgpt/paste-perfect-signed-out.png)

With Sign in with ChatGPT, friends with an eligible ChatGPT Plus or Pro plan can download your app, sign in, and use their plan allowance for rewrites. This cookbook walks you through adding that integration to the app you’ve already built. Follow along with the [complete Paste Perfect implementation](https://github.com/openai/sign-in-with-chatgpt-devkit/tree/main/examples/paste-perfect).

Here’s how it works from start to finish. First, your app creates a unique identifier for its installation on the user’s device. Next, the user signs in to ChatGPT in their browser, chooses an account and workspace, and gives your app permission to use their plan. OpenAI then registers the connection and returns the user to your app. Your app saves the connection locally so the user can use it again. Finally, the user asks Paste Perfect to rewrite some text, and your app uses their ChatGPT plan allowance to return the result.

First sign-in · new profile

### From host ID to first response

1. 1

   App · this device

   #### Generate host ID

   Create and persist `ext_agent_host_id`.

2. 2

   User · browser

   #### Sign in

   Choose a workspace and allow ChatGPT plan usage.

3. 3

   OpenAI → app

   #### Receive client ID

   OpenAI issues `client_id`. Save it before exchanging the code.

4. 4

   App · local storage

   #### Save profile

   Exchange the code, verify identity, and save tokens in the profile.

5. 5

   App → OpenAI

   #### Make first request

   Discover a model and stream a response using the profile’s token.

We want to give users a clear way to connect their ChatGPT account from within the app. Before they sign in, show a **Continue with ChatGPT** button. After sign-in, show their connected account. If they’ve enabled ChatGPT plan usage, confirm that it’s enabled and provide a **Manage usage** action.

Before sign-in

### Connect your ChatGPT plan

Use your ChatGPT plan in Paste Perfect.

Continue with ChatGPT

After authorization

#### Connection 1

example\@example.com

Connected

ChatGPT plan usage is enabled.

Manage usage

## Before you start

Paste Perfect is an Electron desktop app with a React interface for accounts, settings, and recipes. Its main process handles sign-in, stores credentials, and sends AI requests; a small bridge lets the interface call these functions without receiving tokens. You’ll add a Sign in with ChatGPT button that lets users connect their account and approve ChatGPT plan usage for the app’s text rewrites.

Before you get started, you will need two things:

* The [development kit repository](https://github.com/openai/sign-in-with-chatgpt-devkit#readme), downloaded and set up using its instructions for the Paste Perfect desktop app.
* A ChatGPT Plus or Pro account to test sign-in and ChatGPT plan usage.

## 1. Prepare the app’s host ID

A [host ID](/siwc/token-sharing-open-source#a-client-vs-an-agent-host) identifies one installation of your app on a user’s device. Before the first sign-in, the local runtime generates a random UUID in the form `urn:uuid:…` and saves it in `chatgpt-host.json` in the app’s ChatGPT storage directory. It reuses that ID across restarts and account switches. Each installation gets its own host ID.

Paste Perfect creates its ChatGPT runtime with `createChatGPT` in [electron/main.ts](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/examples/paste-perfect/electron/main.ts). Keep this instance in the main process, where it manages authentication, protected local storage, and API requests. Set `sendHostId: true` in its configuration so the runtime includes the saved host ID when it opens the browser for authorization. Keep the existing storage and browser settings; the complete example already includes this option.

The configuration change is:

```-
 const chatgpt = createChatGPT({
   appName: 'Paste Perfect',
   appId: 'paste-perfect',
+  sendHostId: true,
```

Your app now sends the same saved host ID on later sign-ins. **The app generates the host ID; OpenAI issues a separate client ID during sign-in.** The next step saves that client ID for reuse with the account’s registration.

## 2. Register the client during sign-in

Connect the sign-in button to [`chatgpt.signIn()`](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/local/src/index.ts#L156), the SDK method that runs browser sign-in and returns the connection state. The development kit’s [`@siwc/react` components](https://github.com/openai/sign-in-with-chatgpt-devkit/tree/main/packages/react) provide the button, connection card, and usage links. In Paste Perfect, the card’s `onConnect` callback reaches the main process through the [desktop bridge](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/examples/paste-perfect/electron/preload.ts); the existing sign-in handler calls `chatgpt.signIn()`. You can reuse this wiring while the SDK handles OAuth and credential storage.

The runtime starts a callback listener on `127.0.0.1` and opens the system browser with fresh state, nonce, and PKCE values. For a new profile, it sends `client_id=dynamic_agent_client`, `agent_name_hint=Paste Perfect`, and the saved `ext_agent_host_id`. The user signs in, selects a workspace, and reviews the requested permissions. OpenAI registers the client during this flow, so you don’t need a client secret or an API key.

The request includes identity scopes to identify the account, `offline_access` to request a refresh token, and `resource.invoke` with `chatgpt.tokens.use.direct` to request API access using the user’s ChatGPT plan. The resource is `https://api.openai.com/v1`. After approval, the SDK exchanges the authorization code for tokens and checks the permissions OpenAI actually granted.

The [registration and sign-in guide](/siwc/token-sharing-open-source/sign-in) covers the full authorization flow. The SDK handles three steps when the browser returns; the following named regions of one complete sign-in example show what happens inside `chatgpt.signIn()`. The example uses the [pinned authorization implementation](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/0a36fefeb913055c8c7a1a29b63d82b96b2e841a/packages/local/src/oauth.ts) with the development kit’s browser and credential-storage flow. To run the complete sign-in flow, follow the public [Paste Perfect setup instructions](https://github.com/openai/sign-in-with-chatgpt-devkit#running-the-example-paste-perfect-app-with-sign-in-with-chatgpt) and choose **Continue with ChatGPT** in the app:

1. **Save the issued client ID.** The callback returns the authorization code and `client_id`. Before exchanging the code, the runtime saves the registration in `chatgpt-auth.json`. If the code expires, a later attempt can reuse the issued client ID.

   ```-
   const callback = await listener.result;
   // A one-time code can fail or expire after registration succeeds. Retain the
   // issued client ID so a fresh authorization does not register another app.
   await options.onRegistration?.(callback.clientId);
   ```

2. **Exchange the code for tokens.** The SDK sends the code, issued client ID, and PKCE verifier to the token endpoint. The response supplies the identity and credentials needed to complete sign-in.

   ```-
   const data = await tokenRequest(
     new URLSearchParams({
       grant_type: "authorization_code",
       client_id: callback.clientId,
       code: callback.code,
       code_verifier: verifier,
       redirect_uri: listener.redirectUri,
       resource: RESOURCE,
     }),
     signal
   );
   ```

3. **Verify identity and permission.** The SDK checks that an ID token is present, then verifies its signature, issuer, audience, and nonce before saving the profile.

   ```-
   if (typeof data.id_token !== "string")
     throw new ChatGPTError(
       "invalid_id_token",
       "ChatGPT did not return a verifiable identity. Please try signing in again."
     );
   const identity = await verifyIdentity(
     data.id_token,
     callback.clientId,
     nonce
   );
   ```

   The returned session’s `sharing` flag is true only when the profile is connected, has credentials, and includes the granted `chatgpt.tokens.use.direct` scope. Use that flag to enable AI requests; a successful identity sign-in alone does not grant permission to use the user’s ChatGPT plan.

The user is now back in Paste Perfect, where their ChatGPT connection shows **Connected**.

![Paste Perfect after sign-in, showing the connected ChatGPT account.](/cookbook/assets/articles/images/sign-in-with-chatgpt/paste-perfect-app.png)

## 3. Save and select profiles

A login profile is a saved ChatGPT connection that a user can return to or switch between. It keeps the issued client ID, verified account identity, credentials, granted permissions, and token expiry together, so your app can reuse the connection without registering again. Separate registrations stay separate even when their email addresses match. The installation’s host ID stays the same across profiles.

One installation

### Paste Perfect on this device

Local storage

One persistent host ID

`ext_agent_host_id`

Created once.\
Reused across sign-ins.

#### Connection 1

Saved profile

* Issued `client_id`

  Registration A

* Verified identity

  Issuer + subject

* Protected credentials

  Tokens + granted scopes

#### Connection 2

Saved profile

* Issued `client_id`

  Registration B

* Verified identity

  Issuer + subject

* Protected credentials

  Tokens + granted scopes

Illustrative storage model. One installation keeps its host ID; each profile keeps a separate registration and token set.

Use `chatgpt.listProfiles()` to populate your account picker. When the user chooses a saved connection, pass its ID to `chatgpt.selectProfile()` and refresh the model picker. Run this code in the main process with your existing `chatgpt` instance; the returned profile list contains display information, not credentials.

```-
const profiles = await chatgpt.listProfiles();

async function selectAccount(profileId: string) {
  const session = await chatgpt.selectProfile(profileId);
  const models = session.sharing ? await chatgpt.listModels() : [];
  return { session, models };
}
```

See the SDK’s [profile listing and selection methods](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/local/src/index.ts). For **Add account**, call `chatgpt.signIn({ newProfile: true })` to create a separate registration.

If a saved connection needs a new sign-in, pass that profile’s ID to `chatgpt.signIn()`. The SDK opens the browser using its saved client ID and the installation’s host ID, then updates the same profile after verifying the returned identity.

```-
async function reconnectAccount(profileId: string) {
  return chatgpt.signIn({ profileId });
}
```

The runtime keeps the registration through logout and refreshes tokens when needed for requests. See the SDK’s [`signIn` implementation](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/local/src/index.ts#L156) and [Paste Perfect’s account handlers](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/examples/paste-perfect/electron/main.ts) for the complete wiring. The [accounts and sessions guide](/siwc/token-sharing-open-source/profiles-and-sessions) explains account switching, token refresh, and logout.

## 4. Rewrite text using the user’s ChatGPT plan

We need a way to show users which models are available for their selected connection. Call `chatgpt.listModels()` to populate the model picker. Pass the selected model’s `slug`, the copied text, and Paste Perfect’s existing recipe instruction to `chatgpt.streamResponse()`:

```-
const models = await chatgpt.listModels();

async function rewriteText(
  modelSlug: string,
  copiedText: string,
  instructions: string
) {
  const result = await chatgpt.streamResponse({
    model: modelSlug,
    input: copiedText,
    instructions,
  });
  return result.text;
}
```

The SDK’s [model discovery implementation](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/local/src/models.ts) lists models available to the active connection. Its [stream implementation](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/local/src/responses.ts) sends the request to the public Responses API with that profile’s OAuth access token, collects the text, and returns only after `response.completed`. This gives your app a completed result to use.

Paste Perfect’s [transformation handler](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/examples/paste-perfect/electron/main.ts) connects this request to the existing paste workflow: it combines the recipe and copied text, checks the completed output, and sends it to the destination app. Keep that behavior when adding sign-in. See [models and inference](/siwc/token-sharing-open-source/models-and-inference) for the request format and completion requirements.

## 5. Verify ChatGPT Plan Usage

Now we need to verify that the app can complete a request using the user’s ChatGPT plan. Run a small request through the same runtime with this helper, which accepts the app’s existing `chatgpt` instance:

```-
import type { ChatGPTClient } from "@siwc/local";

export async function verifyTokenSharing(chatgpt: ChatGPTClient) {
  const session = await chatgpt.getSession();
  if (!session.sharing) throw new Error("Enable token sharing first.");

  const [model] = await chatgpt.listModels();
  if (!model) throw new Error("No models are available for this profile.");

  const result = await chatgpt.streamResponse({
    model: model.slug,
    input: "Reply with exactly: Token sharing works.",
  });
  if (!result.text.trim()) throw new Error("The completed response was empty.");
  return result.text;
}
```

Call `await verifyTokenSharing(chatgpt)` in the main process. Expect `Token sharing works.`

Then copy a short message and run Paste Perfect’s existing **Message** recipe. Check that the request completes, returns nonempty text, and reaches the destination app.

**Paste Perfect** Message

Illustrative result

Selected text

sam — please send final slides before 3 p.m. today. thanks

Ready to paste

Hi Sam, could you send the final slides before 3 p.m. today? Thanks!

Using ChatGPT plan Connection 1

A **Connected** badge confirms sign-in, and a populated model picker confirms discovery. Completed inference confirms ChatGPT plan usage worked for that request. If model access fails, check the selected profile and refresh its model list. The [errors and recovery guide](/siwc/token-sharing-open-source/errors-and-recovery) explains what to do when a user hasn’t enabled ChatGPT plan usage, reaches a usage limit, or needs to sign in again.

## 6. Help users manage their usage

We need to make sure users can see when their ChatGPT plan is powering their rewrites. Show **Using ChatGPT plan** near the model picker or account controls when requests use the user’s plan. Place a **Manage usage** action beside it that opens [ChatGPT Settings → Usage](https://chatgpt.com/settings/usage) in the browser, where users can review their usage and adjust available limits. If a request reaches a usage limit, make this the primary action in the error message.

You can reuse the [`ChatGPTManageUsageButton` component](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/packages/react/src/manage-usage.tsx). Paste Perfect already connects its usage actions through the bridge to the main process’s `open-usage` handler, which opens this URL. Keep the action available in account settings so users can find it between requests. The [UI/UX guidelines](/siwc/ui-ux-guidelines) cover first sign-in, usage controls, and limit messages.

## Usage policy and terms

The ChatGPT plan usage integration described here is available for open-source tools and personal projects that run locally. If you’re building a paid or remotely hosted app, [join the waitlist](https://openai.com/form/sign-in-with-chatgpt-interest/) to request access before offering it to users.

Review [OpenAI’s terms and policies](https://openai.com/policies/) before distributing your integration. Also review the [DevKit’s licensing information](https://github.com/openai/sign-in-with-chatgpt-devkit/blob/main/README.md#licence) before using or distributing its code.

Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 85719, in: 46, out: 29696, reason: 910, read: 737745, write: 55977, start: 1796337852676, end: 1796337868336, time: 15606, total: 230852, io: 0, control: 54, sent: 1, recv: 243
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 910
Der Text ändert meine Einschätzung an drei Stellen. Am Script habe ich noch nichts geändert.

**1. `--no-plan` wird vermutlich nicht funktionieren.**
- Dort steht, dass die Anmeldung nur zur Identität derzeit für ausgewählte kommerzielle Partner angeboten wird.
- Für Open-Source- und lokale Projekte gibt es offenbar nur den Weg mit der Nutzung des ChatGPT-Plans. Eine Erstregistrierung ohne `chatgpt.tokens.use.direct` wird deshalb wohl abgelehnt oder nicht angeboten.
- Ich hatte die Option als möglichen Ausweg angeboten und dabei offen gelassen, ob sie akzeptiert wird. Nach diesem Text würde ich nicht mehr damit rechnen. Du kannst sie trotzdem einmal testen.

**2. Die Meldung "A required permission is unavailable" hat vermutlich eine einfache Ursache.**
- Der Text spricht von berechtigten ChatGPT-Plus- oder Pro-Accounts.
- Wenn du mit einem Free-, Team-, Business- oder Enterprise-Workspace angemeldet warst, passt die Meldung genau dazu. Das ist weiterhin eine Vermutung, aber die wahrscheinlichste.
- Für den Test brauchst du einen Account mit Plus oder Pro, und im Browser musst du den passenden Workspace wählen. Das lässt sich nicht im Script beheben.

**3. Mein Script geht mit der ausgestellten `client_id` zu nachlässig um.**
- Das SDK speichert die `client_id` aus dem Callback, bevor es den Code tauscht. Der Grund: Der einmalige Code kann nach erfolgreicher Registrierung fehlschlagen oder ablaufen. Eine neue Autorisierung soll dann nicht noch eine App registrieren.
- Mein Script speichert die `client_id` erst nach einem erfolgreichen Tausch. Bei deinen bisherigen Läufen sind dadurch vermutlich mehrere Registrierungen entstanden, zum Beispiel `oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2`, die lokal nirgends stehen. Der Text sagt, dass man Apps in den ChatGPT-Einstellungen verwalten kann. Dort kannst du die überflüssigen Einträge entfernen.
- Das bestätigt außerdem den automatischen Retry mit der ausgestellten `client_id`.

**Mein Vorschlag**
Das Script legt die `client_id` direkt nach dem Callback als "ausstehende Registrierung" in `~/.xy.ai.workbench` ab, bevor es den Code tauscht. Der nächste `login` verwendet sie dann weiter und registriert nichts Neues. Nach erfolgreichem Login wird der Eintrag durch den normalen Record ersetzt.

Soll ich das einbauen?

Sobald du einen Plus- oder Pro-Account hast, wäre der nächste Test `login --new` ohne `--no-plan`.
Tu das und ich habe Plus
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 3439
Control Request:
```yaml
id: e9b8-a8-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: get_host_id
    position: after
    source: |
      PENDING_FILE = STORE_DIR / "openai_pending.json"


      def load_pending() -> str | None:
          """client_id einer Registrierung, deren Login noch nicht abgeschlossen wurde."""
          try:
              return json.loads(PENDING_FILE.read_text(encoding="utf-8")).get("client_id")
          except (OSError, json.JSONDecodeError):
              return None


      def save_pending(client_id: str) -> None:
          _write_private(PENDING_FILE, {"client_id": client_id, "saved_at": utc_now()})


      def clear_pending(client_id: str | None = None) -> None:
          """Ohne Argument immer löschen, sonst nur wenn die client_id übereinstimmt."""
          if client_id is None or load_pending() == client_id:
              PENDING_FILE.unlink(missing_ok=True)
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: attempt
    old_text: issued = cb_client
    new_text: |-
      issued = cb_client
              save_pending(issued)  # Registrierung sichern, bevor der Code getauscht wird
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: attempt
    old_text: return record
    new_text: |-
      clear_pending(issued)
          return record
  replace:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: login
    source: |-
      def login(selector: str | None, force_new: bool, enable_plan: bool,
                open_browser: bool, debug: bool = False, no_plan: bool = False,
                discard_pending: bool = False) -> dict:
          existing = None if force_new else select_record(selector)
          host_id = get_host_id()
          if discard_pending:
              clear_pending()
          pending = None if existing else load_pending()
          if pending:
              print(f"Setze ausstehende Registrierung {pending} fort "
                    "(verwerfen mit --discard-pending).")
          start_client = existing["client_id"] if existing else pending
          try:
              return _attempt(start_client, existing, host_id, enable_plan,
                              open_browser, debug, no_plan)
          except OAuthError as e:
              issued = getattr(e, "issued_client_id", None)
              if e.code == "invalid_grant" and issued and existing is None:
                  # Laut Doku: Code verwerfen, neu autorisieren mit der ausgestellten client_id
                  print("Code abgelehnt (invalid_grant). Neue Autorisierung mit der "
                        f"ausgestellten client_id {issued} ...")
                  return _attempt(issued, None, host_id, enable_plan, open_browser, debug, no_plan)
              raise
  reason: "Ausstehende Registrierung (client_id) vor dem Code-Tausch speichern, bei Fortsetzung wiederverwenden und nach Erfolg löschen; --discard-pending zum Verwerfen."
```
/answer e9b8-a8-0 allow
Text:
 Jetzt die CLI-Option.
Control Request:
```yaml
id: e9b8-a9-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "p_login.add_argument(\"--debug\", action=\"store_true\","
    new_text: |-
      p_login.add_argument("--discard-pending", action="store_true",
                               help="ausstehende (unfertige) Registrierung verwerfen und neu registrieren")
          p_login.add_argument("--debug", action="store_true",
  - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    id: main
    old_text: "args.debug, args.no_plan)"
    new_text: |-
      args.debug, args.no_plan,
                              args.discard_pending)
  reason: --discard-pending im CLI ergänzen und an login() durchreichen.
```
/answer e9b8-a9-0 allow
Control Request:
```yaml
id: e9b8-aa-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
    regexp: pending
  reason: "Stichprobe: pending-Logik in _attempt/login und CLI-Verdrahtung prüfen."
```
/answer e9b8-aa-0 allow
Control Request:
```yaml
id: e9b8-ab-aa
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/scripts/openai_oauth.py
        nodes:
        - id: hjbUzx|ba6F5v
          code: PENDING_FILE = STORE_DIR / 'openai_pending.json'
        - id: load_pending
          code: |-
            def load_pending() -> str | None:
                """client_id einer Registrierung, deren Login noch nicht abgeschlossen wurde."""
                try:
                    return json.loads(PENDING_FILE.read_text(encoding='utf-8')).get('client_id')
                except (OSError, json.JSONDecodeError):
                    return None
        - id: save_pending
          code: |-
            def save_pending(client_id: str) -> None:
                _write_private(PENDING_FILE, {'client_id': client_id, 'saved_at': utc_now()})
        - id: clear_pending
          code: |-
            def clear_pending(client_id: str | None=None) -> None:
                """Ohne Argument immer löschen, sonst nur wenn die client_id übereinstimmt."""
                if client_id is None or load_pending() == client_id:
                    PENDING_FILE.unlink(missing_ok=True)
        - id: attempt.aUxbJY|e2YreA
          code: |-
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
        - id: attempt.e2MTda|chJdq1
          code: |-
            _write_private(record_path(issued, claims['sub']), record)
            clear_pending(issued)
            return record
        - id: login
          code: |-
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
        - id: main.j6JbFe|6fUOYC
          code: |-
            p_login.add_argument('--no-browser', action='store_true', help='URL nur ausgeben')
            p_login.add_argument('--no-plan', action='store_true', help='chatgpt.tokens.use.direct nicht anfordern (nur Identität)')
            p_login.add_argument(
                '--discard-pending',
                action='store_true',
                help='ausstehende (unfertige) Registrierung verwerfen und neu registrieren')
            p_login.add_argument('--debug', action='store_true', help='Ablaufdetails ohne Geheimnisse auf stderr ausgeben')
        - id: main.4FYAzB|Borpoh
          code: |-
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
```
/answer e9b8-ab-aa allow
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 101772, in: 54, out: 35979, reason: 64, read: 978563, write: 65739, start: 1796338002316, end: 1796338009814, time: 7454, total: 286272, io: 0, control: 44, sent: 0, recv: 188
ReasoningToken: 64
Das Script speichert die `client_id` jetzt vor dem Code-Tausch. Ausgeführt habe ich es noch nicht. Beim Durchlesen des Codes ist mir kein Fehler aufgefallen.

**Was neu ist**
- **Ablegen:** Sobald der Callback einer Erstregistrierung die `client_id` liefert, schreibt das Script sie nach `~/.xy.ai.workbench/openai_pending.json` (0600). Das passiert vor dem Tausch des Codes.
- **Wiederverwenden:** Der nächste `login` oder `login --new` setzt diese Registrierung fort. Er nutzt die gespeicherte `client_id` und registriert nichts Neues. Das Script gibt dann `Setze ausstehende Registrierung … fort` aus.
- **Aufräumen:** Nach einem erfolgreichen Login löscht das Script den Eintrag. Das geschieht nur, wenn er zur `client_id` des gespeicherten Accounts passt.
- **Verwerfen:** `--discard-pending` löscht den Eintrag vor dem Start und erzwingt eine frische Registrierung.

**Warum du `--discard-pending` brauchst**
Eine Registrierung bleibt an den Workspace gebunden, in dem sie angelegt wurde. Hast du bei einem Lauf den falschen Workspace gewählt, bleibt der nächste Versuch daran hängen. Dann hilft der Aufruf:

```bash
python3 openai_oauth.py login --new --discard-pending --debug
```

Der Eintrag der bisherigen Läufe (`oaiapp_azvEdZEmJ6Qm8sn4Q3zhhnPr2`) ist nirgends gespeichert und wird nicht fortgesetzt.

**Nächster Test**
1. Führe den Befehl oben aus. `--no-plan` lässt du weg.
2. Wähle im Browser den Account und Workspace mit deinem Plus-Plan.
3. Prüfe in der Ausgabe `Login erfolgreich: …` und dass `ChatGPT-Plan-Nutzung: ja` dasteht.
4. Danach kannst du `python3 openai_oauth.py refresh` testen.

Falls die Meldung "A required permission is unavailable" wieder erscheint, obwohl du Plus hast, schick mir kurz, welcher Workspace ausgewählt war. Persönliche Accounts und Team-Workspaces verhalten sich vermutlich unterschiedlich.
Ich weiß nichts von nem Workspace
Result Stats: id=7587c05f-5697-45b3-b809-f5b4fc72a37b, total: 103384, in: 56, out: 36601, reason: 66, read: 1044302, write: 66727, start: 1796338196305, end: 1796338202191, time: 5841, total: 292113, io: 0, control: 45, sent: 1, recv: 133
SystemInit:  id=7587c05f-5697-45b3-b809-f5b4fc72a37b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 66
Das ist in Ordnung. Du musst nichts dazu wissen.

Ein Workspace ist in ChatGPT der Bereich, zu dem ein Account gehört. Das ist entweder dein persönlicher Bereich oder ein geteilter, zum Beispiel bei ChatGPT Team, Business oder Enterprise. Wenn du ChatGPT privat mit einem Plus-Abo nutzt, hast du nur den persönlichen Workspace. Dann gibt es im Browser nichts auszuwählen. Gut möglich, dass dir die Auswahl nie angezeigt wurde.

Das passt aber nicht zu der Fehlermeldung "A required permission is unavailable. You can't continue with this workspace and plan." Sie lässt sich so lesen, dass der Account zum damaligen Zeitpunkt keinen berechtigten Plan hatte. Das ist eine Vermutung. Du hast jetzt Plus, also versuch es einfach noch einmal:

```bash
python3 openai_oauth.py login --new --discard-pending --debug
```

Melde dich im Browser mit dem Account an, der das Plus-Abo hat. Das ist der Account, mit dem du auf chatgpt.com eingeloggt bist. Falls der Browser mit einem anderen Account eingeloggt ist, wähle im Account-Selector den richtigen aus.

Schick mir danach die Ausgabe. Das gilt auch dann, wenn es klappt, denn dann prüfe ich mit dir kurz, ob `ChatGPT-Plan-Nutzung: ja` dasteht.
