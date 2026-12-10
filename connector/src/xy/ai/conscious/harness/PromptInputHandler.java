package xy.ai.conscious.harness;

import java.util.regex.Matcher;
import java.util.regex.Pattern;
import xy.ai.conscious.api.IActiveEditor;
import xy.ai.conscious.api.IActiveEditor.Selection;
import xy.ai.conscious.api.IExecutor;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.commands.CallEditCommand;
import xy.ai.conscious.commands.Command;
import xy.ai.conscious.commands.CommandRegistry;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.core.InputMode;
import java.util.Arrays;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.commands.PromptCommand;
import java.util.List;

/**
 * Input handling extracted from {@link PromptHandler}: aggregates editor/config
 * inputs, tracks input-size stats and runs command preprocessing (command
 * substitution / detection) needed to build a {@link Prompt}.
 */
public class PromptInputHandler {
  private static final Pattern YAML_BLOCK = Pattern.compile("^```yaml\\R(.*?)^```$", Pattern.MULTILINE | Pattern.DOTALL);
  private final ConfigManager cfg;
  private final IActiveEditor editorListener;

  public PromptInputHandler(ConfigManager cfg, IActiveEditor editorListener) {
    this.cfg = cfg;
    this.editorListener = editorListener;
  }

  public Prompt buildPrompt(IExecutor exec, boolean batch) {
    PromptArguments arg = new PromptArguments();
    exec.syncExec(() -> {
      captureOperatorContext(arg);
      readOperatorInput(arg);
    });
    cfg.promptTriggered();
    return buildPrompt(arg, batch, FrozenConfig.from(cfg), null);
  }
  
  private void captureOperatorContext(PromptArguments arg) {
	    arg.setEditor(editorListener.getLastTextEditor());
	    arg.absoluteFilePath = editorListener.resolveAbsoluteFilePath();
	    arg.project = editorListener.resolveProjectPath();
  }
  
  private void readOperatorInput(PromptArguments arg) {
	    arg.processorEnabled = cfg.isInputEnabled(InputMode.Converter);
	    boolean useSelection = cfg.isInputEnabled(InputMode.Selection);
	    if (!useSelection && !arg.processorEnabled)
	      return;
	    Selection selected = useSelection ? editorListener.getSelection() : editorListener.getFileContent();
	    checkPromptTags(selected);
	    if (useSelection)
	      detectSelection(selected, arg, true);
	    else
	      detectFullFile(selected, arg);
  }

  private static void checkPromptTags(Selection selection) {
    if (selection == null || selection.selection() == null)
      return;
    for (String line : selection.selection()) if (IEditorInterface.containsPromptTag(line))
      throw new IllegalStateException("Prompt accidentally triggered on a line containing a prompt tag");
  }
  
  
  private Prompt buildPrompt(PromptArguments arg, boolean batch, FrozenConfig frozen, Prompt origin) {
    if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
      throw new IllegalArgumentException("Input and System Prompt and Command Empty");
    if (arg.getEditor() == null && !batch)
      throw new IllegalArgumentException("Result editor unset");
    if (arg.command instanceof CallCommand)
      arg.origin = origin != null ? origin : new Prompt(List.of(), batch, frozen.copy(), contextOf(arg));
    return new Prompt(arg.inputs, batch, frozen, arg);
  }

  public Prompt followUp(Prompt origin, Selection sel) {
    PromptArguments arg = contextOf(origin.arg);
    boolean fullFile = isPrompt(sel);
    if (fullFile)
      sel = withPrompt(editorListener.getFileContent(arg.absoluteFilePath), arg.absoluteFilePath);
    checkPromptTags(sel);
    if (fullFile)
      detectFullFile(sel, arg);
    else
      detectSelection(sel, arg, false);
    return buildPrompt(arg, origin.batch, origin.config.copy(), origin);
  }




  /**
   * The session context of the arguments: where the prompt belongs to, without inputs and command.
   */
  private static PromptArguments contextOf(PromptArguments from) {
    PromptArguments arg = new PromptArguments();
    arg.setEditor(from.getEditor());
    arg.absoluteFilePath = from.absoluteFilePath;
    arg.project = from.project;
    arg.processorEnabled = from.processorEnabled;
    arg.sessionUuid = from.sessionUuid;
    return arg;
  }

