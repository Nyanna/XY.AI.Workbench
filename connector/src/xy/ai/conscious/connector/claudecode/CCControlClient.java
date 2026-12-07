package xy.ai.conscious.connector.claudecode;

import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.function.Consumer;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.connector.mcp.MCPCEndpoint;

public class CCControlClient {
  private final MCPCEndpoint endpoint;
  private final ObjectMapper mapper = JsonUtil.mapper();
  private YamlRenderer yaml = new YamlRenderer();
  private final List<Consumer<ControlApproval>> approvalListeners = new CopyOnWriteArrayList<>();

  public CCControlClient(MCPCEndpoint endpoint) {
    this.endpoint = endpoint;
  }

  /**
   * Listeners are notified of every answer the control endpoint accepted.
   */
  public void addApprovalListener(Consumer<ControlApproval> listener) {
    approvalListeners.add(listener);
  }

  public void removeApprovalListener(Consumer<ControlApproval> listener) {
    approvalListeners.remove(listener);
  }

  public void checkControlEndpoint(CCResponse resp, String sessionId) {
    JsonNode pending = poll(sessionId);
    if (pending.isEmpty())
      return;
    StringBuilder res = new StringBuilder();
    ProtocolParser.appendEvents(resp.events, res);
    JsonNode first = pending.get(0);
    res.append(String.format("%s\n```yaml\n%s\n```\n%s %s allow", IEditorInterface.CONTROL_REQUEST, toYaml(first), AnswerCommand.CMD_ANSWER, first.path("id").asText()));
    resp.resultText = res.toString();
    resp.showStats = false;
  }

  public String toYaml(JsonNode node) {
    return yaml.toYaml(node);
  }

  public JsonNode fromYaml(String text) throws JsonProcessingException {
    return yaml.readTree(text);
  }

  private ArrayNode poll(String sessionId) {
    return post(mapper.createObjectNode(), sessionId);
  }

  public ArrayNode approve(String id) {
    return approve(id, null);
  }

  public ArrayNode approve(String id, String hint) {
    return submit(approvalNode(id, null, null, null, hint == null || hint.isBlank() ? null : hint, false));
  }

  public ArrayNode exec(String id, String hint) {
    return submit(approvalNode(id, null, null, null, hint == null || hint.isBlank() ? null : hint, true));
  }

  public ArrayNode deny(String id, String reason) {
    return submit(approvalNode(id, null, null, reason == null ? "" : reason, null, false));
  }

  /**
   * Unified answer to a pending item. For allow/exec the YAML block preceding the
   * answer (if it carries the same id) is always sent along as {@code arguments}
   * or {@code result}; the server detects whether it differs from the original.
   * A deny ignores the block.
   */
  public ArrayNode answer(String id, AnswerCommand.Action action, String text, String yamlBlock) {
    if (action == AnswerCommand.Action.Deny)
      return deny(id, text);
    JsonNode edited = editedNode(id, yamlBlock);
    JsonNode arguments = edited == null || edited.path("arguments").isMissingNode() || edited.get("arguments").isNull() ? null : edited.get("arguments");
    JsonNode result = edited == null || edited.path("result").isMissingNode() || edited.get("result").isNull() ? null : edited.get("result");
    return submit(approvalNode(id, arguments, result, null, text == null || text.isBlank() ? null : text, action == AnswerCommand.Action.Exec));
  }

  /**
   * Parses the YAML block; returns it only if it is an object whose id equals {@code id}.
   */
  private JsonNode editedNode(String id, String yamlBlock) {
    if (yamlBlock == null || yamlBlock.isBlank())
      return null;
    JsonNode node;
    try {
      node = fromYaml(yamlBlock);
    } catch (Exception e) {
      throw new IllegalArgumentException("YAML Error", e);
    }
    return node != null && node.isObject() && id != null && id.equals(node.path("id").asText(null)) ? node : null;
  }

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

  private ObjectNode approvalNode(String id, JsonNode arguments, JsonNode result, String rejectReason, String hint, boolean exec) {
    ObjectNode approval = mapper.createObjectNode();
    approval.put("id", id);
    if (arguments != null)
      approval.set("arguments", arguments);
    if (result != null)
      approval.set("result", result);
    if (rejectReason != null) {
      approval.put("rejected", true);
      approval.put("reason", rejectReason);
    }
    if (hint != null)
      approval.put("hint", hint);
    if (exec)
      approval.put("exec", true);
    return approval;
  }

  private ArrayNode submit(ObjectNode approval) {
    ObjectNode body = mapper.createObjectNode();
    body.putArray("approvals").add(approval);
    JsonNode root = endpoint.send(body, null);
    if (root != null)
      notifyApproval(approval);
    return pendingOf(root);
  }

  private void notifyApproval(ObjectNode approval) {
    ControlApproval event = new ControlApproval(approval.path("id").asText(null), approval.path("rejected").asBoolean(false), approval.get("arguments"));
    for (Consumer<ControlApproval> listener : approvalListeners) {
      try {
        listener.accept(event);
      } catch (RuntimeException e) {
        LOG.error(e.getMessage(), e);
      }
    }
  }

  private ArrayNode post(ObjectNode body, String sessionId) {
    return pendingOf(endpoint.send(body, sessionId));
  }

  private ArrayNode pendingOf(JsonNode root) {
    JsonNode pending = root == null ? null : root.path("pending");
    return pending != null && pending.isArray() ? (ArrayNode) pending : mapper.createArrayNode();
  }
}
