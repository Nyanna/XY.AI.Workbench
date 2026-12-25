# TODO
enable und alls comment zurückmelden
- Tool sder console hinzufügen können nach aktivierung
 - WIe steuern welches Tool das modell wo benutzt? Unterschiedliche sichbarkeiten?
 - mit enable tool in session commands claude und modell getrennt, edit_tools oder header
 - Tool Optionsbereich mit Settings
 - MCP schema um settings erweitern statt argumente, oder aber argumente bekommen ein metafeld für inferenz deaktivieren
 - Oder besser, separater endpoint für tool settings
 
- **Markdown-Table** Autoformat-Support -> Tool oder rechtsklickhandler
	- rechtklick im Editor "Markdown" -> "Format Table"
- Soft-Prompt Tool für komprimiert erstellen mit LLMLingua und LLM-Selbstkompression vielleicht für RAG
	- und rechtklick modus "MCPC" -> "Compress Lingua"
- neuer modus, platzhalter semantik für code, KI bekommt kontext und ein give_answer tool
	- der platzhalten wird mit dem give_answer ersetzt, welcher Kontext und wie auswählen? Kontext File in dir? Neuer "Context Mode"
	
- Auch AST für JS/TS/HTML(mit tidy, normalized)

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
  * IR ständig via Server im speicher halten für referenz und symbolsuche

- RAG
  - AST engine für chunking nutzen
  - 2 stage system der results, liefern zeilen, zeilen, chunks/ast oder outline?