  private static boolean isPrompt(Selection sel) {
    return sel != null && sel.selection() != null && sel.selection().length == 1 && CommandRegistry.detect(sel.selection()[0]) instanceof PromptCommand;
  }

  /**
   * The file with a trailing /prompt line, as if triggered at the end of the file.
   */
  private static Selection withPrompt(Selection file, String path) {
    if (file == null || file.selection() == null)
      throw new IllegalStateException("File content unavailable: " + path);
    String[] lines = Arrays.copyOf(file.selection(), file.selection().length + 1);
    lines[lines.length - 1] = PromptCommand.CMD_PROMPT;
    return new Selection(lines, null);
  }

  private void detectSelection(Selection sel, PromptArguments arg, boolean useActiveCursor) {
    if (sel == null || sel.selection() == null || sel.selection().length == 0)
      return;
    String[] lines = sel.selection();
    if (lines.length > 1) {
      // selection solely of a YAML block
      String text = String.join(System.lineSeparator(), lines);
      Command blockCmd = CommandRegistry.detect(text);
      if (blockCmd instanceof CallEditCommand) {
        arg.command = blockCmd;
        return;
      }
      arg.inputs.add(IActiveEditor.removeCommentLines(sel));
      // An /answer command starting at the beginning of the block spans the
      // whole selection, allowing a multi-line reason/hint for
      // allow and deny alike.
      if (blockCmd instanceof AnswerCommand ac) {
        arg.command = blockCmd;
        arg.yaml = captureYamlBlock(lines, 0);
        ac.setYaml(arg.yaml);
      } else // multi-line command takes precedence over a trailing command
      if (!detectedCmd(lines[0], lines, 0, arg))
        detectedCmd(lines[lines.length - 1], lines, lines.length - 1, arg);
      return;
    }
    arg.inputs.add(lines[0]);
    // Cursor-only (no real selection): "lines" is just the current line, so a
    // preceding ```yaml block cannot be found within it. Fall back to the full
    // document to locate the block before the cursor line.
    if (detectedCmd(lines[0], lines, 0, arg) && arg.yaml == null && useActiveCursor) {
      Selection full = editorListener.getFileContent();
      if (full != null && full.selection() != null && full.cursorOffset() != null) {
        arg.yaml = captureYamlBlock(full.selection(), full.cursorOffset());
        if (arg.command instanceof AnswerCommand ac)
          ac.setYaml(arg.yaml);
      }
    }
  }

  private void detectFullFile(Selection content, PromptArguments arg) {
    if (content == null || content.selection() == null || content.selection().length == 0)
      return;
    String[] lines = content.selection();
    arg.inputs.add(String.join("\n", lines));
    Integer cursorLine = content.cursorOffset();
    if (cursorLine != null && cursorLine >= 0 && cursorLine < lines.length && detectedCmd(lines[cursorLine], lines, cursorLine, arg))
      return;
    int lastLine = lines.length - 1;
    detectedCmd(lines[lastLine], lines, lastLine, arg);
  }

  private static boolean detectedCmd(String line, String[] lines, int lineIndex, PromptArguments arg) {
    Command cmd = CommandRegistry.detect(line);
    if (cmd == null)
      return false;
    arg.command = cmd;
    arg.yaml = captureYamlBlock(lines, lineIndex);
    if (cmd instanceof AnswerCommand ac)
      ac.setYaml(arg.yaml);
    return true;
  }

  private static String captureYamlBlock(String[] lines, int lineIndex) {
    StringBuilder prefix = new StringBuilder();
    for (int i = 0; i < lineIndex && i < lines.length; i++) prefix.append(lines[i]).append("\n");
    Matcher m = YAML_BLOCK.matcher(prefix);
    String last = null;
    while (m.find()) last = m.group(1);
    return last;
  }

  public record ParsedCommand(Command command, String yaml) {
  }

  /**
   * Detects the command on the last line of the text together with the YAML block preceding it.
   */
  public static ParsedCommand parseTrailingCommand(String text) {
    if (text == null || text.isBlank())
      return null;
    String[] lines = text.stripTrailing().split("\\R");
    int last = lines.length - 1;
    PromptArguments arg = new PromptArguments();
    if (!detectedCmd(lines[last], lines, last, arg))
      return null;
    return new ParsedCommand(arg.command, arg.yaml);
  }
}
