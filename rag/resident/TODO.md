- IR qualifizierungen reduzieren -> müsste Resident korrigieren
- Rendernamen ändern
	- tests heißen wie das modul das sie einbindet plus test postfix

- prüfe warum pub(crate) in lib.rs entfernt wurden
- profiling läuft wohl nicht der profile, schnelle profilierung probieren
- step 10b ausführen und prüfen
	- indizierung optimieren mit weniger genauigkeit

Cleanup:
- Methoden nur von tests und nicht im code aufgerufen werden bereinigen
- ignorierte tests wieder aktivieren, prüfen, inkrementielles refactoring

IR-Graph based Coding ideas:
- IR datenbank als graph mit visualisierung
	- Archunit regeln in postcheck regeln für den IR graph edit konvertieren
- dependencies Abhängigkeit limitieren: ausgehend begrenzt, eingehend beliebig pro funktion/objekt
- Aggregieren: wenn konstante in methode alleinig verwendet, dann zur Methode/Objekt ausgeben
- IR Graph als server mit live updates und AST rendering