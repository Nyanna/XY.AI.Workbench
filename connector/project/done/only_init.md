Der `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java` soll den Tools Header nur einmalig nach der initialisierung senden und nicht bei jedem Request erneut. 

[include](/home/user/xyan/xy.ai.workbench/connector/project/index-bare.md)
SystemInit:  id=cd8ed2c2-43d7-4f01-adef-bcbdecd7b6bd, cwd=/home/user/xyan/xy.ai.workbench/connector, model=claude-sonnet-5-5
Control Request:
```yaml
id: 7727-e-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
  reason: MCPClient.java Struktur ansehen
```
/answer 7727-e-0 allow
Control Request:
```yaml
id: 7727-f-e
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
        nodes:
        - id: xtK3Zg|SpQVw5
          excert: import java.io.IOException;
        - id: 0l9Rpu|dc5NbX
          excert: import xy.ai.conscious.connector.claudecode.JsonUtil;
        - id: MCPClient
          excert: "public class MCPClient {"
          children:
          - id: MCPClient.jTdsvu|NjzB8b
            excert: public static final String MCPC_REASON_ARGUMENT = "reason";
          - id: MCPClient.Session
            excert: /**  * Server-side session as seen by the client; guarded by its own monitor wh…
            docstring: Server-side session as seen by the client; guarded by its own monitor while in …
            children:
            - id: MCPClient.Session.2r5xgR|7q6nvE
              excert: final String id;
            - id: MCPClient.Session.Session
              excert: Session(String id)
          - id: MCPClient.SessionNotInitializedException
            excert: private static final class SessionNotInitializedException extends IllegalArgume…
            children:
            - id: MCPClient.SessionNotInitializedException.9JjdHX|oatX8K
              excert: private static final long serialVersionUID = 1L;
            - id: MCPClient.SessionNotInitializedException.SessionNotInitializedException
              excert: SessionNotInitializedException(String message)
          - id: MCPClient.MC4HpA|cT35cW
            excert: private final ObjectMapper mapper = JsonUtil.mapper();
          - id: MCPClient.IConnectObserver
            excert: "public interface IConnectObserver {"
            children:
            - id: MCPClient.IConnectObserver.onConnect
              excert: abstract void onConnect(MCPClient client)
          - id: MCPClient.addConnectObserver
            excert: public void addConnectObserver(IConnectObserver observer)
          - id: MCPClient.findTool
            excert: public JsonNode findTool(String name)
          - id: MCPClient.listTools
            excert: public ArrayNode listTools()
          - id: MCPClient.renderToolCall
            excert: "public String renderToolCall(String name, JsonNode arguments)"
            docstring: "Renders a model-issued tool call as a fenced ```yaml block, in the same shape"
          - id: MCPClient.callTool
            excert: "public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId)"
          - id: MCPClient.callTool_2
            excert: "public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId, …"
          - id: MCPClient.callTool_3
            excert: "public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId, …"
          - id: MCPClient.toolsHeader
            excert: "private static String toolsHeader(String name, Collection<String> sessionTools)"
          - id: MCPClient.toSessionUuid
            excert: private static String toSessionUuid(String key)
          - id: MCPClient.unwrapPayload
            excert: private JsonNode unwrapPayload(JsonNode result)
          - id: MCPClient.withId
            excert: "private JsonNode withId(JsonNode payload, JsonNode id)"
          - id: MCPClient.extractErrorText
            excert: private String extractErrorText(JsonNode result)
          - id: MCPClient.close
            excert: public void close()
          - id: MCPClient.reset
            excert: private void reset()
            docstring: Forces a new handshake on every session; also used after any transport error.
          - id: MCPClient.ensureConnected
            excert: "private void ensureConnected(Session session, String tools)"
          - id: MCPClient.notifyConnected
            excert: private void notifyConnected()
          - id: MCPClient.sendRequest
            excert: "private JsonNode sendRequest(Session session, String tools, String method, Json…"
          - id: MCPClient.sendRequest_2
            excert: "private JsonNode sendRequest(Session session, String tools, String method, Json…"
          - id: MCPClient.send
            excert: "private JsonNode send(Session session, String tools, ObjectNode rpc, boolean ex…"
          - id: MCPClient.toAllowQuery
            excert: static String toAllowQuery(String additions)
          - id: MCPClient.parseMessage
            excert: private JsonNode parseMessage(HttpResponse<String> response) throws JsonProcess…
          - id: MCPClient.pickResponse
            excert: "private JsonNode pickResponse(String json, JsonNode current)"
          - id: MCPClient.request
            excert: "private ObjectNode request(String method, JsonNode params)"
          - id: MCPClient.notification
            excert: private ObjectNode notification(String method)
