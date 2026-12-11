# TODO
- in Outline topics und prompt filtern und selektieren und damit eine neue session eröffnen können
	- modus von bracnhing in derselben sessiopn
	- archive from here feature lagert ab punkt aus in nebengelagerte prompr datei
	- Session branching: extrakt to session splittet ab cursor offset in neue datei, neue datei beginnt mit einem special include tag, der die alte session datei included und deren dateiname für die cache session ID nimmt. Unit test sicher seession ID persistenz (processor)
	
- MCPC Memorry analyse und AST Lazy eviction für alle engines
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