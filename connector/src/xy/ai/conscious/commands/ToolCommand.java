package xy.ai.conscious.commands;

import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class ToolCommand extends Command {
  public static final String CMD_TOOL = "/tool";

  public enum Action {

    SCHEMA, ENABLE, DISABLE
  }
  private static final Pattern CHANGE = Pattern.compile("(?i)(enable|disable)\\s+(\\S.*)");
  private final Action action;

  public ToolCommand() {
    this("");
  }

  public ToolCommand(String toolId) {
    this(Action.SCHEMA, toolId);
  }

  public ToolCommand(Action action, String argument) {
    super(argument);
    this.action = action;
  }

  public Action action() {
    return action;
  }

  /**
   * Comma separated tool ids of an enable/disable command.
   */
  public List<String> ids() {
    String arg = parameter(0);
    if (arg == null)
      return List.of();
    return Arrays.stream(arg.split("[,\\s]+")).filter(s -> !s.isBlank()).toList();
  }

  @Override
  public String prefix() {
    return ToolCommand.CMD_TOOL;
  }

  @Override
  public boolean matches(String line) {
    if (line == null)
      return false;
    String stripped = line.strip();
    return stripped.matches("(?i)" + prefix() + "\\s+\\S+") || stripped.matches("(?i)" + prefix() + "\\s+(enable|disable)\\s+\\S.*");
  }

  @Override
  public Command parse(String line) {
    String arg = line.strip().split("\\s+", 2)[1].strip();
    Matcher m = CHANGE.matcher(arg);
    if (m.matches())
      return new ToolCommand(Action.valueOf(m.group(1).toUpperCase(Locale.ROOT)), m.group(2).strip());
    return new ToolCommand(arg);
  }

  @Override
  public ProcessorAction processorAction() {
    return ProcessorAction.REMOVE;
  }
}
