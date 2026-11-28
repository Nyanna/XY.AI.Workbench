In `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java` gibt es einen neuen Block. Dieser modifiziert das nur ein Prompt an das Modell geschickt wird, wenn keine Kontrollnachrichten vorliegen. Der Block sitzt blöd , ich mag nicht das es ein precheck ist. Besser wäre den versandt in die readuntil zu schieben. Allerdings ist die Logik auch dort sehr komplex schon.
SystemInit:  id=02a66f49-7b7d-4c65-ab19-ad66793578d6, cwd=/home/user/xyan/xy.ai.workbench, model=claude-opus-5-5
ReasoningToken: 11
Control Request:
```yaml
id: b688-44-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
  reason: "Struktur von CCConnector.java verstehen, um den neuen Block und readUntil zu finden"
```
/answer b688-44-0 allow
Control Request:
```yaml
id: b688-45-44
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: HKJFAE|ISOT45
          excert: import java.io.IOException;
        - id: zKPFUY|ttZWRa
          excert: import xy.ai.conscious.model.Model.KeyPattern;
        - id: CCConnector
          excert: "public class CCConnector implements IAIConnector<CCRequest, CCResponse> {"
          children:
          - id: CCConnector.gou8f5|51qlkr
            excert: private static final int DEAD_TIMEOUT = 180_000;
          - id: CCConnector.CCConnector
            excert: "public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdap…"
          - id: CCConnector.addApprovalListener
            excert: public void addApprovalListener(Consumer<ControlApproval> listener)
            docstring: Notified of every control request answer the control endpoint accepted.
          - id: CCConnector.getSupportedKeyPattern
            excert: public KeyPattern getSupportedKeyPattern()
          - id: CCConnector.createRequest
            excert: "public CCRequest createRequest(Prompt prompt, IProgress mon)"
          - id: CCConnector.SessionRequestCallbacks
            excert: private static class SessionRequestCallbacks implements SessionCallbacks<String…
            children:
            - id: CCConnector.SessionRequestCallbacks.message
              excert: "public String message(Role role, String text)"
          - id: CCConnector.executeRequest
            excert: "public CCResponse executeRequest(CCRequest req, IProgress mon)"
          - id: CCConnector.readUntilResult
            excert: "private CCResponse readUntilResult(CCRequest req, CCSession session, IProgress …"
          - id: CCConnector.abbreviateForStatus
            excert: private static String abbreviateForStatus(String s)
          - id: CCConnector.convertResponse
            excert: "public AIAnswer convertResponse(CCResponse resp, IProgress mon)"
```
/answer b688-45-44 allow
Control Request:
```yaml
id: b688-46-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    ids:
    - CCConnector.gou8f5|51qlkr
    - CCConnector.CCConnector
    - CCConnector.executeRequest
    - CCConnector.readUntilResult
  reason: "executeRequest und readUntilResult lesen, um den Precheck-Block und die Lese-Schleife zu verstehen"
```
/answer b688-46-0 allow
Control Request:
```yaml
id: b688-47-46
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.gou8f5|51qlkr
          type: StatementGroup
          code: |2
              private static final int DEAD_TIMEOUT = 180_000;
              private static final long CONTROL_CHECK_INTERVAL_MS = 300;
              private static final long IDLE_WAIT_MS = 50;
              private final CCRequestBuilder requestBuilder = new CCRequestBuilder();
              private final ProtocolParser jsonParser = new ProtocolParser();
              private final CCControlClient controlClient;
              private final SessionCallbacks<String> callbacks = new SessionRequestCallbacks();
              private final CCSessionManager sessionManager;
              private final IncludeProcessor<String> includeProcessor;
        - id: CCConnector.CCConnector
          type: ConstructorDeclaration
          code: |2
              public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdapter, IMCPCLauncher mcpc) {
                this.sessionManager = sessionManager;
                this.includeProcessor = new IncludeProcessor<>(includeAdapter);
                this.controlClient = new CCControlClient(mcpc);
              }
        - id: CCConnector.executeRequest
          type: MethodDeclaration
          code: "  @Override\n  public CCResponse executeRequest(CCRequest req, IProgress mon) {\n    IProgress sub = mon.setTask(\"Executing prompt\", 2);\n    CCSession session = null;\n    TimeStats ts = new TimeStats();\n    ts.start();\n    String relativeFilePath = req.arg.project.relativize(Paths.get(req.arg.absoluteFilePath)).toString();\n    FrozenConfig fc = req.config;\n    CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);\n    params.setTitle(req.title);\n    Command command = req.arg.command;\n    // A follow-up (e.g. auto-approved answer) stays in the session it originates from; only a fresh,\n    // user-triggered prompt falls back to the session currently selected in the UI.\n    String selectedUuid = req.arg.sessionUuid != null ? req.arg.sessionUuid : sessionManager.getSelectedSessionUuid();\n    if (command instanceof ResumeCommand rc) {\n      sub.setTaskName(\"Importing session\");\n      sessionManager.importSession(rc.parameter(0), params);\n      return new CCResponse(req.id, \"Session created\");\n    }\n    if (command instanceof ExitCommand) {\n      session = sessionManager.getSession(selectedUuid, params);\n      sub.setTaskName(\"Terminating CLI process\");\n      session.terminate();\n      return new CCResponse(req.id, \"Session closed!\");\n    }\n    if (command instanceof AnswerCommand ac) {\n      // resolve the session first: do not answer the control request if its session is gone\n      session = sessionManager.getSession(selectedUuid, params);\n      ts.control(() -> controlClient.answer(ac.parameter(0), ac.action(), ac.parameter(2), ac.yaml()));\n    } else if (command instanceof CallCommand) {\n      if (req.arg.yaml == null || req.arg.yaml.isBlank())\n        throw new IllegalArgumentException(\"No preceding ```yaml block found before /call\");\n      session = sessionManager.getSession(selectedUuid, params);\n      if (!ts.control(() -> controlClient.submitEdit(req.arg.yaml)))\n        throw new IllegalArgumentException(\"Invalid or incomplete edit YAML block\");\n    } else if (command == null) {\n      sub.setTaskName(\"Acquiring session\");\n      session = sessionManager.requestSession(selectedUuid, params);\n    } else\n      throw new UnsupportedOperationException(\"Unsupported command: \" + command.prefix());\n    try {\n      if (req.arg.sessionUuid == null)\n        req.arg.sessionUuid = session.getSessionUuid();\n      session.setInPrompt(true);\n      if (command == null) {\n        if (AgentProfile.MCPC.equals(session.getParameters().agentProfile) && !ts.control(() -> controlClient.isMCPCAvailable()))\n          throw new IllegalStateException(\"MCPC not reachable for AgentProfile\");\n        { //neuer block\n\t        CCSession current = session;\n\t        CCResponse pending = new CCResponse(req.id);\n\t        ts.control(() -> {\n\t          controlClient.checkControlEndpoint(pending, current.getID());\n\t          return null;\n\t        });\n\t        if (pending.isReady()) {\n\t          // The model is still waiting inside its turn; a new message would desync request and result.\n\t          pending.resultText = \"Prompt not sent: a control request is still open. Answer it first.\\n\" + pending.resultText;\n\t          pending.sessionId = session.getID();\n\t          return pending;\n\t        }\n        }\n        sub.setTaskName(\"Sending prompt\");\n        String promptJson = requestBuilder.buildPromptJson(req.promptText);\n        long t0 = System.nanoTime();\n        session.writeLine(promptJson);\n        ts.ioMs += (System.nanoTime() - t0) / 1_000_000;\n        ts.sent++;\n      }\n      sub.setTaskName(\"Waiting for answer\");\n      return readUntilResult(req, session, sub.subProgress(), ts);\n    } catch (IOException e) {\n      throw new IllegalStateException(\"Claude Code CLI error\", e);\n    } finally {\n      session.setInPrompt(false);\n    }\n  }\n"
        - id: CCConnector.readUntilResult
          type: MethodDeclaration
          code: |2
              private CCResponse readUntilResult(CCRequest req, CCSession session, IProgress mon, TimeStats ts) throws IOException {
                IProgress sub = mon.setTask("Reading Claude output", 10000);
                CCResponse resp = new CCResponse(req.id);
                String line;
                long lastDataAt = System.nanoTime();
                long lastControlAt = 0;
                boolean errDead = false;
                while (true) {
                  long before = lastDataAt;
                  // Sources are probed without blocking; a source is only read if it has data.
                  // lastDataAt is set on receipt and after processing, so processing time never counts against the limit.
                  if (!errDead)
                    try {
                      if (session.hasError()) {
                        String errLine = ts.io(() -> session.readError());
                        if (errLine != null) {
                          lastDataAt = System.nanoTime();
                          LOG.error("CLI stderr: " + errLine);
                          resp.resultText = (resp.resultText == null ? "" : resp.resultText + "\n") + errLine;
                        }
                      }
                    } catch (Exception ex2) {
                      LOG.error("Error reading stderr: ", ex2);
                      // avoid a hot loop on a broken stream
                      errDead = true;
                    }
                  try {
                    if (session.hasOutput() && (line = ts.io(() -> session.readLine())) != null) {
                      lastDataAt = System.nanoTime();
                      ts.received++;
                      session.setLastRawLine(line);
                      IProgress monInner = mon.setTask(abbreviateForStatus(line), 1);
                      monInner.worked();
                      jsonParser.parseLine(resp, session, sub, line);
                      lastDataAt = System.nanoTime();
                    }
                  } catch (Exception ex) {
                    LOG.error("Error reading line: ", ex);
                    resp.resultText = ex.getMessage();
                    lastDataAt = System.nanoTime();
                  }
                  boolean idle = lastDataAt == before;
                  if (idle && !resp.isReady()) {
                    // Check control endpoint (HTTP), rate limited to limit CPU spent on state lookups
                    long now = System.currentTimeMillis();
                    if (now - lastControlAt >= CONTROL_CHECK_INTERVAL_MS) {
                      lastControlAt = now;
                      ts.control(() -> {
                        controlClient.checkControlEndpoint(resp, session.getID());
                        return null;
                      });
                    }
                    if (!resp.isReady()) {
                      long silentMs = (System.nanoTime() - lastDataAt) / 1_000_000;
                      if (silentMs > DEAD_TIMEOUT)
                        throw new IOException("Stuck detection: no data from STDOUT/STDERR for " + silentMs / 1000 + " seconds (session " + session.getID() + ", received=" + ts.received + ", lastLine=" + abbreviateForStatus(String.valueOf(session.getLastRawLine())) + ")");
                      try {
                        Thread.sleep(IDLE_WAIT_MS);
                      } catch (InterruptedException ie) {
                        Thread.currentThread().interrupt();
                        throw new IOException("Interrupted while waiting for Claude Code output (session " + session.getID() + ")", ie);
                      }
                    }
                  }
                  if (resp.isReady()) {
                    resp.sessionId = session.getID();
                    ts.stop();
                    session.time.add(ts);
                    resp.time.add(ts);
                    resp.time.totalMs = session.time.totalMs;
                    session.stats.add(resp.stats);
                    session.stats.totalToken = session.stats.inputToken + session.stats.cacheCreate;
                    return resp;
                  }
                  sessionManager.onSessionChanged(session);
                }
              }
