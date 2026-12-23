Bei der Verwendung von `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java` soll die ID mit der ID im Yaml Block validiert werden. Fehlen ist kein Fehler aber nicht passende ID's sind ein Fehler.

[include](/home/user/xyan/xy.ai.workbench/connector/project/index.md)
SystemInit:  id=d3672ec6-4ba8-4ab6-a311-3a2e9202652f, cwd=/home/user/xyan/xy.ai.workbench/connector, model=claude-sonnet-5-5
Control Request:
```yaml
id: 7ac0-1-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java
  reason: CallCommand.java verstehen
```
/answer 7ac0-1-0 allow
Control Request:
```yaml
id: 7ac0-2-1
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java
        nodes:
        - id: CallCommand
          excert: "public class CallCommand extends Command {"
          children:
          - id: CallCommand.SX50AH|QuqZES
            excert: public static final String CMD_CALL = "/call";
          - id: CallCommand.CallCommand
            excert: public CallCommand()
          - id: CallCommand.CallCommand_2
            excert: "private CallCommand(String id, String denialMessage)"
          - id: CallCommand.denialMessage
            excert: public String denialMessage()
          - id: CallCommand.prefix
            excert: public String prefix()
          - id: CallCommand.matches
            excert: public boolean matches(String line)
          - id: CallCommand.parse
            excert: public CallCommand parse(String line)
          - id: CallCommand.processorAction
            excert: public ProcessorAction processorAction()
```
/answer 7ac0-2-1 allow
Control Request:
```yaml
id: 7ac0-3-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java
    ids:
    - CallCommand
  reason: Quelltext lesen
```
/answer 7ac0-3-0 allow
Control Request:
```yaml
id: 7ac0-4-3
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java
        nodes:
        - id: CallCommand
          type: ClassOrInterfaceDeclaration
          excert: "public class CallCommand extends Command {"
          children:
          - id: CallCommand.SX50AH|QuqZES
            type: StatementGroup
            code: |2
                public static final String CMD_CALL = "/call";
          - id: CallCommand.CallCommand
            type: ConstructorDeclaration
            code: |2
                public CallCommand() {
                  super();
                }
          - id: CallCommand.CallCommand_2
            type: ConstructorDeclaration
            code: |2
                private CallCommand(String id, String denialMessage) {
                  super(id, denialMessage);
                }
          - id: CallCommand.denialMessage
            type: MethodDeclaration
            code: |2
                public String denialMessage() {
                  return parameter(1);
                }
          - id: CallCommand.prefix
            type: MethodDeclaration
            code: |2
                @Override
                public String prefix() {
                  return CallCommand.CMD_CALL;
                }
          - id: CallCommand.matches
            type: MethodDeclaration
            code: |2
                @Override
                public boolean matches(String line) {
                  return line != null && line.strip().startsWith(prefix());
                }
          - id: CallCommand.parse
            type: MethodDeclaration
            code: |2
                @Override
                public CallCommand parse(String line) {
                  String[] parts = line.strip().split("\\s+", 4);
                  String id = parts.length > 1 ? parts[1] : null;
                  String denialMessage = null;
                  if (parts.length > 2 && "deny".equalsIgnoreCase(parts[2]))
                    denialMessage = parts.length > 3 ? parts[3] : "Tool execution denied";
                  return new CallCommand(id, denialMessage);
                }
          - id: CallCommand.processorAction
            type: MethodDeclaration
            code: |2
                @Override
                public ProcessorAction processorAction() {
                  return ProcessorAction.REMOVE;
                }
```
/answer 7ac0-4-3 allow
ReasoningToken: 28
Control Request:
```yaml
id: 7ac0-5-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: CallCommand|CMD_CALL
    file_include_mask:
    - '*.java'
    limit: 40
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: (?i)yaml
    file_include_mask:
    - '*.java'
    limit: 40
  reason: Verwendung von CallCommand und YAML-Block finden
```
/answer 7ac0-5-0 allow
Control Request:
```yaml
id: 7ac0-6-5
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/conscious/autoapprove/AnswerParser.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - if (command instanceof CallCommand)
        - path: xy/ai/conscious/autoapprove/AutoApprover.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - "withBlock(item, CallCommand.CMD_CALL + \" \" + item.id());"
          - if (call == null || !(call.arg.command instanceof CallCommand) || call.arg.origin == null || !call.arg.origin.arg.processorEnabled)
        - path: xy/ai/conscious/commands/CallCommand.java
          matches:
          - "public class CallCommand extends Command {"
          - public static final String CMD_CALL = "/call";
          - "public CallCommand() {"
          - "private CallCommand(String id, String denialMessage) {"
          - return CallCommand.CMD_CALL;
          - "public CallCommand parse(String line) {"
          - "return new CallCommand(id, denialMessage);"
        - path: xy/ai/conscious/commands/CommandRegistry.java
          matches:
          - "new ResumeCommand(), new ExitCommand(), new ToolCommand(), new CallCommand(), new CallEditCommand(),"
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - "} else if (command instanceof CallCommand) {"
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - if (!(command instanceof ExitCommand) && !(command instanceof ToolCommand) && !(command instanceof CallCommand) && !(command instanceof CallEditCommand))
          - "if (req.command instanceof CallCommand call) {"
        - path: xy/ai/conscious/connector/mcp/MCPControlClient.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - sb.append(CallCommand.CMD_CALL);
        - path: xy/ai/conscious/harness/PromptHandler.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - if (prompt.arg.command instanceof CallCommand || prompt.arg.command instanceof ToolCommand)
          - if (!(cmd instanceof AnswerCommand) && !(cmd instanceof CallCommand))
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - if (arg.command instanceof CallCommand)
        - path: xy/ai/conscious/harness/SessionRenderer.java
          matches:
          - import xy.ai.conscious.commands.CallCommand;
          - "return String.format(\"%s\\n%s\\n%s %s\", IEditorInterface.TOOLUSE, YAML.toYamlBlock(node), CallCommand.CMD_CALL, call.id);"
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
```
/answer 7ac0-6-5 allow
Control Request:
```yaml
id: 7ac0-7-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    text: CallCommand call
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    text: instanceof CallCommand
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionRenderer.java
    text: CMD_CALL
  reason: Relevante Stellen lesen
```
/answer 7ac0-7-0 allow
Control Request:
```yaml
id: 7ac0-8-7
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
        nodes:
        - id: MCPConnector.executeRequest
          code: |2
              @Override
              public MCPResponse executeRequest(MCPRequest req, IProgress mon) {
                if (req.command instanceof ExitCommand) {
                  client.close();
                  String restart = switch(endpoint.restart()) {
                    case RESTARTED ->
                      ", MCPC restarted";
                    case FAILED ->
                      ", MCPC restart failed";
                    case NOT_LAUNCHED ->
                      "";
                  };
                  return new MCPResponse(req.id, "MCP connection closed" + restart);
                }
                if (req.command instanceof ToolCommand tc) {
                  String name = tc.parameter(0);
                  if (mon != null)
                    mon.setTaskName("MCP: tool schema — " + name);
                  JsonNode tool = client.findTool(name);
                  if (tool == null)
                    throw new IllegalArgumentException("Unknown tool: " + name);
                  return new MCPResponse(req.id, control.renderSchema(tool));
                }
                if (req.command instanceof CallCommand call) {
                  String denialMessage = call.denialMessage();
                  if (denialMessage != null)
                    return new MCPResponse(req.id, control.renderToolResult(TextNode.valueOf(call.parameter(0)), TextNode.valueOf(denialMessage)));
                  if (req.yamlBlock == null || req.yamlBlock.isBlank())
                    throw new IllegalArgumentException("No preceding ```yaml tool call block found before /call");
                  return invokeCall(req, control.parseYaml(req.yamlBlock), mon);
                }
                if (req.command instanceof CallEditCommand) {
                  if (req.command.parameter(0) == null || req.command.parameter(0).isBlank())
                    throw new IllegalArgumentException("No ```yaml tool call block found");
                  return invokeCall(req, control.parseYaml(req.command.parameter(0)), mon);
                }
                throw new UnsupportedOperationException("Unsupported command: " + req.command.prefix());
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.executeRequest
          code: |2
              @Override
              public CCResponse executeRequest(CCRequest req, IProgress mon) {
                IProgress sub = mon.setTask(String.format("CCCon: prompt [%s]", req.getID()), 2);
                CCSession session = null;
                TimeStats ts = new TimeStats();
                ts.start();
                String relativeFilePath = req.arg.project.relativize(Paths.get(req.arg.absoluteFilePath)).toString();
                FrozenConfig fc = req.config;
                CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);
                params.setTitle(req.title);
                Command command = req.arg.command;
                // A follow-up (e.g. auto-approved answer) stays in the session it originates from; only a fresh,
                // user-triggered prompt falls back to the session currently selected in the UI.
                String selectedUuid = req.arg.sessionUuid != null ? req.arg.sessionUuid : sessionManager.getSelectedSessionUuid();
                if (command instanceof ResumeCommand rc) {
                  sub.setTaskName("Importing session");
                  sessionManager.importSession(rc.parameter(0), params);
                  return new CCResponse(req.id, "Session created");
                }
                if (command instanceof ExitCommand) {
                  session = sessionManager.getSession(selectedUuid, params);
                  sub.setTaskName("Terminating CLI process");
                  session.terminate();
                  return new CCResponse(req.id, "Session closed!");
                }
                if (command instanceof AnswerCommand ac) {
                  // resolve the session first: do not answer the control request if its session is gone
                  session = sessionManager.getSession(selectedUuid, params);
                  ts.control(() -> controlClient.answer(ac.parameter(0), ac.action(), ac.parameter(2), ac.yaml()));
                } else if (command instanceof CallCommand) {
                  if (req.arg.yaml == null || req.arg.yaml.isBlank())
                    throw new IllegalArgumentException("No preceding ```yaml block found before /call");
                  session = sessionManager.getSession(selectedUuid, params);
                  if (!ts.control(() -> controlClient.submitEdit(req.arg.yaml)))
                    throw new IllegalArgumentException("Invalid or incomplete edit YAML block");
                } else if (command == null) {
                  sub.setTaskName("Acquiring session");
                  session = sessionManager.requestSession(selectedUuid, params);
                } else
                  throw new UnsupportedOperationException("Unsupported command: " + command.prefix());
                try {
                  if (req.arg.sessionUuid == null)
                    req.arg.sessionUuid = session.getSessionUuid();
                  session.setInPrompt(true);
                  String promptJson = null;
                  if (command == null) {
                    if (AgentProfile.MCPC.equals(session.getParameters().agentProfile) && !ts.control(() -> mcpc.isMCPCAvailable()))
                      throw new IllegalStateException("MCPC not reachable for AgentProfile");
                    promptJson = requestBuilder.buildPromptJson(req.promptText);
                  }
                  sub.setTaskName("Waiting for answer");
                  session.prepare();
                  return readUntilResult(req, session, promptJson, sub.subProgress(), ts);
                } catch (IOException e) {
                  throw new IllegalStateException("Claude Code CLI error", e);
                } finally {
                  session.setInPrompt(false);
                }
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionRenderer.java
        nodes:
        - id: SessionRenderer.toolCall
          code: |2
              public static String toolCall(ToolCall call) {
                ObjectNode node = MAPPER.createObjectNode();
                node.put("id", call.id == null ? "" : call.id);
                node.put("tool", call.name == null ? "" : call.name);
                node.set("arguments", call.arguments != null && call.arguments.isObject() ? call.arguments : MAPPER.createObjectNode());
                return String.format("%s\n%s\n%s %s", IEditorInterface.TOOLUSE, YAML.toYamlBlock(node), CallCommand.CMD_CALL, call.id);
              }
