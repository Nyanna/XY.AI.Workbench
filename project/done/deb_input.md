`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java` benötigt ein debounce für `updateInputStat`. Es soll nur 500 ms nach der letzen Änderung aktualisiert werden und auch nicht öfter als alle 500ms.
SystemInit:  id=91fb867d-ef33-451e-870a-0c818c4a16aa, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: bb16-42-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
  reason: Outline InputStats.java to find updateInputStat and the class structure
```
/answer bb16-42-0 allow
Control Request:
```yaml
id: bb16-43-42
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: nw2nx4|SOBqvd
          excert: import java.util.ArrayList;
        - id: InputStats
          excert: "public class InputStats {"
          children:
          - id: InputStats.OC1VBT|Kd3ZJN
            excert: "private int[] inputStats = new int[InputMode.values().length];"
          - id: InputStats.InputStats
            excert: "public InputStats(ConfigManager cfg, ActiveEditorListener editorListener)"
          - id: InputStats.initializeInputs
            excert: public void initializeInputs()
          - id: InputStats.addInputStatObs
            excert: "public void addInputStatObs(Consumer<int[]> obs, boolean initialize)"
          - id: InputStats.getInput
            excert: private String getInput(InputMode mode)
          - id: InputStats.updateInputStat
            excert: private void updateInputStat(InputMode mode)
```
/answer bb16-43-42 allow
Control Request:
```yaml
id: bb16-44-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    ids:
    - InputStats
  reason: Read full class source
```
/answer bb16-44-0 allow
Control Request:
```yaml
id: bb16-45-44
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: InputStats
          type: ClassOrInterfaceDeclaration
          excert: "public class InputStats {"
          children:
          - id: InputStats.OC1VBT|Kd3ZJN
            type: StatementGroup
            code: "\tprivate int[] inputStats = new int[InputMode.values().length];\n\tprivate List<Consumer<int[]>> inputStatObs = new ArrayList<>();\n\tprivate final ConfigManager cfg;\n\tprivate final IActiveEditor editorListener;\n"
          - id: InputStats.InputStats
            type: ConstructorDeclaration
            code: "\tpublic InputStats(ConfigManager cfg, ActiveEditorListener editorListener) {\n\t\tthis.cfg = cfg;\n\t\tthis.editorListener = editorListener;\n\t\teditorListener.addInputObserver(i -> updateInputStat(i));\n\t\tcfg.addInputModeObs(i -> updateInputStat(i));\n\t\tcfg.addEnabledToolsObs(t -> updateInputStat(InputMode.Tools), false);\n\t}\n"
          - id: InputStats.initializeInputs
            type: MethodDeclaration
            code: "\tpublic void initializeInputs() {\n\t\tfor (var mode : InputMode.values())\n\t\t\tupdateInputStat(mode);\n\t}\n"
          - id: InputStats.addInputStatObs
            type: MethodDeclaration
            code: "\tpublic void addInputStatObs(Consumer<int[]> obs, boolean initialize) {\n\t\tinputStatObs.add(obs);\n\t\tif (initialize)\n\t\t\tobs.accept(inputStats);\n\t}\n"
          - id: InputStats.getInput
            type: MethodDeclaration
            code: "\tprivate String getInput(InputMode mode) {\n\t\tswitch (mode) {\n\t\tcase SystemPrompt:\n\t\t\tStringBuffer systemPrompt = new StringBuffer();\n\t\t\tArrays.stream(cfg.getSystemPrompt()).filter(e -> !e.startsWith(\"#\"))\n\t\t\t\t\t.forEach(e -> systemPrompt.append(\"* \").append(e).append(\".\\n\"));\n\t\t\tString freeText = cfg.getFreeText();\n\t\t\tif (freeText != null && !freeText.isBlank())\n\t\t\t\tsystemPrompt.append(\".\\n\").append(cfg.getFreeText()).append(\".\\n\");\n\t\t\tString prompttext = systemPrompt.toString();\n\t\t\treturn prompttext.length() > 0 && !prompttext.isBlank() ? prompttext : null;\n\t\tcase Selection:\n\t\t\treturn IActiveEditor.removeCommentLines(editorListener.getSelection());\n\t\tcase Converter:\n\t\t\treturn IActiveEditor.removeCommentLines(editorListener.getFileContent());\n\t\tcase Tools:\n\t\t\tthrow new UnsupportedOperationException();\n\t\t}\n\t\treturn null;\n\t}\n"
          - id: InputStats.updateInputStat
            type: MethodDeclaration
            code: "\tprivate void updateInputStat(InputMode mode) {\n\t\tif (mode == InputMode.Tools) {\n\t\t\tString[] tools = cfg.getEnabledTools();\n\t\t\tinputStats[mode.ordinal()] = tools != null ? tools.length : 0;\n\t\t} else {\n\t\t\tString input = getInput(mode);\n\t\t\tinputStats[mode.ordinal()] = input != null ? input.length() : -1;\n\t\t}\n\t\tinputStatObs.forEach(c -> c.accept(inputStats));\n\t}\n"
