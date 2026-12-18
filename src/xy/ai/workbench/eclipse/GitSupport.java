package xy.ai.workbench.eclipse;

import xy.ai.conscious.api.IExecutor;
import xy.ai.conscious.api.ext.IGitSupport;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.commands.Command;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.model.IModelRequest;
import xy.ai.workbench.view.diff.DiffPanel;
import xy.ai.workbench.view.diff.OpSnapshotter;
import xy.ai.workbench.view.diff.SnapshotResult;

public class GitSupport implements IGitSupport {

  public void triggerSnapshotIfNeeded(IExecutor exec, IModelRequest req) {
    DiffPanel panel = DiffPanel.getEnabledInstance();
    if (panel == null)
      return;
    Prompt prompt = req.getPrompt();
    Command cmd = prompt.arg.command;
    String opId = extractYamlId(prompt.arg.yaml);
    boolean revertToolResultDeny = cmd instanceof AnswerCommand ac && ac.action() == AnswerCommand.Action.Deny && ac.blockType() == AnswerCommand.BlockType.Result;
    exec.schedule("Workbench-Snapshot", mon -> {
      if (panel != DiffPanel.getEnabledInstance())
        return;
      OpSnapshotter snap = new OpSnapshotter(prompt.arg.project.toFile());
      SnapshotResult result = revertToolResultDeny ? snap.revertLast(opId) : snap.snapshot(opId);
      if (result != null)
        exec.asyncExec(() -> panel.onSnapshot(result, snap.getRepository()));
    });
  }

  /**
   * Extracts the top-level "id:" field from a captured tool-call/result YAML block.
   */
  private String extractYamlId(String yaml) {
    if (yaml == null)
      return null;
    var m = java.util.regex.Pattern.compile("(?m)^id:\\s*[\"']?([^\"'\\r\\n]+?)[\"']?\\s*$").matcher(yaml);
    return m.find() ? m.group(1).strip() : null;
  }
}
