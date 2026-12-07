package xy.ai.conscious.harness;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.JsonNodeFactory;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.connector.mcp.MCPClient;

public class ToolCall {
  public final String id;
  public final String name;
  public final JsonNode arguments;

  public ToolCall(String id, String name, JsonNode arguments) {
    this.id = id;
    this.name = name;
    this.arguments = reasonAsLast(arguments);
  }

  /**
   * The schema lists {@code reason} first for inference; in rendered calls it comes last.
   */
  public static JsonNode reasonAsLast(JsonNode arguments) {
    if (!(arguments instanceof ObjectNode) || !arguments.has(MCPClient.MCPC_REASON_ARGUMENT))
      return arguments;
    ObjectNode ordered = JsonNodeFactory.instance.objectNode();
    ordered.setAll((ObjectNode) arguments);
    JsonNode reason = ordered.remove(MCPClient.MCPC_REASON_ARGUMENT);
    ordered.set(MCPClient.MCPC_REASON_ARGUMENT, reason);
    return ordered;
  }
}
