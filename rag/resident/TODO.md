Nicht in trigramme zerlegen
Cleanup:
- Methoden nur von tests und nicht im code aufgerufen werden bereinigen

IR-Graph based Coding ideas:
- IR datenbank als graph mit visualisierung
- dependencies Abhängigkeit limitieren: ausgehend begrenzt, eingehend beliebig pro funktion/objekt
- Aggregieren: wenn konstante in methode alleinig verwendet, dann zur Methode/Objekt ausgeben
- IR Graph als server mit live updates und AST rendering

TODO:

- dynamische indexverwaltung aus RAG heraus, nur chunks aktualisieren deren Content sich geändert hat
	- indexverwaltung abbrechbar nach laufzeit oder hintergrund thread
- materialize aktuell kein anwendungsfall