```
/answer b688-47-46 allow
ReasoningToken: 2568
Control Request:
```yaml
id: b688-48-0
toolName: ast_edit
arguments:
  edit_marks:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    start_marker: session.setInPrompt(true);
    end_marker: "sub.subProgress(), ts);"
    content: |-
      session.setInPrompt(true);
            String promptJson = null;
            if (command == null) {
              if (AgentProfile.MCPC.equals(session.getParameters().agentProfile) && !ts.control(() -> controlClient.isMCPCAvailable()))
                throw new IllegalStateException("MCPC not reachable for AgentProfile");
              promptJson = requestBuilder.buildPromptJson(req.promptText);
            }
            sub.setTaskName("Waiting for answer");
            return readUntilResult(req, session, promptJson, sub.subProgress(), ts);
  replace:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.readUntilResult
    source: |2
        /**
         * @param promptJson sent once the session is idle and no control request is open; {@code null} to only read
         */
        private CCResponse readUntilResult(CCRequest req, CCSession session, String promptJson, IProgress mon, TimeStats ts) throws IOException {
          IProgress sub = mon.setTask("Reading Claude output", 10000);
          CCResponse resp = new CCResponse(req.id);
          String line;
          String unsent = promptJson;
          long lastDataAt = System.nanoTime();
          long lastControlAt = 0;
          boolean errDead = false;
          while (true) {
            long before = lastDataAt;
            // Sources are probed without blocking; a source is only read if it has data.
            // lastDataAt is set on receipt and after processing, so processing time never counts against the limit.
            if (!errDead)
              try {
                if (session.hasError()) {
                  String errLine = ts.io(() -> session.readError());
                  if (errLine != null) {
                    lastDataAt = System.nanoTime();
                    LOG.error("CLI stderr: " + errLine);
                    resp.resultText = (resp.resultText == null ? "" : resp.resultText + "\n") + errLine;
                  }
                }
              } catch (Exception ex2) {
                LOG.error("Error reading stderr: ", ex2);
                // avoid a hot loop on a broken stream
                errDead = true;
              }
            try {
              if (session.hasOutput() && (line = ts.io(() -> session.readLine())) != null) {
                lastDataAt = System.nanoTime();
                ts.received++;
                session.setLastRawLine(line);
                IProgress monInner = mon.setTask(abbreviateForStatus(line), 1);
                monInner.worked();
                jsonParser.parseLine(resp, session, sub, line);
                lastDataAt = System.nanoTime();
              }
            } catch (Exception ex) {
              LOG.error("Error reading line: ", ex);
              resp.resultText = ex.getMessage();
              lastDataAt = System.nanoTime();
            }
            boolean idle = lastDataAt == before;
            if (idle && !resp.isReady()) {
              // Check control endpoint (HTTP), rate limited to limit CPU spent on state lookups.
              // lastControlAt starts at 0, so the first idle pass always checks before an unsent prompt goes out.
              long now = System.currentTimeMillis();
              if (now - lastControlAt >= CONTROL_CHECK_INTERVAL_MS) {
                lastControlAt = now;
                ts.control(() -> {
                  controlClient.checkControlEndpoint(resp, session.getID());
                  return null;
                });
              }
              if (!resp.isReady()) {
                if (unsent != null) {
                  writePrompt(session, unsent, ts);
                  unsent = null;
                  lastDataAt = System.nanoTime();
                } else {
                  long silentMs = (System.nanoTime() - lastDataAt) / 1_000_000;
                  if (silentMs > DEAD_TIMEOUT)
                    throw new IOException("Stuck detection: no data from STDOUT/STDERR for " + silentMs / 1000 + " seconds (session " + session.getID() + ", received=" + ts.received + ", lastLine=" + abbreviateForStatus(String.valueOf(session.getLastRawLine())) + ")");
                  try {
                    Thread.sleep(IDLE_WAIT_MS);
                  } catch (InterruptedException ie) {
                    Thread.currentThread().interrupt();
                    throw new IOException("Interrupted while waiting for Claude Code output (session " + session.getID() + ")", ie);
                  }
                }
              }
            }
            if (resp.isReady()) {
              if (unsent != null)
                // The previous turn is still open; a new message would desync request and result.
                resp.resultText = "Prompt not sent: the previous turn is still open (e.g. an unanswered control request).\n" + resp.resultText;
              resp.sessionId = session.getID();
              ts.stop();
              session.time.add(ts);
              resp.time.add(ts);
              resp.time.totalMs = session.time.totalMs;
              session.stats.add(resp.stats);
              session.stats.totalToken = session.stats.inputToken + session.stats.cacheCreate;
              return resp;
            }
            sessionManager.onSessionChanged(session);
          }
        }

        private static void writePrompt(CCSession session, String promptJson, TimeStats ts) throws IOException {
          long t0 = System.nanoTime();
          session.writeLine(promptJson);
          ts.ioMs += (System.nanoTime() - t0) / 1_000_000;
          ts.sent++;
        }
  reason: Precheck-Block entfernen und Prompt-Versand in readUntilResult verlagern (erster leerlaufender Control-Check entscheidet über den Versand)