```
/answer bb16-45-44 allow
ReasoningToken: 64
Control Request:
```yaml
id: bb16-46-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    node_type: ImportDeclaration|package|Import
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: new InputStats\(|addInputStatObs|asyncExec|ScheduledExecutor
    file_include_mask:
    - '*.java'
    limit: 20
  reason: See imports of InputStats and how observers/UI threading are used
```
/answer bb16-46-0 allow
Control Request:
```yaml
id: bb16-47-46
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/EditorInterface.java
          notice: 1 additional matches hidden
          matches:
          - "exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));"
        - path: xy/ai/workbench/eclipse/EclipseExecutor.java
          notice: 1 additional matches hidden
          matches:
          - "public void asyncExec(Runnable run) {"
        - path: xy/ai/workbench/eclipse/GitSupport.java
          matches:
          - "exec.asyncExec(() -> DiffPanel.INSTANCE.onSnapshot(result, snap.getRepository()));"
        - path: xy/ai/workbench/editor/AISessionEditor.java
          notice: 1 additional matches hidden
          matches:
          - "Display.getDefault().asyncExec(() -> {"
        - path: xy/ai/workbench/editor/AITextEditor.java
          matches:
          - Display.getDefault().asyncExec(() -> outlinePage.selectNodeForOffset(offset));
        - path: xy/ai/workbench/editor/EditorChangeListener.java
          notice: 4 additional matches hidden
          matches:
          - "Display.getDefault().asyncExec(() -> {"
        - path: xy/ai/workbench/editor/EditorManager.java
          matches:
          - "viewer.getTextWidget().getDisplay().asyncExec(() -> {"
        - path: xy/ai/workbench/editor/outline/MarkdownOutlinePage.java
          matches:
          - "Display.getDefault().asyncExec(() -> {"
        - path: xy/ai/workbench/handlers/AbstractNewFileWizard.java
          matches:
          - getShell().getDisplay().asyncExec(() -> getShell().close());
        - path: xy/ai/workbench/layout/FixedWidthPanelAddon.java
          matches:
          - "uiSync.asyncExec(() -> {"
        - path: xy/ai/workbench/view/AIBatchView.java
          notice: 2 additional matches hidden
          matches:
          - exec.asyncExec(() -> batchViewer.setInput(batchContent));
        - path: xy/ai/workbench/view/AISessionView.java
          matches:
          - "inputStats = new InputStats(cfg, act.editorListener);"
        - path: xy/ai/workbench/view/ActionManager.java
          matches:
          - Display.getDefault().asyncExec(display);
        - path: xy/ai/workbench/view/ClaudeCodeSessionView.java
          matches:
          - display.asyncExec(this::scheduleDebouncedRefresh);
        - path: xy/ai/workbench/view/InputStats.java
          matches:
          - "public void addInputStatObs(Consumer<int[]> obs, boolean initialize) {"
        - path: xy/ai/workbench/view/MultiSelectTable.java
          matches:
          - "table.getDisplay().asyncExec(() -> {"
        - path: xy/ai/workbench/view/approver/AutoApprovePanel.java
          notice: 2 additional matches hidden
          matches:
          - "menu.addListener(SWT.Hide, e -> display.asyncExec(menu::dispose));"
        - path: xy/ai/workbench/view/explorer/MarkdownExplorerView.java
          notice: 1 additional matches hidden
          matches:
          - Display.getDefault().asyncExec(this::refreshViewer);
        - path: xy/ai/workbench/view/session/InputsTable.java
          matches:
          - "stats.addInputStatObs(is -> {"
        - path: xy/ai/workbench/view/session/UsageLogSection.java
          matches:
          - "exec.asyncExec(() -> {"
        warnings:
        - "Limit of 20 matches reached (total 32); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: nw2nx4|SOBqvd
          type: ImportGroup
          code: |
            import java.util.ArrayList;
            import java.util.Arrays;
            import java.util.List;
            import java.util.function.Consumer;

            import xy.ai.conscious.api.IActiveEditor;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.InputMode;
            import xy.ai.workbench.ActiveEditorListener;
```
/answer bb16-47-46 allow
ReasoningToken: 47
Control Request:
```yaml
id: bb16-48-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view
    pattern: scheduleDebouncedRefresh|timerExec|DEBOUNCE
    file_include_mask:
    - ClaudeCodeSessionView.java
    limit: 15
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session
    pattern: addInputStatObs
    file_include_mask:
    - InputsTable.java
    intent: retrieve_context
  reason: Check existing debounce convention and whether observers touch UI
```
/answer bb16-48-0 allow
Control Request:
```yaml
id: bb16-49-48
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view
        matches:
        - path: ClaudeCodeSessionView.java
          matches:
          - private static final int REFRESH_DEBOUNCE_MS = 500;
          - scheduleDebouncedRefresh();
          - "Display.getCurrent().timerExec(TTL_REFRESH_INTERVAL_MS, this);"
          - "Display.getDefault().timerExec(TTL_REFRESH_INTERVAL_MS, ttlRefreshRunnable);"
          - "Display.getDefault().timerExec(-1, ttlRefreshRunnable);"
          - display.asyncExec(this::scheduleDebouncedRefresh);
          - "private void scheduleDebouncedRefresh() {"
          - "int delay = (int) Math.max(0, REFRESH_DEBOUNCE_MS - elapsed);"
          - "Display.getCurrent().timerExec(delay, () -> {"
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session
        matches:
        - path: InputsTable.java
          nodes:
          - id: InputsTable.create
            matches:
            - "stats.addInputStatObs(is -> {"
```
/answer bb16-49-48 allow
ReasoningToken: 771
Control Request:
```yaml
id: bb16-4a-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.InputStats
    old_text: "editorListener.addInputObserver(i -> updateInputStat(i));\n\t\tcfg.addInputModeObs(i -> updateInputStat(i));\n\t\tcfg.addEnabledToolsObs(t -> updateInputStat(InputMode.Tools), false);"
    new_text: "editorListener.addInputObserver(this::scheduleInputStat);\n\t\tcfg.addInputModeObs(this::scheduleInputStat);\n\t\tcfg.addEnabledToolsObs(t -> scheduleInputStat(InputMode.Tools), false);"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.initializeInputs
    old_text: "\t\tfor (var mode : InputMode.values())\n\t\t\tupdateInputStat(mode);"
    new_text: "\t\tfor (var mode : InputMode.values())\n\t\t\tupdateInputStat(mode);\n\t\tnotifyObservers();"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.updateInputStat
    old_text: "\t\t\tinputStats[mode.ordinal()] = input != null ? input.length() : -1;\n\t\t}\n\t\tinputStatObs.forEach(c -> c.accept(inputStats));\n\t}"
    new_text: "\t\t\tinputStats[mode.ordinal()] = input != null ? input.length() : -1;\n\t\t}\n\t}\n\n\tprivate void notifyObservers() {\n\t\tinputStatObs.forEach(c -> c.accept(inputStats));\n\t}\n\n\tprivate void scheduleInputStat(InputMode mode) {\n\t\tsynchronized (pendingModes) {\n\t\t\tpendingModes.add(mode);\n\t\t}\n\t\tvar display = Display.getDefault();\n\t\tif (display.isDisposed())\n\t\t\treturn;\n\t\tdisplay.timerExec(-1, flushPending);\n\t\tdisplay.timerExec(DEBOUNCE_MS, flushPending);\n\t}\n\n\tprivate void flushPendingInputStats() {\n\t\tvar modes = EnumSet.noneOf(InputMode.class);\n\t\tsynchronized (pendingModes) {\n\t\t\tmodes.addAll(pendingModes);\n\t\t\tpendingModes.clear();\n\t\t}\n\t\tif (modes.isEmpty())\n\t\t\treturn;\n\t\tmodes.forEach(this::updateInputStat);\n\t\tnotifyObservers();\n\t}"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.OC1VBT|Kd3ZJN
    old_text: "\tprivate final IActiveEditor editorListener;\n"
    new_text: "\tprivate final IActiveEditor editorListener;\n\tprivate final Set<InputMode> pendingModes = EnumSet.noneOf(InputMode.class);\n\tprivate final Runnable flushPending = this::flushPendingInputStats;\n"
  reason: Debounce updateInputStat via SWT timerExec with pending-mode set; initializeInputs stays immediate
```
/answer bb16-4a-0 allow
Control Request:
```yaml
id: bb16-4b-4a
result:
  structuredContent:
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        id: InputStats.InputStats
        new_id: InputStats.InputStats
      errors:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        id: InputStats.initializeInputs
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: |2-
              for (var mode : InputMode.values()) updateInputStat(mode);
            }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        id: InputStats.updateInputStat
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: |2-
                inputStats[mode.ordinal()] = input != null ? input.length() : -1;
              }
              inputStatObs.forEach(c -> c.accept(inputStats));
            }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        id: InputStats.OC1VBT|Kd3ZJN
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: |2
            private final IActiveEditor editorListener;
