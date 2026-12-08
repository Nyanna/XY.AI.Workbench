package xy.ai.workbench.view;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.function.Consumer;

import xy.ai.conscious.api.IActiveEditor;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.workbench.ActiveEditorListener;
import java.util.EnumSet;
import java.util.Set;

import org.eclipse.jface.text.BadLocationException;
import org.eclipse.swt.widgets.Display;

public class InputStats {
  private static final int DEBOUNCE_MS = 500;
  private int[] inputStats = new int[InputMode.values().length];
  private List<Consumer<int[]>> inputStatObs = new ArrayList<>();
  private final ConfigManager cfg;
  private final IActiveEditor editorListener;
  private final Set<InputMode> pendingModes = EnumSet.noneOf(InputMode.class);
  private final Runnable flushPending = this::flushPendingInputStats;

  public InputStats(ConfigManager cfg, ActiveEditorListener editorListener) {
    this.cfg = cfg;
    this.editorListener = editorListener;
    editorListener.addInputObserver(this::scheduleInputStat);
    cfg.addInputModeObs(this::scheduleInputStat);
    cfg.addEnabledToolsObs(t -> scheduleInputStat(InputMode.Tools), false);
  }

  public void initializeInputs() {
    for (var mode : InputMode.values()) updateInputStat(mode);
    notifyObservers();
  }

  public void addInputStatObs(Consumer<int[]> obs, boolean initialize) {
    inputStatObs.add(obs);
    if (initialize)
      obs.accept(inputStats);
  }

  private String getInput(InputMode mode) throws BadLocationException{
    switch(mode) {
      case SystemPrompt:
        StringBuffer systemPrompt = new StringBuffer();
        Arrays.stream(cfg.getSystemPrompt()).filter(e -> !e.startsWith("#")).forEach(e -> systemPrompt.append("* ").append(e).append(".\n"));
        String freeText = cfg.getFreeText();
        if (freeText != null && !freeText.isBlank())
          systemPrompt.append(".\n").append(cfg.getFreeText()).append(".\n");
        String prompttext = systemPrompt.toString();
        return prompttext.length() > 0 && !prompttext.isBlank() ? prompttext : null;
      case Selection:
        return IActiveEditor.removeCommentLines(editorListener.getSelection());
      case Converter:
        return IActiveEditor.removeCommentLines(editorListener.getFileContent());
      case Tools:
        throw new UnsupportedOperationException();
    }
    return null;
  }

  private void updateInputStat(InputMode mode) {
    if (mode == InputMode.Tools) {
      String[] tools = cfg.getEnabledTools();
      inputStats[mode.ordinal()] = tools != null ? tools.length : 0;
    } else
		try {
			String input = getInput(mode);
			inputStats[mode.ordinal()] = input != null ? input.length() : -1;
		} catch (BadLocationException e) {
			// ignore
		}
  }

  private void notifyObservers() {
    inputStatObs.forEach(c -> c.accept(inputStats));
  }

  private void scheduleInputStat(InputMode mode) {
    synchronized (pendingModes) {
      pendingModes.add(mode);
    }
    var display = Display.getDefault();
    if (display.isDisposed())
      return;
    display.timerExec(-1, flushPending);
    display.timerExec(DEBOUNCE_MS, flushPending);
  }

  private void flushPendingInputStats() {
    var modes = EnumSet.noneOf(InputMode.class);
    synchronized (pendingModes) {
      modes.addAll(pendingModes);
      pendingModes.clear();
    }
    if (modes.isEmpty())
      return;
    modes.forEach(this::updateInputStat);
    notifyObservers();
  }
}
