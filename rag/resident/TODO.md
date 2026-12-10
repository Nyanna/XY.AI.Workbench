- Anteil von workern macht nur GPU arbeit, mit höherer Thread prio nice
- in Outline topics und prompt filtern und selektieren und damit eine neue session eröffnen können
	- modus von bracnhing in derselben sessiopn
	- archive from here feature lagert ab punkt aus in nebengelagerte prompr datei
- Tokenruler ändern, wichtig ist Input plus output plus reasoning (ist output?) pro section, das total ist die Summe daraus
	offset merken mit allen Result stats und dann nicht lineare anzeige
Tool:
```yaml
id: call_8640529ead134f339d12941a3dfa7c1c
tool: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/batch/AIBatchManager.java
    id: AIBatchManager.X74MKQ|3rQF7Q
    source: ""
    



- Methoden per script finden die nur von tests und nicht im code aufgerufen werden
- Keine unittests mit logging als contract abbildung -> konvertieren
- profiling läuft wohl nicht der profile, schnelle profilierung probieren
- indizierung optimieren mit weniger genauigkeit

Done
* Rsident tests brauchen zu lang
* l10 verzeichnisse flach machen, mit a-z, alle module und gruppen gleich, abhängigkeiten nur nach unten
* test damit  a nicht b, also aufwärts referenziert
* mod dateien sollen keine objekte enthalten
* Nach doppelten implementierungen und missmatch prüfen (cleanup)
* Feature code prüfen und entfernen