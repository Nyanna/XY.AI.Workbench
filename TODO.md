# TODO
- LaneResource in GpuLaneResource



- MCP Proxy für rustrover dynamisch anlegen können mit allen zielparametern wie script
  - direkt json als argumente übergeben
  - dynamischen schemavalidierung beim proxy
  - mit cache für schemata pro connection

- IR, Weiter entwicklung von AST ist IR
  - größer ID space, gerichteter graph, referencen.
  - code wird automatisch in dateien regeneriert bei jeder änderung
  - agent arbeitet auf den building block, methoden klassen module nur für grouping oder aber das grouping selber programatisch ableiten
  - Da kannten bekannt, kann es ein Tool geben das direkt alle inbound oder oudbound kanten anzeigt, wäre IR auf Kantenebene
  	- Es gibt dann nur insert(replace nichts mit etwas), delete(etwas mit nichts), replace

- Bigger Editor, neues editorinterface, Editorrendering bei großen datein ändern
  - gleiche zeilenhöhe
  - vertikales scrolling pro block oder screen nicht dateeiweit
  - vertikale scrollbar auf basis von newline index
  - vertikale scrollbar,newline index klein, byteoffset wenn groß

- Stats, Tool schreiben zum auswerten der sessions, timestamp, alle token, alle projekte, aus logs oder mD?
	- alle gefunden result zeiltn, unified, letzte zählt pro session, ts der datei 
- Impro, verbesserte version des projekt Explorer, mit sortierung und sync scrolled nicht mit und expandiert immer wenn projekt offen
  - sortierung vielleicht in filter und customizations

- MCPC Ignore Dann Zusätzlich per Header für session
  - Dann Zusätzlich in session per tool call, ja tool call zur Veränderung

- RAG als tool in subprozess server anbinden
	- "resident" in vorhandenes RAG integrieren aber separat startbar
	- vectorsuche auf normalisierten dateien, normalisierungsspiegel auslagern
	- Multilayer RAG engine auf filesystem und parquet basis in python
		- AST engin für chunking nutzen
		- 2 stage system der results, liefern zeilen, zeilen, chunks/ast oder outline
		- Liefern, Datei AST ID und Zeile			

### Tools
- Auch AST für JS/TS/HTML(mit tidy, normalized)
- Include-Handling
  - Include persist (`tools/search file`, all...) für lange Sessions – auf Basis Prompt-Objekt-Hash in Verzeichnis
  	- ist ein speicher hash prompt, zieldatei im cahe für session, eher backup als cache
  	- Erneutes Einlesen bestimmt sich aus Timestamp der gecachten Datei
- Autoapprover: Deepseek kann gleichzeitig mehrere Tool-Calls senden – als ein Block ausgeben mit nur einem Call-Kommando und zwei YAML-Blöcken - also umverpacken über ein container toolcall, dieser liefert ein aggregiertes Ergebnis

### SDK
- Google SDK entfernen und gegen eigene SDK tauschen

## Ideas

- **Markdown-Table** Autoformat-Support
- **Soft-Prompts** komprimiert erstellen mit LLMLingua und LLM-Selbstkompression
- **Phases**: Research (human augmented) → Retrieval (Preprocess-Agent: Dateien, Specs, Schemas, Studien, APIs) → Planning (High-Tier) → Execution (Dumb-Agent)
	- Idee alle retrieval calls in einer session zu mergen, so lassen sich kontext dumps erstellen udn wiederverwenden, spart retreval und lopps
- Weitere Tools für Research: Semantic Scholar, arXiv API Access
- neuer modus, platzhalter semantik für code, KI bekommt kontext und ein give_answer tool
	- der platzhalten wird mit dem give_answer ersetzt