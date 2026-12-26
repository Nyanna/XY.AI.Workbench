package xy.ai.conscious.core;

import java.util.regex.Pattern;
import xy.ai.conscious.api.IExecutor;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.IModelRequest;

public interface IEditorInterface {
  public static final String LINE_COMMENT = "#:";
  public static final String USER = "User:";
  public static final String AGENT = "Agent:";
  public static final String TEXT = "Text:";
  public static final String THINKING = "Thinking:";
  public static final String THINKING_META = "Thinking Meta:";
  public static final String TOOLUSE = "Tool:";
  public static final String TOOLRESULT = "ToolResult:";
  public static final String CONTROL_REQUEST = "Control Request:";
  public static final String AIREQ_PREFIX = "xy.ai.req";
  public static final Pattern PROMPT_TAG_PATTERN = Pattern.compile("\\[" + AIREQ_PREFIX + ":(.*):(.*)\\]", Pattern.CASE_INSENSITIVE);

  /**
   * Creates an empty file for the {@code New_File} output mode and returns its absolute path.
   * Throws if the file cannot be created.
   */
  public default String createTargetFile(IExecutor exec, String originPath) {
    throw new UnsupportedOperationException();
  }

  public void insertTag(IExecutor exec, IModelRequest req, IProgress mon);

  public void replaceTag(AIAnswer ans, IProgress mon);

  public static String getPromptTag(String meta, String id) {
    return String.format("[%s:%s:%s]", IEditorInterface.AIREQ_PREFIX, meta, id);
  }

  public static boolean containsPromptTag(String line) {
    return line != null && IEditorInterface.PROMPT_TAG_PATTERN.matcher(line).find();
  }
}
