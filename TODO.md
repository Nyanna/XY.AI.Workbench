# TODO
- in Outline topics und prompt filtern und selektieren und damit eine neue session eröffnen können
	- modus von bracnhing in derselben sessiopn
	- archive from here feature lagert ab punkt aus in nebengelagerte prompr datei
	- Session branching: extrakt to session splittet ab cursor offset in neue datei, neue datei beginnt mit einem special include tag, der die alte session datei included und deren dateiname für die cache session ID nimmt. Unit test sicher seession ID persistenz (processor)
	- Was auch funktioniert hat war einfach die letzten 16k/60k token in eine neue Session kopieren
	
- MCPC Memorry analyse und AST Lazy eviction für alle engines
- MCP Proxy für rustrover dynamisch anlegen können mit allen zielparametern wie script
  - direkt json als argumente übergeben
  - dynamischen schemavalidierung beim proxy
  - mit cache für schemata pro connection

- Das Resident IR rendering und replace plus rename und cargo test in eine Pipeline
- IR, Weiter entwicklung von AST ist IR
  - größer ID space, gerichteter graph, referencen.
  - code wird automatisch in dateien regeneriert bei jeder änderung
  - agent arbeitet auf den building block, methoden klassen module nur für grouping oder aber das grouping selber programatisch ableiten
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
  * rekursive implementierungläufe auf dem Graphen die kanten betrachten: Ziele
	* Redundanz entfernen, Knoten (Knotenanzahl reduzieren), Contracts (Contracts vergrößern oder kollabieren oder selbst implementieren; Kanten reduzieren)
	* Redundanz erhöhen, indem zentrale Knoten dupliziert und ihre Contracts reduziert werden
	* Knoten verschieben (Zum Beispiel tiefere Schichten mit weniger Reichweite oder Sichtbarkeit)
  * Die Layer sind eigentlich Ringe nach innen
  * Was ist mit den exklusiven subgraphen, bilden diese rekursive layer/ringe?

- Impro, verbesserte version des projekt Explorer, mit sortierung und sync scrolled nicht mit und expandiert immer wenn projekt offen
  - sortierung vielleicht in filter und customizations

- MCPC Ignore Dann Zusätzlich per Header für session
  - Dann Zusätzlich in session per tool call, ja tool call zur Veränderung

- Multilayer RAG engine auf filesystem und parquet basis in python
  - AST engin für chunking nutzen
  - 2 stage system der results, liefern zeilen, zeilen, chunks/ast oder outline

### Tools
- Auch AST für JS/TS/HTML(mit tidy, normalized)
- Include-Handling
  - Include persist (`tools/search file`, all...) für lange Sessions – auf Basis Prompt-Objekt-Hash in Verzeichnis
  	- ist ein speicher hash prompt, zieldatei im cahe für session, eher backup als cache
  	- Erneutes Einlesen bestimmt sich aus Timestamp der gecachten Datei
- Autoapprover: Deepseek kann gleichzeitig mehrere Tool-Calls senden – als ein Block ausgeben mit nur einem Call-Kommando und zwei YAML-Blöcken - also umverpacken über ein container toolcall, dieser liefert ein aggregiertes Ergebnis

### SDK
- Google SDK entfernen und gegen eigene SDK tauschen (spart 16mb)

## Ideas

- **Markdown-Table** Autoformat-Support
- **Soft-Prompts** komprimiert erstellen mit LLMLingua und LLM-Selbstkompression
- **Phases**: Research (human augmented) → Retrieval (Preprocess-Agent: Dateien, Specs, Schemas, Studien, APIs) → Planning (High-Tier) → Execution (Dumb-Agent)
	- Idee alle retrieval calls in einer session zu mergen, so lassen sich kontext dumps erstellen udn wiederverwenden, spart retreval und lopps
- Weitere Tools für Research: Semantic Scholar, arXiv API Access
- neuer modus, platzhalter semantik für code, KI bekommt kontext und ein give_answer tool
	- der platzhalten wird mit dem give_answer ersetzt