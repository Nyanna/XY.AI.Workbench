# TODO
- Call command id validieren
- MCPC Ignore Dann Zusätzlich per Header für session
  - Dann Zusätzlich in session per tool call, ja tool call zur Veränderung
  - neues setting bei tools, bei claude initial mit in die MCPC session gegeben, bei anderen vom MCPCConnector Ausgelesen und in die MCPC Session aktualisiert. Mittels Request Param, semicolon separiert statt \n 
  
- Das Resident IR rendering und replace plus rename und cargo test in eine Pipeline
- IR, Weiter entwicklung von AST ist IR
  - größer ID space, gerichteter graph, referencen.
  - Da kannten bekannt, kann es ein Tool geben das direkt alle inbound oder oudbound kanten anzeigt, wäre IR auf Kantenebene
  	- Es gibt dann nur insert(replace nichts mit etwas), delete(etwas mit nichts), replace
  - IR datenbank als graph mit visualisierung
  - dependencies Abhängigkeit limitieren: ausgehend begrenzt, eingehend beliebig pro funktion/objekt
  - Aggregieren: wenn konstante in methode alleinig verwendet, dann zur Methode/Objekt ausgeben
  - IR Graph als server mit live updates und AST rendering
  * Erste maxime ist Scope limitieren so stark wie möglich, das heißt
	* Sichtbarkeit um refactorings zu erleichtern
	* Auf Codeeinheiten und Unterbäume um Retrieval zu vereinfachen
  * vielleicht kapselung in crates als packages?
  * rekursive implementierungläufe auf dem Graphen die kanten betrachten: Ziele zur verbesserung
	* Redundanz entfernen, Knoten (Knotenanzahl reduzieren), Contracts (Contracts vergrößern oder kollabieren oder selbst implementieren; Kanten reduzieren)
	* Redundanz erhöhen, indem zentrale Knoten dupliziert und ihre Contracts reduziert werden
	* Knoten verschieben (Zum Beispiel tiefere Schichten mit weniger Reichweite oder Sichtbarkeit)

- RAG
  - AST engine für chunking nutzen
  - 2 stage system der results, liefern zeilen, zeilen, chunks/ast oder outline?
  - **Soft-Prompts** komprimiert erstellen mit LLMLingua und LLM-Selbstkompression vielleicht für RAG

### Tools
- Auch AST für JS/TS/HTML(mit tidy, normalized)
- Weitere Tools für Research: Semantic Scholar, arXiv API Access
- MCP Proxy für rustrover dynamisch anlegen können mit allen zielparametern wie script
  - direkt json als argumente übergeben
  - dynamischen schemavalidierung beim proxy
  - mit cache für schemata pro connection
- Autoapprover: Deepseek kann gleichzeitig mehrere Tool-Calls senden – als ein Block ausgeben mit nur einem Call-Kommando und zwei YAML-Blöcken - also umverpacken über ein container toolcall, dieser liefert ein aggregiertes Ergebnis

### SDK
- Google SDK entfernen und gegen eigene SDK tauschen (spart 16mb)

## Ideas

- **Markdown-Table** Autoformat-Support
- **Phases**: Research (human augmented) → Retrieval (Preprocess-Agent: Dateien, Specs, Schemas, Studien, APIs) → Planning (High-Tier) → Execution (Dumb-Agent)
	- Idee alle retrieval calls in einer session zu mergen, so lassen sich kontext dumps erstellen udn wiederverwenden, spart retreval und lopps
- neuer modus, platzhalter semantik für code, KI bekommt kontext und ein give_answer tool
	- der platzhalten wird mit dem give_answer ersetzt