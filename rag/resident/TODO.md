- IR converter fixup: offentliche schnittstelle pubcrate irgendwo sicher für IR configurieren
ast tool returs kontrolliere new id nur bei new id wen ungleich
footer testlauf und reaktion check
arch fehlermeldung und anweisungen checken

Cleanup:
- Methoden per script finden die nur von tests und nicht im code aufgerufen werden
- profiling läuft wohl nicht der profile, schnelle profilierung probieren
- step 10b ausführen und prüfen
	- indizierung optimieren mit weniger genauigkeit
- ignorierte tests wieder aktivieren, prüfen, inkrementielles refactoring


IR-Graph based Coding ideas:
- IR datenbank als graph mit visualisierung
	- Archunit regeln in postcheck regeln für den IR graph edit konvertieren
- dependencies Abhängigkeit limitieren: ausgehend begrenzt, eingehend beliebig pro funktion/objekt
- Aggregieren: wenn konstante in methode alleinig verwendet, dann zur Methode/Objekt ausgeben
- IR Graph als server mit live updates und AST rendering