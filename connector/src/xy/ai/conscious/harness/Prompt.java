package xy.ai.conscious.harness;

import java.util.List;
import xy.ai.conscious.core.OutputMode;
import xy.ai.conscious.tools.Hash;

/**
 * Immutable, frozen prompt: semantically separated Inputs / Batch / Config /
 * Arguments, plus the activation state for the SessionProcessor.
 */
public class Prompt {
  public final List<String> inputs;
  public final boolean batch;
  public final FrozenConfig config;
  public final PromptArguments arg;
  private String sessionId;

  public Prompt(List<String> inputs, boolean batch, FrozenConfig config, PromptArguments arg) {
    if (config == null)
      throw new IllegalArgumentException("config must not be null");
    if (arg.absoluteFilePath == null || arg.absoluteFilePath.isBlank())
      throw new IllegalArgumentException("absoluteFilePath must not be blank");
    if (arg.project == null)
      throw new IllegalArgumentException("projectPath must not be null");
    this.inputs = inputs != null ? List.copyOf(inputs) : List.of();
    this.batch = batch;
    this.config = config;
    this.arg = arg;
  }

  public String sessionId() {
    if (sessionId == null)
      sessionId = sessionIdForPath(arg.absoluteFilePath);
    return sessionId;
  }

  /**
   * Applies the session ID formula to another path without changing this prompt's identity.
   */
  public String sessionIdForPath(String absoluteFilePath) {
    String input = absoluteFilePath + "|" + batch + "|" + config.getHash();
    return Hash.hash(input);
  }

  /**
   * Returns a copy bound to another file and output mode; the session id is derived from the new path.
   */
  public Prompt withTarget(String absoluteFilePath, OutputMode mode) {
    PromptArguments copy = arg.copy();
    copy.absoluteFilePath = absoluteFilePath;
    copy.setEditor(null);
    return new Prompt(inputs, batch, config.withOutputMode(mode), copy);
  }
}
