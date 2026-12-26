package xy.ai.conscious.harness;

import java.lang.ref.WeakReference;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import xy.ai.conscious.commands.Command;

public class PromptArguments {
  public List<String> inputs = new ArrayList<>();
  public String absoluteFilePath;
  public Path project;
  public Command command;
  public String yaml;
  // Editor active when the prompt was built; used as a hint for tag replacement.
  private WeakReference<Object> editor;
  public boolean processorEnabled;
  // follow-ups, so they stay bound to their own session regardless of the (global) UI selection.
  public volatile String sessionUuid;
  // Session prompt a /call sub-session was started from; links its result back to the session.
  public Prompt origin;

  public void setEditor(Object editor) {
    this.editor = editor != null ? new WeakReference<>(editor) : null;
  }

  public Object getEditor() {
    return editor != null ? editor.get() : null;
  }

  public PromptArguments copy() {
    PromptArguments c = new PromptArguments();
    c.inputs = new ArrayList<>(inputs);
    c.absoluteFilePath = absoluteFilePath;
    c.project = project;
    c.command = command;
    c.yaml = yaml;
    c.setEditor(getEditor());
    c.processorEnabled = processorEnabled;
    c.sessionUuid = sessionUuid;
    c.origin = origin;
    return c;
  }
}
