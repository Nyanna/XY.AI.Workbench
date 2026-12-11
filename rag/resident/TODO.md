- Rule, keine commands.json lesen oder schreiben durfen, auch keine .mcpcignore, .gitignore (liste von ausschlüssen)
- Methoden per script finden die nur von tests und nicht im code aufgerufen werden
	- IR datenbank als graph mit visualisierung
	- Archunit regeln in postcheck regeln für den IR graph edit konvertieren
- offentliche schnittstelle pubcrate
- Keine unittests mit logging als contract abbildung -> konvertieren
- profiling läuft wohl nicht der profile, schnelle profilierung probieren
- indizierung optimieren mit weniger genauigkeit
- andere architekturen entfernen

- keine use/imports woanders als im kopf

imports im body, dependencies abhängigkeit von limitieren aausgehend beliebig pro funktion, konstante in methode wenn alleinig verwendet, lib soll dateiweise basieren,, als server auf clio gleich beenden
bereits im AST edit prüfbar

# Done
* Anteil von workern macht nur GPU arbeit, mit höherer Thread prio nice
* Rsident tests brauchen zu lang
* l10 verzeichnisse flach machen, mit a-z, alle module und gruppen gleich, abhängigkeiten nur nach unten
* test damit  a nicht b, also aufwärts referenziert
* mod dateien sollen keine objekte enthalten
* Nach doppelten implementierungen und missmatch prüfen (cleanup)
* Feature code prüfen und entfernen