```
/answer b688-48-0 allow
ReasoningToken: 20
Control Request:
```yaml
id: b688-49-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: readUntilResult\(
    file_include_mask:
    - '*.java'
    intent: check_existence
  reason: "Prüfen, ob readUntilResult noch an anderer Stelle mit alter Signatur aufgerufen wird"
```
/answer b688-49-0 allow
Control Request:
```yaml
id: b688-4a-49
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "return readUntilResult(req, session, promptJson, sub.subProgress(), ts);"
          - "private CCResponse readUntilResult(CCRequest req, CCSession session, String promptJson, IProgress mon, TimeStats ts) throws IOException {"
```
/answer b688-4a-49 allow
Result Stats: id=02a66f49-7b7d-4c65-ab19-ad66793578d6, total: 23082, in: 10, out: 6464, reason: 15, read: 40647, write: 16608, start: 1795906966420, end: 1795906976938, time: 10457, total: 62326, io: 0, control: 61, sent: 0, recv: 189
ReasoningToken: 15
Ich habe den Precheck entfernt. Das Senden des Prompts passiert jetzt in `readUntilResult`, ohne dass dort ein zusätzlicher Zweig nötig wurde. Kompiliert oder getestet habe ich es noch nicht.

**`executeRequest`** baut bei einem normalen Prompt nur noch `promptJson` und gibt ihn an `readUntilResult(req, session, promptJson, …)` weiter. Bei den Befehlen Answer und Call ist er `null`, dort wird also nur gelesen.

**`readUntilResult`** verschickt den Prompt beim ersten Durchlauf, in dem gerade nichts ankommt:
- Weil `lastControlAt` mit 0 startet, wird die Kontrollschnittstelle in diesem ersten ruhigen Durchlauf immer abgefragt. Das passiert also garantiert vor dem Senden. Ein eigener Precheck ist damit überflüssig.
- Bisher hieß es dort entweder „fertig“ oder „warten bzw. Hänger erkennen“. Jetzt gibt es dazwischen einen Schritt: Wenn keine Antwort fertig ist und der Prompt noch nicht verschickt wurde, wird er gesendet. Danach wird `lastDataAt` zurückgesetzt, damit die Hänger-Erkennung ab dem Senden zählt.
- Ist die Antwort fertig, solange der Prompt noch nicht verschickt ist, kommt die Meldung „Prompt not sent: …“ vor den Antworttext.
- Das eigentliche Schreiben steckt jetzt in der kleinen Hilfsmethode `writePrompt(...)`, inklusive Zeitmessung über `ts.ioMs` und dem Zähler `ts.sent++`.

**Was sich dadurch zusätzlich ändert:**
- Die Meldung greift jetzt nicht nur bei einer offenen Kontrollanfrage. Sie greift auch, wenn in der Ausgabe noch ein altes Ergebnis aus dem vorigen Durchgang liegt. Vorher wäre das als Antwort auf den neuen Prompt gelesen worden. Den Meldungstext habe ich deshalb allgemeiner formuliert.
- Liegt beim Start noch alte Ausgabe an, wird sie erst gelesen, bevor der Prompt rausgeht. Das ist eher ein Vorteil.
- Die Statusanzeige „Sending prompt“ gibt es nicht mehr. Das Schreiben geht praktisch sofort, deshalb steht da direkt „Waiting for answer“.
