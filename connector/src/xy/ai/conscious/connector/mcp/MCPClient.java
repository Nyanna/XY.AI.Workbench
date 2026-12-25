package xy.ai.conscious.connector.mcp;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse;
import java.net.http.HttpResponse.BodyHandlers;
import java.time.Duration;
import java.nio.charset.StandardCharsets;
import java.util.Collection;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.atomic.AtomicLong;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.fasterxml.jackson.databind.node.TextNode;
import xy.ai.conscious.connector.claudecode.JsonUtil;
import xy.ai.conscious.connector.claudecode.YamlRenderer;
import xy.ai.conscious.core.LOG;
import java.net.URLEncoder;
import java.util.ArrayList;

public class MCPClient {
  public static final String MCPC_REASON_ARGUMENT = "reason";
  private static final String SERVER_URL = "http://localhost:9093/mcp";
  private static final String PROTOCOL_VERSION = "2025-06-18";
  private static final Duration TIMEOUT = Duration.ofSeconds(600);
  private static final String ALL_TOOLS = "all";
  private static final String NO_TOOLS = "None";

  /**
   * Server-side session as seen by the client; guarded by its own monitor while in use.
   */
  private static final class Session {
    final String id;
    volatile boolean initialized;
    volatile String mcpSessionId;

    Session(String id) {
      this.id = id;
    }
  }

  private static final class SessionNotInitializedException extends IllegalArgumentException {
    private static final long serialVersionUID = 1L;

    SessionNotInitializedException(String message) {
      super(message);
    }
  }
  private final ObjectMapper mapper = JsonUtil.mapper();
  private final YamlRenderer yaml = new YamlRenderer();
  private final HttpClient http = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build();
  /**
   * Tool discovery and calls outside of a document session; always exposes all tools.
   */
  private final Session defaultSession = new Session(UUID.randomUUID().toString());
  /**
   * One server session per document session key, restricted to that session's tools.
   */
  private final ConcurrentMap<String, Session> callSessions = new ConcurrentHashMap<>();
  private final List<IConnectObserver> connectObservers = new CopyOnWriteArrayList<>();
  private volatile boolean connectNotified;
  private volatile ArrayNode toolCache;
  private final AtomicLong nextId = new AtomicLong(1);

  public interface IConnectObserver {

    void onConnect(MCPClient client);
  }

  public void addConnectObserver(IConnectObserver observer) {
    connectObservers.add(observer);
  }

  public JsonNode findTool(String name) {
    for (JsonNode tool : listTools()) if (name.equals(tool.path("name").asText()))
      return tool;
    return null;
  }

  public ArrayNode listTools() {
    ArrayNode cached = toolCache;
    if (cached != null)
      return cached;
    synchronized (defaultSession) {
      if (toolCache != null)
        return toolCache;
      JsonNode result = sendRequest(defaultSession, ALL_TOOLS, "tools/list", mapper.createObjectNode(), null);
      JsonNode tools = result.path("tools");
      ArrayNode list = tools.isArray() ? (ArrayNode) tools : mapper.createArrayNode();
      toolCache = list;
      return list;
    }
  }

  /**
   * Enables the given tool ids in the session of {@code sessionKey} and returns the resulting enabled tool names.
   */
  public JsonNode enableTools(String sessionKey, Collection<String> ids) {
    return changeTools("tools/enable", sessionKey, ids);
  }

  /**
   * Disables the given tool ids in the session of {@code sessionKey} and returns the resulting enabled tool names.
   */
  public JsonNode disableTools(String sessionKey, Collection<String> ids) {
    return changeTools("tools/disable", sessionKey, ids);
  }

  private JsonNode changeTools(String method, String sessionKey, Collection<String> ids) {
    if (sessionKey == null)
      throw new IllegalArgumentException("No session key given");
    Set<String> names = new LinkedHashSet<>();
    if (ids != null)
      for (String id : ids) if (id != null && !id.isBlank())
        names.add(id.strip());
    if (names.isEmpty())
      throw new IllegalArgumentException("No tool ids given");
    Session session = callSessions.computeIfAbsent(sessionKey, k -> new Session(toSessionUuid(k)));
    synchronized (session) {
      ObjectNode params = mapper.createObjectNode();
      params.put("ids", String.join(",", names));
      return sendRequest(session, NO_TOOLS, method, params, null);
    }
  }

  /**
   * Renders a model-issued tool call as a fenced ```yaml block, in the same shape
   * used for MCPC tool call round-trips ({@code tool}/{@code arguments}).
   */
  public String renderToolCall(String name, JsonNode arguments) {
    ObjectNode call = mapper.createObjectNode();
    call.put("tool", name);
    ObjectNode args = arguments != null && arguments.isObject() ? ((ObjectNode) arguments).deepCopy() : mapper.createObjectNode();
    args.remove(MCPC_REASON_ARGUMENT);
    call.set("arguments", args);
    return yaml.toYamlBlock(call);
  }

