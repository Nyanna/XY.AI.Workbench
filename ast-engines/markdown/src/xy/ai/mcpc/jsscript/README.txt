JavaScript console
==================

Run npm start from the Markdown project to start the Markdown AST server
(port 8788) and the JavaScript console (port 8790) in one Node.js process.
Set PORT and CONSOLE_PORT, or run npm start -- <ast-port> <console-port>.

The console listens on 127.0.0.1 and is for trusted scripts only. jsdom and
node:vm are not a security sandbox. The console does not load external DOM
resources or expose fetch, XMLHttpRequest, or WebSocket.

All console endpoints require a Session-Id header:

POST /console    Evaluate a JSON body containing a string field named script.
GET /document    Return serialized HTML (text/html or text/plain).
PUT /document    Replace the document with raw HTML and reset its JS context.

Evaluation returns a console transcript, original length, truncation flag,
and exception. A JavaScript exception is reported at HTTP 200; it does not
undo earlier output or DOM changes. Declarations in top-level await input
are hoisted into the persistent console scope as in a REPL, with const
bindings stored as mutable lexical bindings.

The HTML is saved in the OS temporary directory under a filename derived
from the session ID. Restarting restores the HTML, not JavaScript bindings,
listeners, or timers. An OS cleanup of temporary files can remove documents.