```
/answer bb16-4b-4a allow
Text:
 Die erste Änderung wurde angewendet. Die Datei wurde dabei offenbar neu formatiert (Einrückung mit 2 Leerzeichen), deshalb sind die übrigen Edits fehlgeschlagen. Ich lese die Datei neu ein.
ReasoningToken: 35
Control Request:
```yaml
id: bb16-4c-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    ids:
    - InputStats
  reason: Re-read the class after the file changed to get current text and ids
```
/answer bb16-4c-0 allow
Control Request:
```yaml
id: bb16-4d-4c
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: InputStats
          type: ClassOrInterfaceDeclaration
          excert: "public class InputStats {"
          children:
          - id: InputStats.OC1VBT|Kd3ZJN
            type: StatementGroup
            code: |2
                private int[] inputStats = new int[InputMode.values().length];
                private List<Consumer<int[]>> inputStatObs = new ArrayList<>();
                private final ConfigManager cfg;
                private final IActiveEditor editorListener;
          - id: InputStats.InputStats
            type: ConstructorDeclaration
            code: |2
                public InputStats(ConfigManager cfg, ActiveEditorListener editorListener) {
                  this.cfg = cfg;
                  this.editorListener = editorListener;
                  editorListener.addInputObserver(this::scheduleInputStat);
                  cfg.addInputModeObs(this::scheduleInputStat);
                  cfg.addEnabledToolsObs(t -> scheduleInputStat(InputMode.Tools), false);
                }
          - id: InputStats.initializeInputs
            type: MethodDeclaration
            code: |2
                public void initializeInputs() {
                  for (var mode : InputMode.values()) updateInputStat(mode);
                }
          - id: InputStats.addInputStatObs
            type: MethodDeclaration
            code: |2
                public void addInputStatObs(Consumer<int[]> obs, boolean initialize) {
                  inputStatObs.add(obs);
                  if (initialize)
                    obs.accept(inputStats);
                }
          - id: InputStats.getInput
            type: MethodDeclaration
            code: |2
                private String getInput(InputMode mode) {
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
          - id: InputStats.updateInputStat
            type: MethodDeclaration
            code: |2
                private void updateInputStat(InputMode mode) {
                  if (mode == InputMode.Tools) {
                    String[] tools = cfg.getEnabledTools();
                    inputStats[mode.ordinal()] = tools != null ? tools.length : 0;
                  } else {
                    String input = getInput(mode);
                    inputStats[mode.ordinal()] = input != null ? input.length() : -1;
                  }
                  inputStatObs.forEach(c -> c.accept(inputStats));
                }
```
/answer bb16-4d-4c allow
ReasoningToken: 23
Control Request:
```yaml
id: bb16-4e-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.OC1VBT|Kd3ZJN
    old_text: |2
        private final IActiveEditor editorListener;
    new_text: |2
        private final IActiveEditor editorListener;
        private final Set<InputMode> pendingModes = EnumSet.noneOf(InputMode.class);
        private final Runnable flushPending = this::flushPendingInputStats;
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.initializeInputs
    old_text: "for (var mode : InputMode.values()) updateInputStat(mode);"
    new_text: |-
      for (var mode : InputMode.values()) updateInputStat(mode);
          notifyObservers();
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.updateInputStat
    old_text: |2-
          inputStatObs.forEach(c -> c.accept(inputStats));
        }
    new_text: |2-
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
  reason: Apply remaining debounce edits using the file's current formatting
