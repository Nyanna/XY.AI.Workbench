package xy.ai.conscious.connector.mcp;

import java.util.Collections;
import java.util.List;
import java.util.Objects;
import xy.ai.conscious.commands.Command;
import xy.ai.conscious.model.AbstractModelRequest;

public class MCPRequest extends AbstractModelRequest {
  public final String id;
  public final String systemPrompt;
  public final List<String> tools;
  public final String mcpcIgnoreAdditions;
  public final Command command;
  public final String yamlBlock;

  public MCPRequest(String id, String systemPrompt, List<String> tools, String mcpcIgnoreAdditions, Command command, String yamlBlock) {
    Objects.requireNonNull(command, "Command can't be null");
    this.id = id;
    this.systemPrompt = systemPrompt;
    this.tools = tools != null ? tools : Collections.emptyList();
    this.mcpcIgnoreAdditions = mcpcIgnoreAdditions;
    this.command = command;
    this.yamlBlock = yamlBlock;
  }

  @Override
  public String getID() {
    return id;
  }
}
