package xy.ai.conscious.harness;

import java.util.ArrayList;
import java.util.List;
import xy.ai.conscious.model.ModelMessage;
import com.fasterxml.jackson.databind.JsonNode;
import java.util.UUID;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.JsonNodeFactory;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.connector.mcp.MCPClient;

public class SessionAnswerBuilder {
  private static final String MULTI_CALL = "multi_call";
  private static final JsonNodeFactory JSON = JsonNodeFactory.instance;
  private final StringBuilder out = new StringBuilder();
  private final List<ModelMessage> messages = new ArrayList<>();
  private final List<ToolCall> pendingCalls = new ArrayList<>();
  private String groupId;

  public List<ModelMessage> messages() {
    return messages;
  }

  private SessionAnswerBuilder separate() {
    if (out.length() > 0)
      out.append("\n");
    return this;
  }

  public SessionAnswerBuilder text(String text) {
    if (text == null || text.isBlank())
      return this;
    flushToolCalls();
    messages.add(new ModelMessage(ModelMessage.Kind.Text, text));
    return separate().appendRaw(SessionRenderer.text(text));
  }

  public SessionAnswerBuilder reasoning(List<String> texts, String meta) {
    boolean noText = texts == null || texts.stream().allMatch(t -> t == null || t.isBlank());
    if (noText && (meta == null || meta.isBlank()))
      return this;
    flushToolCalls();
    if (!noText)
      messages.add(new ModelMessage(ModelMessage.Kind.Reasoning, String.join("\n\n", texts.stream().filter(t -> t != null && !t.isBlank()).toList())));
    return separate().appendRaw(SessionRenderer.reasoning(texts, meta));
  }

  public SessionAnswerBuilder toolCall(String id, String name, JsonNode arguments) {
    pendingCalls.add(new ToolCall(id, name, arguments));
    if (pendingCalls.size() == 2)
      groupId = "call_" + UUID.randomUUID();
    return this;
  }

  public SessionAnswerBuilder toolResult(String id, String content) {
    return toolResult(new ToolResult(id, content));
  }

  /**
   * Renders the result in the format it was read in.
   */
  public SessionAnswerBuilder toolResult(ToolResult result) {
    flushToolCalls();
    return separate().appendRaw(SessionRenderer.toolResult(result));
  }

  private void flushToolCalls() {
    if (pendingCalls.isEmpty())
      return;
    separate().appendRaw(renderPendingCalls());
    pendingCalls.clear();
    groupId = null;
  }

  private String renderPendingCalls() {
    if (pendingCalls.size() == 1)
      return SessionRenderer.toolCall(pendingCalls.get(0));
    ObjectNode group = JSON.objectNode();
    ArrayNode calls = JSON.arrayNode();
    String id = groupId;
    boolean hasNativeGroup = false;
    for (ToolCall call : pendingCalls) {
      if (MULTI_CALL.equals(call.name) && call.arguments instanceof ObjectNode nativeArgs && nativeArgs.get("calls") instanceof ArrayNode subcalls) {
        if (!hasNativeGroup) {
          group.setAll(nativeArgs);
          JsonNode nativeId = nativeArgs.path("id");
          if (call.id != null && !call.id.isBlank())
            id = call.id;
          else if (nativeId.isTextual() && !nativeId.textValue().isBlank())
            id = nativeId.textValue();
          hasNativeGroup = true;
        }
        calls.addAll(subcalls);
        continue;
      }
      ObjectNode item = calls.addObject();
      if (call.id != null && !call.id.isBlank())
        item.put("id", call.id);
      item.put("tool", call.name);
      JsonNode arguments = call.arguments;
      JsonNode reason = null;
      if (arguments instanceof ObjectNode original) {
        ObjectNode copy = JSON.objectNode().setAll(original);
        reason = copy.remove(MCPClient.MCPC_REASON_ARGUMENT);
        arguments = copy;
      } else if (arguments == null || arguments.isNull() || arguments.isMissingNode())
        arguments = JSON.objectNode();
      if (reason == null)
        item.put(MCPClient.MCPC_REASON_ARGUMENT, "");
      else
        item.set(MCPClient.MCPC_REASON_ARGUMENT, reason);
      item.set("arguments", arguments);
    }
    group.put("id", id);
    if (!hasNativeGroup)
      group.put(MCPClient.MCPC_REASON_ARGUMENT, "Execute the " + calls.size() + " tool calls requested together by the model.");
    group.set("calls", calls);
    return SessionRenderer.toolCall(new ToolCall(id, MULTI_CALL, group));
  }

  private SessionAnswerBuilder appendRaw(String text) {
    out.append(text);
    return this;
  }

  public boolean isEmpty() {
    return out.length() == 0 && pendingCalls.isEmpty();
  }

  @Override
  public String toString() {
    if (pendingCalls.isEmpty())
      return out.toString();
    String tail = renderPendingCalls();
    return out.length() == 0 ? tail : out + "\n" + tail;
  }
}