```
/answer bb16-4e-0 allow
Text:
 Jetzt fehlen noch die Konstante `DEBOUNCE_MS` und die Imports.
Control Request:
```yaml
id: bb16-4f-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    id: InputStats.XwkWEz|Gr4plA
    position: before
    source: |2+
        private static final int DEBOUNCE_MS = 500;

    addImport:
    - import java.util.EnumSet;
    - import java.util.Set;
    - import org.eclipse.swt.widgets.Display;
  reason: Add DEBOUNCE_MS constant and required imports
```
/answer bb16-4f-0 allow
Control Request:
```yaml
id: bb16-50-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
  reason: Verify the final structure
```
/answer bb16-50-0 allow
Control Request:
```yaml
id: bb16-51-50
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: X501MN|RqMfN7
          excert: import java.util.ArrayList;
        - id: InputStats
          excert: "public class InputStats {"
          children:
          - id: InputStats.LR0G9C|UmeIlk
            excert: private static final int DEBOUNCE_MS = 500;
          - id: InputStats.InputStats
            excert: "public InputStats(ConfigManager cfg, ActiveEditorListener editorListener)"
          - id: InputStats.initializeInputs
            excert: public void initializeInputs()
          - id: InputStats.addInputStatObs
            excert: "public void addInputStatObs(Consumer<int[]> obs, boolean initialize)"
          - id: InputStats.getInput
            excert: private String getInput(InputMode mode)
          - id: InputStats.updateInputStat
            excert: private void updateInputStat(InputMode mode)
          - id: InputStats.notifyObservers
            excert: private void notifyObservers()
          - id: InputStats.scheduleInputStat
            excert: private void scheduleInputStat(InputMode mode)
          - id: InputStats.flushPendingInputStats
            excert: private void flushPendingInputStats()
