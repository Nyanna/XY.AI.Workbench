# Aufgabe

Implementiere die Logik hinter dem vorhandenen, aus der OpenAPI-Spec
generierten Server-Stub `/home/user/xyan/xy.ai.workbench/ast-engines/markdown/src/xy/ai/mcpc/jsscript/openapi/ConsoleDocumentServer.ts`: eine JavaScript-Konsole mit persistentem DOM je
Sitzung. Verwende jsdom, node:vm.

Leitidee: Die Konsole verhält sich wie die DevTools-Konsole einer
geöffneten Seite, nur ohne Darstellung und ohne Netzwerk.

- Die HTML Datei wird im TEMP Folder persistiert und ihr Name aus der Session ID Dterministisch abgeleitet, so das ein Server neustart den Zustand wieder herstellt. 

# Sitzungen

- Der Header Session-Id bestimmt die Sitzung. Jede hat ein eigenes
  Dokument und eigene Variablen.
- Eine unbekannte ID legt eine Sitzung mit leerem Dokument an.
- Alle Anfragen einer Sitzung laufen nacheinander, verschiedene Sitzungen
  sind unabhängig.

# Umgebung

- Erzeuge das Fenster mit runScripts: "outside-only" und nutze
  dom.getInternalVMContext() als Kontext. window ist damit das globale
  Objekt, die DOM-Klassen von jsdom sind vorhanden.
- Entferne XMLHttpRequest und WebSocket. Stelle kein fetch, require oder
  process bereit.
- Ergänze $(selector) und $$(selector), letzteres liefert ein Array.
- Ergänze innerText: Lesen und Schreiben wie textContent.
- console bietet alle üblichen Methoden, auch table, group, count, dir,
  assert und time.

# evaluate (POST /console)

- Variablen, Funktionen, Klassen und DOM-Änderungen bleiben zwischen den
  Aufrufen erhalten.
- await funktioniert auf oberster Ebene.
- Bei einem Fehler, auch einem Syntaxfehler, enthält exception
  "Name: Meldung". Vorherige Ausgaben und Änderungen bleiben erhalten.