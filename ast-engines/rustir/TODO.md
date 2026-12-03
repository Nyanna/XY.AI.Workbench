- Layer komprimieren
- Einzelne Knoten mit Tag markieren Beispiel GPU Subengine,so das benamte Subpakete entstehen können statt der Anonyme Graph
- Besseren Weg finden Anonyme Objekten einen besseren Namen zu geben analog einer menschlichen paketstruktur nach semantischem areal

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