```
/answer bb16-51-50 allow
ReasoningToken: 64
Control Request:
```yaml
id: bb16-52-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    ids:
    - X501MN|RqMfN7
    - InputStats.LR0G9C|UmeIlk
  reason: Verify imports and fields are intact
```
/answer bb16-52-0 allow
Control Request:
```yaml
id: bb16-53-52
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: X501MN|RqMfN7
          type: ImportGroup
          code: |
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
            import org.eclipse.swt.widgets.Display;
        - id: InputStats.LR0G9C|UmeIlk
          type: StatementGroup
          code: |2
              private static final int DEBOUNCE_MS = 500;
              private int[] inputStats = new int[InputMode.values().length];
              private List<Consumer<int[]>> inputStatObs = new ArrayList<>();
              private final ConfigManager cfg;
              private final IActiveEditor editorListener;
              private final Set<InputMode> pendingModes = EnumSet.noneOf(InputMode.class);
              private final Runnable flushPending = this::flushPendingInputStats;
```
/answer bb16-53-52 allow
Result Stats: id=91fb867d-ef33-451e-870a-0c818c4a16aa, total: 24209, in: 20, out: 5664, reason: 0, read: 106300, write: 18525, start: 1796418271209, end: 1796418277141, time: 5878, total: 46153, io: 0, control: 54, sent: 0, recv: 148
`InputStats` aktualisiert die Statistik jetzt per Debounce. Kompiliert oder getestet habe ich nichts.

- **Debounce:** Die drei Listener im Konstruktor (Editor-Input, Input-Mode, Enabled-Tools) rufen nicht mehr `updateInputStat` auf, sondern `scheduleInputStat`. Das merkt sich den geänderten `InputMode` und setzt einen SWT-Timer (`Display.timerExec`) auf 500 ms zurück. Aktualisiert wird erst, wenn 500 ms lang keine Änderung mehr kam.
- **Mindestabstand:** Zwei Updates liegen dadurch immer mindestens 500 ms auseinander.
- **Zusammenfassen:** `flushPendingInputStats` aktualisiert alle angesammelten Modi und benachrichtigt die Observer danach nur einmal.
- **Threading:** Der Timer läuft im UI-Thread, die Observer (z. B. `InputsTable`) werden also weiter dort aufgerufen. Das Set der offenen Modi ist synchronisiert.
- **Initialisierung:** `initializeInputs()` aktualisiert weiterhin sofort und ohne Debounce. Es benachrichtigt die Observer jetzt einmal am Ende statt nach jedem Modus.
- **Aufteilung:** `updateInputStat` berechnet nur noch den Wert. Das Benachrichtigen steckt in der neuen Methode `notifyObservers()`.

Bei Dauerfeuer, etwa beim Tippen, kommt erst 500 ms nach der letzten Änderung ein Update. Eine maximale Wartezeit habe ich nicht eingebaut, weil du ein reines Debounce wolltest. Sag Bescheid, falls es zusätzlich ein Update im 500-ms-Takt während des Tippens geben soll.

Die Datei war zwischenzeitlich neu formatiert (2 Leerzeichen statt Tabs). Meine Änderungen folgen diesem Stil.
