- flache eingabeliste, key value oder flaches JSON
- dynmaische validierung gegen spec
- caching von tool listing
- 2 stage result caching
- kein result schema

- `/home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/resolve_name_conflicts.py`
- sse oder normal oder openapi, typ angeben -> schema validierung, json funktioniert als input für alle 
- `/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/mcp/client.py`
- ziel oder URL angeben, tool ID angeben
- steuerbar über knowledge im prompt wie commands.json im project freigegeben, zweite liste in gleicher datei, freischalten von server und tool ID
- agent kann sich schema dann selber ziehen

- also ein tool mit eingabe
- mcp alias/tool "exa/search", 
- output ist text/json/markdown -> braucht dann tools um filtern und verarbeiten zu können


TODO

- anpassen aufruf MCPC muss seine backtrack URL mit CLI übergeben
- MCPC muss neues script tool implementieren
- Markdown und COnsole script müssen selbe instanz starten
- funktioniert markdown noch?
wenn dann möchte cih das du prüfst warum der Markdown AST abstürtzt

In der Konsole zeigt `Object.keys(mcpTools)` die verfügbaren Tools. Das Schema steht unter `mcpTools[name].inputSchema`. Ein Tool lässt sich mit `await toolName({ ... })` aufrufen; bei Namenskollisionen oder Sonderzeichen funktioniert `await mcpTools[name]({ ... })`.
Der Startbefehl von MCPC bleibt unverändert. Korrigiert wurde der Einstiegspunkt: **Direkt aufgerufen startet er nur den AST-Server; importiert startet er nichts.** Den Launcher stattdessen auf das übergeordnete `Main.ts` umzubiegen, hätte auch den Script-Server gestartet.


`/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/markdown/__init__.py`
`/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/ast/generic/_markdown.py`