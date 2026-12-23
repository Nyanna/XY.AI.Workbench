package xy.ai.conscious.commands;

public class CallCommand extends Command {
  public static final String CMD_CALL = "/call";

  public CallCommand() {
    super();
  }

  private CallCommand(String id, String denialMessage) {
    super(id, denialMessage);
  }

  public void validateId(String yamlId) {
    String id = parameter(0);
    if (id == null || id.isBlank() || yamlId == null || yamlId.isBlank())
      return;
    if (!id.strip().equals(yamlId.strip()))
      throw new IllegalArgumentException(String.format("Tool call id mismatch: %s %s does not match yaml block id '%s'", CMD_CALL, id, yamlId));
  }

  public String denialMessage() {
    return parameter(1);
  }

  @Override
  public String prefix() {
    return CallCommand.CMD_CALL;
  }

  @Override
  public boolean matches(String line) {
    return line != null && line.strip().startsWith(prefix());
  }

  @Override
  public CallCommand parse(String line) {
    String[] parts = line.strip().split("\\s+", 4);
    String id = parts.length > 1 ? parts[1] : null;
    String denialMessage = null;
    if (parts.length > 2 && "deny".equalsIgnoreCase(parts[2]))
      denialMessage = parts.length > 3 ? parts[3] : "Tool execution denied";
    return new CallCommand(id, denialMessage);
  }

  @Override
  public ProcessorAction processorAction() {
    return ProcessorAction.REMOVE;
  }
}
