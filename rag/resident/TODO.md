- Anteil von workern macht nur GPU arbeit, mit höherer Thread prio nice
- in Outline topics und prompt filtern und selektieren und damit eine neue session eröffnen können
	- modus von bracnhing in derselben sessiopn
	- archive from here feature lagert ab punkt aus in nebengelagerte prompr datei
- MCPC bei init fehler einmalig neu verbinden
- Tokenruler ändern, wichtig ist Input plus output plus reasoning (ist output?) pro section, das total ist die Summe daraus
Tool:
```yaml
id: call_8640529ead134f339d12941a3dfa7c1c
tool: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/batch/AIBatchManager.java
    id: AIBatchManager.X74MKQ|3rQF7Q
    source: ""
    
Was das für ein Fehler?, WelcheDatei warum nur ein Fehler und kein Result? Wohl letztes
```yaml
id: call_9f396047faf3430f843a8c902682a437
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/api/IExecutor.java
    name: IExecutor
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/autoapprove/AutoApprover.java
    name: evaluate
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/AIAnswer.java
    name: AIAnswer
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    name: OpenAIConnector
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIRequest.java
    name: OpenAIRequest
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/IModelResponse.java
    name: IModelResponse
  reason: Signaturen für einen Offline-Connector und einen echten OpenAI-Request-Aufbau ohne Netzwerk prüfen.
```
/call call_9f396047faf3430f843a8c902682a437
ToolResult:
```yaml
id: call_9f396047faf3430f843a8c902682a437
result:
  find:
    error: File not found.
```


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