```
/answer 7ac0-8-7 allow
ReasoningToken: 136
Control Request:
```yaml
id: 7ac0-9-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    name: invokeCall
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPControlClient.java
    name: parseYaml
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/Command.java
    node_type: ClassOrInterfaceDeclaration
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCControlClient.java
    name: submitEdit
  reason: "invokeCall, parseYaml, submitEdit und Command-Basisklasse lesen"
```
/answer 7ac0-9-0 allow
Control Request:
```yaml
id: 7ac0-a-9
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
        nodes:
        - id: MCPConnector.invokeCall
          code: |2
              private MCPResponse invokeCall(MCPRequest req, JsonNode call, IProgress mon) {
                String name = call.path("tool").asText(null);
                if (name == null || name.isBlank())
                  throw new IllegalArgumentException("Tool call is missing the 'tool' field");
                if (mon != null)
                  mon.setTaskName("MCP: calling — " + name);
                JsonNode tool = client.findTool(name);
                JsonNode arguments = control.fillReason(tool, call.path("arguments"));
                JsonNode result = client.callTool(name, arguments, call.path("id"), sessionKeyOf(req.getPrompt()), req.tools, req.mcpcIgnoreAdditions);
                ObjectNode payload = ((ObjectNode) result).deepCopy();
                JsonNode toolCallId = payload.remove("id");
                return new MCPResponse(req.id, control.renderToolResult(toolCallId, payload));
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPControlClient.java
        nodes:
        - id: MCPControlClient.parseYaml
          code: |2
              public JsonNode parseYaml(String block) {
                try {
                  JsonNode node = yaml.readTree(block);
                  if (node == null || !node.isObject())
                    throw new IllegalArgumentException("Tool call YAML must be a mapping");
                  return node;
                } catch (JsonProcessingException e) {
                  throw new IllegalArgumentException("Invalid YAML tool call: " + e.getMessage(), e);
                }
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/Command.java
        nodes:
        - id: Command
          type: ClassOrInterfaceDeclaration
          code: "public abstract class Command {\n\n\tpublic enum ProcessorAction {\n\t\tREMOVE, TRANSFORM, IGNORE_BLOCK, NONE\n\t}\n\n\tprotected final String[] parameters;\n\n\tprotected Command(String... parameters) {\n\t\tthis.parameters = parameters;\n\t}\n\n\tpublic abstract String prefix();\n\n\tpublic boolean matches(String line) {\n\t\treturn line != null && line.strip().startsWith(prefix());\n\t}\n\n\tpublic abstract Command parse(String line);\n\n\tpublic abstract ProcessorAction processorAction();\n\n\tpublic String parameter(int i) {\n\t\treturn parameters.length > i ? parameters[i] : null;\n\n\t}\n}\n"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCControlClient.java
        nodes:
        - id: CCControlClient.submitEdit
          code: |2
              public boolean submitEdit(String yamlBlock) {
                if (yamlBlock == null || yamlBlock.isBlank())
                  return false;
                JsonNode edited;
                try {
                  edited = fromYaml(yamlBlock);
                } catch (Exception e) {
                  throw new IllegalArgumentException("YAML Error", e);
                }
                if (edited == null || !edited.isObject() || !edited.hasNonNull("id"))
                  return false;
                submit((ObjectNode) edited);
                return true;
              }
```
/answer 7ac0-a-9 allow
ReasoningToken: 295
Control Request:
```yaml
id: 7ac0-b-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCControlClient.java
    name: fromYaml
  reason: fromYaml-Sichtbarkeit und Imports prüfen
```
/answer 7ac0-b-0 allow
Control Request:
```yaml
id: 7ac0-c-b
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCControlClient.java
        nodes:
        - id: CCControlClient.fromYaml
          code: |2
              public JsonNode fromYaml(String text) throws JsonProcessingException {
                return yaml.readTree(text);
              }
```
/answer 7ac0-c-b allow
Control Request:
```yaml
id: 7ac0-d-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/CallCommand.java
    id: CallCommand.denialMessage
    position: before
    source: |2+
        /**
         * Validates the id of this command against the id of the yaml tool call block.
         * A missing id (on either side) is accepted, a differing id is an error.
         */
        public void validateId(String yamlId) {
          String id = parameter(0);
          if (id == null || id.isBlank() || yamlId == null || yamlId.isBlank())
            return;
          if (!id.strip().equals(yamlId.strip()))
            throw new IllegalArgumentException(String.format("Tool call id mismatch: %s %s does not match yaml block id '%s'", CMD_CALL, id, yamlId));
        }

  reason: ID-Validierung in CallCommand ergänzen und in beiden Connectoren verwenden
```
/answer 7ac0-d-0 allow
ReasoningToken: 447
Control Request:
```yaml
id: 7ac0-e-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    id: MCPConnector.executeRequest
    old_text: "      return invokeCall(req, control.parseYaml(req.yamlBlock), mon);"
    new_text: |2-
            JsonNode yamlCall = control.parseYaml(req.yamlBlock);
            call.validateId(yamlCall.path("id").asText(null));
            return invokeCall(req, yamlCall, mon);
  reason: "MCPConnector: ID gegen YAML prüfen"
```
/answer 7ac0-e-0 allow
Control Request:
```yaml
id: 7ac0-f-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: |2-
          } else if (command instanceof CallCommand) {
            if (req.arg.yaml == null || req.arg.yaml.isBlank())
              throw new IllegalArgumentException("No preceding ```yaml block found before /call");
    new_text: |2-
          } else if (command instanceof CallCommand cc) {
            if (req.arg.yaml == null || req.arg.yaml.isBlank())
              throw new IllegalArgumentException("No preceding ```yaml block found before /call");
            try {
              cc.validateId(controlClient.fromYaml(req.arg.yaml).path("id").asText(null));
            } catch (JsonProcessingException e) {
              throw new IllegalArgumentException("YAML Error", e);
            }
  reason: "CCConnector: ID gegen YAML prüfen"
```
/answer 7ac0-f-0 allow
ReasoningToken: 70
Control Request:
```yaml
id: 7ac0-10-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode
    pattern: ^import com.fasterxml
    file_include_mask:
    - CCConnector.java
  reason: Imports von CCConnector prüfen
```
/answer 7ac0-10-0 allow
Control Request:
```yaml
id: 7ac0-11-10
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode
```
/answer 7ac0-11-10 allow
Control Request:
```yaml
id: 7ac0-12-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    position: before
    source: ""
    addImport:
    - import com.fasterxml.jackson.core.JsonProcessingException;
  reason: Import ergänzen
```
/answer 7ac0-12-0 allow
Control Request:
```yaml
id: 7ac0-13-12
result:
  structuredContent:
    insert:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        id: CCConnector.executeRequest
        error: "no member declarations found:"
```
/answer 7ac0-13-12 allow
Text:
 Leere Quelle geht nicht; ich nutze stattdessen einen edit_block mit addImport.
Control Request:
```yaml
id: 7ac0-14-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: "} else if (command instanceof CallCommand cc) {"
    new_text: "} else if (command instanceof CallCommand cc) {"
    addImport:
    - import com.fasterxml.jackson.core.JsonProcessingException;
  reason: Import ergänzen
```
/answer 7ac0-14-0 allow
Control Request:
```yaml
id: 7ac0-15-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Tests ausführen
```
/answer 7ac0-15-0 allow
Control Request:
```yaml
id: 7ac0-16-15
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 99 tests passed
```
/answer 7ac0-16-15 allow
Result Stats: id=d3672ec6-4ba8-4ab6-a311-3a2e9202652f, total: 23167, in: 22, out: 4850, read: 124282, write: 18295, start: 1798011024828, end: 1798011028919, time: 4031, total: 91934, control: 60, recv: 102
Die ID aus `/call <id>` wird jetzt gegen die `id` im YAML-Block geprüft. Alle 99 Tests laufen durch. Ich habe keine neuen Tests geschrieben, also ist der neue Fall selbst nicht getestet.

- **`CallCommand`:** Die neue Methode `validateId(String yamlId)` vergleicht die ID aus dem Befehl mit der YAML-ID, ignoriert dabei Leerzeichen am Rand und wirft bei einer Abweichung eine `IllegalArgumentException`. Die Meldung lautet: `Tool call id mismatch: /call X does not match yaml block id 'Y'`. Fehlt die ID im Befehl oder im YAML (oder ist sie leer), ist das kein Fehler.
- **`MCPConnector`:** Die Prüfung läuft direkt nach dem Parsen des YAML und vor `invokeCall`. Beim Ablehnen mit `deny` wird weiterhin nicht geprüft, weil dort kein YAML nötig ist.
- **`CCConnector`:** Die Prüfung läuft vor dem Holen der Session und vor `submitEdit`. Ungültiges YAML ergibt hier die Meldung `YAML Error`.

Im Claude-Code-Pfad lehnt `submitEdit` YAML ohne `id` ohnehin weiterhin ab. Eine fehlende YAML-ID ist dort also weiter ein Fehler, nur nicht über die neue Prüfung.