  public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId) {
    return callTool(name, arguments, toolCallId, null, null);
  }

  public JsonNode callTool(String name, JsonNode arguments, JsonNode toolCallId, String sessionKey, Collection<String> sessionTools) {
    return callTool(name, arguments, toolCallId, sessionKey, sessionTools, null);
  }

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

  private static String toolsHeader(String name, Collection<String> sessionTools) {
    Set<String> tools = new LinkedHashSet<>();
    if (sessionTools != null)
      for (String tool : sessionTools) if (tool != null && !tool.isBlank())
        tools.add(tool.strip());
    tools.add(name);
    return String.join(",", tools);
  }

  // The server only accepts UUIDs as session ids; derive a stable one per key.
  private static String toSessionUuid(String key) {
    return UUID.nameUUIDFromBytes(("mcp-call|" + key).getBytes(StandardCharsets.UTF_8)).toString();
  }

  private JsonNode unwrapPayload(JsonNode result) {
    JsonNode structured = result.path("structuredContent");
    if (structured.isObject())
      return structured;
    JsonNode content = result.path("content");
    if (content.isArray()) {
      ObjectNode wrapped = mapper.createObjectNode();
      wrapped.set("content", content);
      return wrapped;
    }
    return result;
  }

  private JsonNode withId(JsonNode payload, JsonNode id) {
    ObjectNode out = mapper.createObjectNode();
    out.set("id", id);
    if (payload.isObject())
      out.setAll((ObjectNode) payload);
    else
      out.set("value", payload);
    return out;
  }

  private String extractErrorText(JsonNode result) {
    JsonNode content = result.path("content");
    if (!content.isArray())
      return result.toString();
    StringBuilder sb = new StringBuilder();
    for (JsonNode c : content) {
      if (sb.length() > 0)
        sb.append("\n");
      sb.append(c.path("text").asText(""));
    }
    return sb.toString();
  }

  public void close() {
    reset();
    callSessions.clear();
  }

  /**
   * Forces a new handshake on every session; also used after any transport error.
   */
  private void reset() {
    defaultSession.initialized = false;
    callSessions.values().forEach(s -> s.initialized = false);
    toolCache = null;
  }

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

  private void notifyConnected() {
    for (IConnectObserver observer : connectObservers) observer.onConnect(this);
  }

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

  private JsonNode send(Session session, String tools, ObjectNode rpc, boolean expectResult, String allow) {
    try {
      String body = mapper.writeValueAsString(rpc);
      String url = SERVER_URL;
      String allowParam = toAllowQuery(allow);
      if (allowParam != null)
        url += "?allow=" + URLEncoder.encode(allowParam, StandardCharsets.UTF_8);
      HttpRequest.Builder builder = HttpRequest.newBuilder().uri(URI.create(url)).timeout(TIMEOUT).header("Content-Type", "application/json").header("Accept", "application/json, text/event-stream").header("X-MCPC-CONTROL", "off").header("X-MCPC-SESSION-ID", session.id);
      if (tools != null)
        builder.header("X-MCPC-TOOLS", tools);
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

  private JsonNode parseMessage(HttpResponse<String> response) throws JsonProcessingException {
    String contentType = response.headers().firstValue("Content-Type").orElse("");
    String body = response.body();
    if (!contentType.contains("text/event-stream"))
      return JsonUtil.readTree(body);
    // SSE: reassemble data: payloads and keep the frame carrying result/error.
    JsonNode found = null;
    StringBuilder data = new StringBuilder();
    for (String raw : body.split("\n")) {
      String line = raw.strip();
      if (line.startsWith("data:")) {
        if (data.length() > 0)
          data.append("\n");
        data.append(line.substring(5).strip());
      } else if (line.isEmpty() && data.length() > 0) {
        found = pickResponse(data.toString(), found);
        data.setLength(0);
      }
    }
    if (data.length() > 0)
      found = pickResponse(data.toString(), found);
    if (found == null)
      throw new IllegalStateException("No JSON-RPC response in SSE stream");
    return found;
  }

  private JsonNode pickResponse(String json, JsonNode current) {
    try {
      JsonNode node = mapper.readTree(json);
      if (node != null && (node.has("result") || node.has("error")))
        return node;
    } catch (JsonProcessingException e) {
      LOG.error("Ignoring malformed SSE frame", e);
    }
    return current;
  }

  private ObjectNode request(String method, JsonNode params) {
    ObjectNode rpc = mapper.createObjectNode();
    rpc.put("jsonrpc", "2.0");
    rpc.put("id", nextId.getAndIncrement());
    rpc.put("method", method);
    if (params != null)
      rpc.set("params", params);
    return rpc;
  }

  private ObjectNode notification(String method) {
    ObjectNode rpc = mapper.createObjectNode();
    rpc.put("jsonrpc", "2.0");
    rpc.put("method", method);
    return rpc;
  }
}