```
/answer 7727-f-e allow
Control Request:
```yaml
id: 7727-10-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
    ids:
    - MCPClient.Session
    - MCPClient.callTool_2
    - MCPClient.callTool_3
    - MCPClient.toolsHeader
    - MCPClient.reset
    - MCPClient.ensureConnected
    - MCPClient.sendRequest
    - MCPClient.sendRequest_2
    - MCPClient.send
    - MCPClient.toAllowQuery
    - MCPClient.listTools
    - MCPClient.findTool
    - MCPClient.close
  reason: Relevante Methoden lesen
```
/answer 7727-10-0 allow
Control Request:
```yaml
id: 7727-11-10
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
        nodes:
        - id: MCPClient.Session
          type: ClassOrInterfaceDeclaration
          excert: /**  * Server-side session as seen by the client; guarded by its own monitor wh…
          docstring: Server-side session as seen by the client; guarded by its own monitor while in …
          children:
          - id: MCPClient.Session.2r5xgR|7q6nvE
            type: StatementGroup
            code: |2
                  final String id;
                  volatile boolean initialized;
                  volatile String mcpSessionId;
          - id: MCPClient.Session.Session
            type: ConstructorDeclaration
            code: |2
                  Session(String id) {
                    this.id = id;
                  }
        - id: MCPClient.callTool_2
          type: MethodDeclaration
          code: |2
              public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId, String sessionKey, Collection<String> sessionTools) {
                return callTool(name, arguments, toolCallId, sessionKey, sessionTools, null);
              }
        - id: MCPClient.callTool_3
          type: MethodDeclaration
          code: |2
              public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId, String sessionKey, Collection<String> sessionTools, String mcpcIgnoreAdditions) {
                boolean hasToolCallId = toolCallId != null && !toolCallId.isMissingNode() && !toolCallId.isNull();
                boolean allTools = sessionKey == null || !hasToolCallId;
                Session session = allTools ? defaultSession : callSessions.computeIfAbsent(sessionKey, k -> new Session(toSessionUuid(k)));
                String tools = allTools ? ALL_TOOLS : toolsHeader(name, sessionTools);
                synchronized (session) {
                  ObjectNode params = mapper.createObjectNode();
                  params.put("name", name);
                  params.set("arguments", arguments != null && arguments.isObject() ? arguments : mapper.createObjectNode());
                  JsonNode result = sendRequest(session, tools, "tools/call", params, mcpcIgnoreAdditions);
                  boolean isError = result.path("isError").asBoolean(false);
                  if (!hasToolCallId && isError)
                    throw new IllegalArgumentException("MCP Error: " + extractErrorText(result));
                  JsonNode id = hasToolCallId ? toolCallId : TextNode.valueOf("call_" + UUID.randomUUID());
                  return withId(isError ? result : unwrapPayload(result), id);
                }
              }
        - id: MCPClient.toolsHeader
          type: MethodDeclaration
          code: |2
              private static String toolsHeader(String name, Collection<String> sessionTools) {
                Set<String> tools = new LinkedHashSet<>();
                if (sessionTools != null)
                  for (String tool : sessionTools) if (tool != null && !tool.isBlank())
                    tools.add(tool.strip());
                tools.add(name);
                return String.join(",", tools);
              }
        - id: MCPClient.reset
          type: MethodDeclaration
          code: |2
              private void reset() {
                defaultSession.initialized = false;
                callSessions.values().forEach(s -> s.initialized = false);
                toolCache = null;
              }
        - id: MCPClient.ensureConnected
          type: MethodDeclaration
          code: |2
              private void ensureConnected(Session session, String tools) {
                if (session.initialized)
                  return;
                session.mcpSessionId = null;
                ObjectNode params = mapper.createObjectNode();
                params.put("protocolVersion", PROTOCOL_VERSION);
                params.putObject("capabilities");
                ObjectNode info = params.putObject("clientInfo");
                info.put("name", "xy.ai.workbench");
                info.put("version", "1.0");
                send(session, tools, request("initialize", params), true, null);
                send(session, tools, notification("notifications/initialized"), false, null);
                session.initialized = true;
                if (session == defaultSession && !connectNotified) {
                  connectNotified = true;
                  new Thread(this::notifyConnected, "mcp-connect-notify").start();
                }
              }
        - id: MCPClient.sendRequest
          type: MethodDeclaration
          code: |2
              private JsonNode sendRequest(Session session, String tools, String method, JsonNode params) {
                return sendRequest(session, tools, method, params, null);
              }
        - id: MCPClient.sendRequest_2
          type: MethodDeclaration
          code: |2
              private JsonNode sendRequest(Session session, String tools, String method, JsonNode params, String allow) {
                ensureConnected(session, tools);
                try {
                  return send(session, tools, request(method, params), true, allow);
                } catch (SessionNotInitializedException e) {
                  // MCPC rejected the request before dispatching it, so it is safe to retry once.
                  ensureConnected(session, tools);
                  return send(session, tools, request(method, params), true, allow);
                }
              }
        - id: MCPClient.send
          type: MethodDeclaration
          code: |2
              private JsonNode send(Session session, String tools, ObjectNode rpc, boolean expectResult, String allow) {
                try {
                  String body = mapper.writeValueAsString(rpc);
                  String url = SERVER_URL;
                  String allowParam = toAllowQuery(allow);
                  if (allowParam != null)
                    url += "?allow=" + URLEncoder.encode(allowParam, StandardCharsets.UTF_8);
                  HttpRequest.Builder builder = HttpRequest.newBuilder().uri(URI.create(url)).timeout(TIMEOUT).header("Content-Type", "application/json").header("Accept", "application/json, text/event-stream").header("X-MCPC-TOOLS", tools).header("X-MCPC-CONTROL", "off").header("X-MCPC-SESSION-ID", session.id);
                  String mcpSessionId = session.mcpSessionId;
                  if (mcpSessionId != null)
                    builder.header("Mcp-Session-Id", mcpSessionId);
                  HttpResponse<String> response = http.send(builder.POST(BodyPublishers.ofString(body)).build(), BodyHandlers.ofString());
                  response.headers().firstValue("Mcp-Session-Id").ifPresent(id -> session.mcpSessionId = id);
                  if (response.statusCode() / 100 != 2) {
                    reset();
                    throw new IllegalStateException("MCP server returned status " + response.statusCode());
                  }
                  if (!expectResult)
                    return null;
                  JsonNode message = parseMessage(response);
                  if (message.has("error")) {
                    String error = message.path("error").path("message").asText();
                    if ("Session is not initialized; send an 'initialize' request first".equals(error)) {
                      session.initialized = false;
                      session.mcpSessionId = null;
                      toolCache = null;
                      throw new SessionNotInitializedException("MCP error: " + error);
                    }
                    throw new IllegalArgumentException("MCP error: " + error);
                  }
                  return message.path("result");
                } catch (IOException | InterruptedException e) {
                  reset();
                  if (e instanceof InterruptedException)
                    Thread.currentThread().interrupt();
                  LOG.error("MCP server unreachable", e);
                  throw new IllegalStateException("MCP server unreachable", e);
                }
              }
        - id: MCPClient.toAllowQuery
          type: MethodDeclaration
          code: |2
              static String toAllowQuery(String additions) {
                if (additions == null)
                  return null;
                List<String> parts = new ArrayList<>();
                for (String line : additions.split("[\\r\\n,]+")) {
                  String part = line.strip();
                  if (!part.isEmpty())
                    parts.add(part);
                }
                return String.join(",", parts);
              }
        - id: MCPClient.listTools
          type: MethodDeclaration
          code: |2
              public ArrayNode listTools() {
                ArrayNode cached = toolCache;
                if (cached != null)
                  return cached;
                synchronized (defaultSession) {
                  if (toolCache != null)
                    return toolCache;
                  JsonNode result = sendRequest(defaultSession, ALL_TOOLS, "tools/list", mapper.createObjectNode());
                  JsonNode tools = result.path("tools");
                  ArrayNode list = tools.isArray() ? (ArrayNode) tools : mapper.createArrayNode();
                  toolCache = list;
                  return list;
                }
              }
        - id: MCPClient.findTool
          type: MethodDeclaration
          code: |2
              public JsonNode findTool(String name) {
                for (JsonNode tool : listTools()) if (name.equals(tool.path("name").asText()))
                  return tool;
                return null;
              }
        - id: MCPClient.close
          type: MethodDeclaration
          code: |2
              public void close() {
                reset();
                callSessions.clear();
              }
```
/answer 7727-11-10 allow
ReasoningToken: 392
Control Request:
```yaml
id: 7727-12-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
    id: MCPClient.send
    old_text: ".header(\"X-MCPC-TOOLS\", tools).header(\"X-MCPC-CONTROL\", \"off\").header(\"X-MCPC-SESSION-ID\", session.id);"
    new_text: |-
      .header("X-MCPC-CONTROL", "off").header("X-MCPC-SESSION-ID", session.id);
            if (tools != null)
              builder.header("X-MCPC-TOOLS", tools);
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
    id: MCPClient.sendRequest_2
    old_text: |2-
            return send(session, tools, request(method, params), true, allow);
          } catch
    new_text: |2-
            return send(session, null, request(method, params), true, allow);
          } catch
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
    id: MCPClient.sendRequest_2
    old_text: |2-
            ensureConnected(session, tools);
            return send(session, tools, request(method, params), true, allow);
          }
    new_text: |2-
            ensureConnected(session, tools);
            return send(session, null, request(method, params), true, allow);
          }
  reason: X-MCPC-TOOLS Header nur beim Initialisieren senden
```
/answer 7727-12-0 allow
Control Request:
```yaml
id: 7727-13-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
    ids:
    - MCPClient.sendRequest_2
  reason: Ergebnis prüfen
```
/answer 7727-13-0 allow
ReasoningToken: 64
Control Request:
```yaml
id: 7727-14-13
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
        nodes:
        - id: MCPClient.sendRequest_2
          type: MethodDeclaration
          code: |2
              private JsonNode sendRequest(Session session, String tools, String method, JsonNode params, String allow) {
                ensureConnected(session, tools);
                try {
                  return send(session, null, request(method, params), true, allow);
                } catch (SessionNotInitializedException e) {
                  // MCPC rejected the request before dispatching it, so it is safe to retry once.
                  ensureConnected(session, tools);
                  return send(session, null, request(method, params), true, allow);
                }
              }
```
/answer 7727-14-13 allow
Control Request:
```yaml
id: 7727-15-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Tests ausführen
```
/answer 7727-15-0 allow
Control Request:
```yaml
id: 7727-16-15
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 99 tests passed
```
/answer 7727-16-15 allow
Result Stats: id=cd8ed2c2-43d7-4f01-adef-bcbdecd7b6bd, total: 17078, in: 12, out: 2533, read: 48346, write: 14533, start: 1798185051929, end: 1798185055860, time: 3875, total: 66741, control: 56, recv: 98
`MCPClient` sendet den Header `X-MCPC-TOOLS` jetzt nur noch beim Initialisieren einer Session. Der Testlauf `runTests` war erfolgreich (99 Tests bestanden). Neue Tests habe ich nicht angelegt.

- **`send(...)`:** Die Methode setzt den Header nur, wenn `tools != null` ist.
- **Initialisierung:** `ensureConnected` übergibt die Tools weiterhin an `initialize` und `notifications/initialized`.
- **`sendRequest`:** Die eigentlichen Requests (`tools/list`, `tools/call`) gehen ohne den Header raus. Das gilt auch für den Retry nach „Session is not initialized“. Dort wird zuerst neu initialisiert, und zwar wieder mit Header.

Pro-Call-Sessions werden über `sessionKey` wiederverwendet. Der Header wird dort nur beim ersten Call aus `toolsHeader(name, sessionTools)` gebildet, also aus dem Tool dieses ersten Calls plus `sessionTools`. Ruft ein späterer Call derselben Session ein Tool auf, das nicht in `sessionTools` steht, ist es dem Server nicht mehr per Header bekannt. Falls `sessionTools` nicht alle Tools der Session enthält, kann der Server so einen Call ablehnen.
