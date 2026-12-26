package xy.ai.conscious.connector.mcp;

import java.util.UUID;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.commands.CallEditCommand;
import xy.ai.conscious.commands.Command;
import xy.ai.conscious.commands.ExitCommand;
import xy.ai.conscious.commands.ToolCommand;
import xy.ai.conscious.connector.IAIConnector;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.Model.KeyPattern;
import com.fasterxml.jackson.databind.node.TextNode;
import java.util.ArrayList;
import java.util.List;
import xy.ai.conscious.core.IEditorInterface;

public class MCPConnector implements IAIConnector<MCPRequest, MCPResponse> {
  private final MCPClient client;
  private final MCPCEndpoint endpoint;
  private final MCPControlClient control = new MCPControlClient();

  public MCPConnector(MCPClient client, MCPCEndpoint endpoint) {
    this.client = client;
    this.endpoint = endpoint;
  }

  @Override
  public KeyPattern getSupportedKeyPattern() {
    return KeyPattern.Misc;
  }

  @Override
  public MCPRequest createRequest(Prompt prompt, IProgress mon) {
    Command command = prompt.arg.command;
    if (!(command instanceof ExitCommand) && !(command instanceof ToolCommand) && !(command instanceof CallCommand) && !(command instanceof CallEditCommand))
      throw new IllegalArgumentException(String.format("No command detected. [%s]", command == null ? "none" : command.getClass().getSimpleName()));
    return new MCPRequest(UUID.randomUUID().toString(), prompt.config.rawSystemPrompt(), prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);
  }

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
    if (req.command instanceof ToolCommand tc && tc.action() != ToolCommand.Action.SCHEMA) {
      boolean enable = tc.action() == ToolCommand.Action.ENABLE;
      if (mon != null)
        mon.setTaskName("MCP: " + (enable ? "enable" : "disable") + " tools — " + tc.parameter(0));
      String key = sessionKeyOf(req.getPrompt());
      JsonNode enabled = enable ? client.enableTools(key, tc.ids()) : client.disableTools(key, tc.ids());
      return new MCPResponse(req.id, IEditorInterface.LINE_COMMENT + " tools " + (enable ? "enabled" : "disabled") + ": " + String.join(", ", tc.ids()) + "\n" + IEditorInterface.LINE_COMMENT + " active tools: " + toolNames(enabled));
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
      JsonNode yamlCall = control.parseYaml(req.yamlBlock);
      call.validateId(yamlCall.path("id").asText(null));
      return invokeCall(req, yamlCall, mon);
    }
    if (req.command instanceof CallEditCommand) {
      if (req.command.parameter(0) == null || req.command.parameter(0).isBlank())
        throw new IllegalArgumentException("No ```yaml tool call block found");
      return invokeCall(req, control.parseYaml(req.command.parameter(0)), mon);
    }
    throw new UnsupportedOperationException("Unsupported command: " + req.command.prefix());
  }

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

  private static String toolNames(JsonNode result) {
    JsonNode list = result != null && result.isObject() ? result.path("tools") : result;
    if (list == null || !list.isArray())
      return result == null ? "" : result.asText(result.toString());
    List<String> names = new ArrayList<>();
    for (JsonNode n : list) names.add(n.isObject() ? n.path("name").asText() : n.asText());
    return String.join(", ", names);
  }

  /**
   * The session the call belongs to: the prompt that produced it, not the call prompt with its switched model.
   */
  private static String sessionKeyOf(Prompt prompt) {
    if (prompt == null)
      return null;
    Prompt origin = prompt.arg != null ? prompt.arg.origin : null;
    return (origin != null ? origin : prompt).sessionId();
  }

  @Override
  public AIAnswer convertResponse(MCPResponse resp, IProgress mon) {
    AIAnswer answer = new AIAnswer(resp.id);
    answer.answer = resp.resultText;
    answer.showStats = false;
    return answer;
  }
}
