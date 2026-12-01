Es gibt scheinbar eine Regression in `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java`.
Ein abweichendes Setting erzeugt eine eigene Config. Beim Öffnen eines neuen Editors zählt die zuletzt aktive Config als Basis, nicht das Default. Ebenso wird beim schließen von Eclipse die zuletzt aktive Config als Default gespeichert.  
SystemInit:  id=6f0af530-1396-459d-9881-6c641141fc07, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: c17e-2e-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
  reason: Outline ConfigManager to understand structure
```
/answer c17e-2e-0 allow
Control Request:
```yaml
id: c17e-2f-2e
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
        nodes:
        - id: Ei2OXR|pTykgI
          excert: import java.util.ArrayList;
        - id: ConfigManager
          excert: "public class ConfigManager {"
          children:
          - id: ConfigManager.0mEcEZ|9PgBPn
            excert: private ModelResolverRegistry resolverRegistry;
          - id: ConfigManager.iAEUAf|qCmTyd
            excert: "private List<Consumer<AgentProfile[]>> enabledProfilesObs = new ArrayList<>();"
          - id: ConfigManager.ConfigManager
            excert: "public ConfigManager(MCPClient mcpClient, IFileCache cache)"
          - id: ConfigManager.ensureOwnConfig
            excert: protected void ensureOwnConfig()
            docstring: hook
          - id: ConfigManager.clearObserver
            excert: public void clearObserver()
          - id: ConfigManager.applyConfig
            excert: public void applyConfig(SessionConfig target)
          - id: ConfigManager.setKey
            excert: public void setKey(String keys)
          - id: ConfigManager.setMaxOutputTokens
            excert: public void setMaxOutputTokens(Long maxOutputTokens)
          - id: ConfigManager.setTemperature
            excert: public void setTemperature(Double temp)
          - id: ConfigManager.setTopP
            excert: public void setTopP(Double topP)
          - id: ConfigManager.setModel
            excert: public void setModel(Model model)
          - id: ConfigManager.setReasoningBudget
            excert: public void setReasoningBudget(Integer reasoningBudget)
          - id: ConfigManager.setReasoning
            excert: public void setReasoning(Reasoning reasoning)
          - id: ConfigManager.setCacheMode
            excert: public void setCacheMode(CacheMode cacheMode)
          - id: ConfigManager.setProfile
            excert: public void setProfile(AgentProfile profile)
          - id: ConfigManager.setSystemPrompt
            excert: "public void setSystemPrompt(String[] systemPrompt)"
          - id: ConfigManager.setSystemFree
            excert: public void setSystemFree(String freeText)
          - id: ConfigManager.setEnabledTools
            excert: "public void setEnabledTools(String[] enabledTools)"
          - id: ConfigManager.setOuputMode
            excert: public void setOuputMode(OutputMode ouputMode)
          - id: ConfigManager.setInputMode
            excert: "public void setInputMode(InputMode mode, boolean enable)"
          - id: ConfigManager.getKeys
            excert: public String getKeys()
          - id: ConfigManager.getMaxOutputTokens
            excert: public Long getMaxOutputTokens()
          - id: ConfigManager.getTemperature
            excert: public Double getTemperature()
          - id: ConfigManager.getTopP
            excert: public Double getTopP()
          - id: ConfigManager.getModel
            excert: public Model getModel()
          - id: ConfigManager.getReasoningBudget
            excert: public Integer getReasoningBudget()
          - id: ConfigManager.getProfile
            excert: public AgentProfile getProfile()
          - id: ConfigManager.getReasoning
            excert: public Reasoning getReasoning()
          - id: ConfigManager.getCacheMode
            excert: public CacheMode getCacheMode()
          - id: ConfigManager.getSystemPrompt
            excert: "public String[] getSystemPrompt()"
          - id: ConfigManager.getFreeText
            excert: public String getFreeText()
          - id: ConfigManager.getOuputMode
            excert: public OutputMode getOuputMode()
          - id: ConfigManager.isInputEnabled
            excert: public boolean isInputEnabled(InputMode mode)
          - id: ConfigManager.addSystemPromptObs
            excert: "public void addSystemPromptObs(Consumer<SessionConfig> obs, boolean initialize)"
          - id: ConfigManager.addSystemFreeObs
            excert: "public void addSystemFreeObs(Consumer<String> obs, boolean initialize)"
          - id: ConfigManager.addProfileObs
            excert: "public void addProfileObs(Consumer<AgentProfile> obs, boolean initialize)"
          - id: ConfigManager.addTemperatureObs
            excert: "public void addTemperatureObs(Consumer<Double> obs, boolean initialize)"
          - id: ConfigManager.addTopPObs
            excert: "public void addTopPObs(Consumer<Double> obs, boolean initialize)"
          - id: ConfigManager.addInputObs
            excert: "public void addInputObs(Consumer<boolean[]> obs, boolean initialize)"
          - id: ConfigManager.addBudgetObs
            excert: "public void addBudgetObs(Consumer<Integer> obs, boolean initialize)"
          - id: ConfigManager.addReasoningObs
            excert: "public void addReasoningObs(Consumer<Reasoning> obs, boolean initialize)"
          - id: ConfigManager.addCacheObs
            excert: "public void addCacheObs(Consumer<CacheMode> obs, boolean initialize)"
          - id: ConfigManager.addKeyObs
            excert: "public void addKeyObs(Consumer<String> obs, boolean initialize)"
          - id: ConfigManager.addModelObs
            excert: "public void addModelObs(Consumer<Model> obs, boolean initialize)"
          - id: ConfigManager.addOutputTokenObs
            excert: "public void addOutputTokenObs(Consumer<Long> obs, boolean initialize)"
          - id: ConfigManager.addEnabledModelsObs
            excert: "public void addEnabledModelsObs(Consumer<Model[]> obs, boolean initialize)"
          - id: ConfigManager.addEnabledProfilesObs
            excert: "public void addEnabledProfilesObs(Consumer<AgentProfile[]> obs, boolean initial…"
          - id: ConfigManager.addInputModeObs
            excert: public void addInputModeObs(Consumer<InputMode> obs)
          - id: ConfigManager.addOutputModeObs
            excert: "public void addOutputModeObs(Consumer<OutputMode> obs, boolean initialize)"
          - id: ConfigManager.addEnabledToolsObs
            excert: "public void addEnabledToolsObs(Consumer<String[]> obs, boolean initialize)"
          - id: ConfigManager.updateEnabledModels
            excert: "private void updateEnabledModels(String[] keys)"
          - id: ConfigManager.setEnabledProfiles
            excert: "public void setEnabledProfiles(AgentProfile[] enabledProfiles)"
          - id: ConfigManager.getEnabledModels
            excert: "public Model[] getEnabledModels()"
          - id: ConfigManager.getReasonings
            excert: "public String[] getReasonings()"
          - id: ConfigManager.getCapabilities
            excert: public Capabilities getCapabilities()
          - id: ConfigManager.getEnabledTools
            excert: "public String[] getEnabledTools()"
          - id: ConfigManager.setRuleSettings
            excert: "public void setRuleSettings(Map<String, RuleSettings> ruleSettings)"
            docstring: Replaces the per-rule overrides. Callers pass only settings that deviate from
          - id: ConfigManager.getRuleSettings
            excert: "public Map<String, RuleSettings> getRuleSettings()"
            docstring: Deep copy of the per-rule overrides.
          - id: ConfigManager.addRuleSettingsObs
            excert: "public void addRuleSettingsObs(Consumer<Map<String, RuleSettings>> obs, boolean…"
```
/answer c17e-2f-2e allow
Control Request:
```yaml
id: c17e-30-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    ids:
    - ConfigManager.ConfigManager
    - ConfigManager.ensureOwnConfig
    - ConfigManager.applyConfig
    - ConfigManager.setTemperature
    - ConfigManager.setModel
    - ConfigManager.setKey
  reason: "Read constructor, ensureOwnConfig hook, applyConfig and some setters"
```
/answer c17e-30-0 allow
Control Request:
```yaml
id: c17e-31-30
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
        nodes:
        - id: ConfigManager.ConfigManager
          type: ConstructorDeclaration
          code: |2
              public ConfigManager(MCPClient mcpClient, IFileCache cache) {
                resolverRegistry = new ModelResolverRegistry(cache);
                mcpClient.addConnectObserver(resolverRegistry);
              }
        - id: ConfigManager.ensureOwnConfig
          type: MethodDeclaration
          code: |2
              protected void ensureOwnConfig() {
              }
        - id: ConfigManager.applyConfig
          type: MethodDeclaration
          code: |2
              public void applyConfig(SessionConfig target) {
                if (target == cfg)
                  return;
                cfg = target;
                systemPromptObs.forEach(c -> c.accept(cfg));
                systemFreeObs.forEach(c -> c.accept(cfg.freeText));
                inputObs.forEach(c -> c.accept(cfg.inputModes));
                if (cfg.keys != null)
                  for (String key : cfg.keys.split(",")) keyObs.forEach(c -> c.accept(key));
                modelObs.forEach(c -> c.accept(cfg.model));
                profileObs.forEach(c -> c.accept(cfg.profile));
                outTokenObs.forEach(c -> c.accept(cfg.maxOutputTokens));
                budgetObs.forEach(c -> c.accept(cfg.reasoningBudget));
                reasonObs.forEach(c -> c.accept(cfg.reasoning));
                cacheObs.forEach(c -> c.accept(cfg.cacheMode));
                temperatureObs.forEach(c -> c.accept(cfg.temperature));
                topPObs.forEach(c -> c.accept(cfg.topP));
                outputModeObs.forEach(c -> c.accept(cfg.ouputMode));
                ruleSettingsObs.forEach(c -> c.accept(getRuleSettings()));
                enabledToolsObs.forEach(c -> c.accept(cfg.getEnabledTools()));
                updateEnabledModels(cfg.keys != null ? cfg.keys.split(",") : new String[0]);
              }
        - id: ConfigManager.setTemperature
          type: MethodDeclaration
          code: |2
              public void setTemperature(Double temp) {
                temp = getCapabilities().alignTemperature(temp);
                var old = cfg.getTemperature();
                if (Objects.equals(temp, old) || (temp != null && old != null && Math.abs(temp - old) < 0.01))
                  return;
                ensureOwnConfig();
                cfg.setTemperature(temp);
                temperatureObs.forEach(c -> c.accept(cfg.temperature));
              }
        - id: ConfigManager.setModel
          type: MethodDeclaration
          code: |2
              public void setModel(Model model) {
                if (Objects.equals(cfg.getModel(), model))
                  return;
                ensureOwnConfig();
                cfg.setModel(model);
                if (Arrays.asList(getCapabilities().getReasonings()).indexOf(cfg.reasoning) == -1)
                  setReasoning(getCapabilities().getReasonings()[0]);
                setMaxOutputTokens((long) getCapabilities().alignOutpuTokens(Integer.MAX_VALUE));
                setReasoningBudget(getCapabilities().alignBudget(Integer.MAX_VALUE));
                setEnabledProfiles(getCapabilities().getAgentProfiles());
                var profiles = getCapabilities().getAgentProfiles();
                setProfile(profiles.length > 0 ? profiles[0] : null);
                CacheMode[] cacheModes = getCapabilities().getCacheMode();
                if (!Arrays.asList(cacheModes).contains(cfg.cacheMode))
                  setCacheMode(cacheModes.length > 0 ? cacheModes[0] : CacheMode.Default);
                modelObs.forEach(c -> c.accept(model));
              }
        - id: ConfigManager.setKey
          type: MethodDeclaration
          code: |2
              public void setKey(String keys) {
                if (Objects.equals(cfg.getKeys(), keys))
                  return;
                ensureOwnConfig();
                cfg.setKeys(keys);
                String[] keysa = cfg.keys.split(",");
                updateEnabledModels(keysa);
                for (String key : keysa) keyObs.forEach(c -> c.accept(key));
              }
```
/answer c17e-31-30 allow
ReasoningToken: 30
Control Request:
```yaml
id: c17e-32-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: ensureOwnConfig|extends ConfigManager|applyConfig\(|new SessionConfig|defaultConfig|DEFAULT
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  reason: "Find overrides of ensureOwnConfig, applyConfig callers, and default-config handling"
```
/answer c17e-32-0 allow
Control Request:
```yaml
id: c17e-33-32
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/core/ConfigManager.java
          matches:
          - "protected void ensureOwnConfig() {"
          - "public void applyConfig(SessionConfig target) {"
          - ensureOwnConfig();
        - path: connector/src/xy/ai/conscious/model/Model.java
          matches:
          - "public static final Model[] DEFAULTS = { NONE, CC_MCPC_HAIKU, CC_MCPC_SONNET, CC_MCPC_OPUS, MCP_TOOLS, CC_HAIKU,"
          - "return java.util.Arrays.stream(DEFAULTS).filter(m -> m.cap.getKeyPattern() == provider).toArray(Model[]::new);"
        - path: connector/src/xy/ai/conscious/tools/LineIndex.java
          matches:
          - private static final int DEFAULT_SEGMENT = 1 << 16; // 64K
          - "char[] seg = new char[Math.min(DEFAULT_SEGMENT, len)];"
        - path: src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          matches:
          - "public class ConfigManagerAdapter extends ConfigManager {"
          - private SessionConfig defaultCfg = new SessionConfig();
          - cm.applyConfig(target);
          - "protected void ensureOwnConfig() {"
          - cfg = new SessionConfig(cfg);
        - path: src/xy/ai/workbench/editor/AIRuleScanner.java
          matches:
          - public static final TextAttribute DEFAULT_ATTR = new TextAttribute(
        - path: src/xy/ai/workbench/editor/AISourceViewerConfiguration.java
          matches:
          - "assistant.setContentAssistProcessor(new IncludeCompletionProcessor(baseDirectory), IDocument.DEFAULT_CONTENT_TYPE);"
          - "reconciler.setDamager(dmg, IDocument.DEFAULT_CONTENT_TYPE);"
          - "reconciler.setRepairer(dmg, IDocument.DEFAULT_CONTENT_TYPE);"
          - "addRange(presentation, region.getOffset(), region.getLength(), AIRuleScanner.DEFAULT_ATTR);"
        - path: src/xy/ai/workbench/layout/FixedWidthPanelAddon.java
          matches:
          - private static final int DEFAULT_SASH_WIDTH = 5;
          - private static final int DEFAULT_WEIGHT = 100;
          - return DEFAULT_SASH_WIDTH;
          - "return gap >= 0 && gap <= MAX_SASH_WIDTH ? gap : DEFAULT_SASH_WIDTH;"
          - "return weight != null ? weight : DEFAULT_WEIGHT;"
        - path: src/xy/ai/workbench/view/explorer/MarkdownExplorerView.java
          matches:
          - private static final String DEFAULT_TEXT_EDITOR_ID = "org.eclipse.ui.DefaultTextEditor";
          - "String editorId = descriptor != null ? descriptor.getId() : DEFAULT_TEXT_EDITOR_ID;"
        - path: src/xy/ai/workbench/view/session/RulesTab.java
          matches:
          - "scroller.setMinSize(editor.computeSize(SWT.DEFAULT, SWT.DEFAULT));"
```
/answer c17e-33-32 allow
Control Request:
```yaml
id: c17e-34-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
  reason: Outline the adapter that overrides ensureOwnConfig
```
/answer c17e-34-0 allow
Control Request:
```yaml
id: c17e-35-34
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
        nodes:
        - id: FrqhCb|7k5EU6
          excert: import java.util.Arrays;
        - id: ConfigManagerAdapter
          excert: "public class ConfigManagerAdapter extends ConfigManager {"
          children:
          - id: ConfigManagerAdapter.3AMMWd|LiSBBr
            excert: private ConfigManager cm;
          - id: ConfigManagerAdapter.ConfigManagerAdapter
            excert: "public ConfigManagerAdapter(ActiveEditorListener editorListener, MCPClient mcpC…"
          - id: ConfigManagerAdapter.getManager
            excert: public ConfigManager getManager()
          - id: ConfigManagerAdapter.activateEditor
            excert: private void activateEditor(IEditorPart editor)
          - id: ConfigManagerAdapter.resolveKey
            excert: private static String resolveKey(IEditorPart editor)
          - id: ConfigManagerAdapter.ensureOwnConfig
            excert: protected void ensureOwnConfig()
          - id: ConfigManagerAdapter.saveConfig
            excert: public void saveConfig(IMemento memento)
          - id: ConfigManagerAdapter.loadConfig
            excert: public void loadConfig(IMemento memento)
```
/answer c17e-35-34 allow
Control Request:
```yaml
id: c17e-36-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    ids:
    - ConfigManagerAdapter.ConfigManagerAdapter
    - ConfigManagerAdapter.activateEditor
    - ConfigManagerAdapter.resolveKey
    - ConfigManagerAdapter.ensureOwnConfig
    - ConfigManagerAdapter.saveConfig
    - ConfigManagerAdapter.loadConfig
    - ConfigManagerAdapter.getManager
  reason: Read adapter logic
```
/answer c17e-36-0 allow
Control Request:
```yaml
id: c17e-37-36
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
        nodes:
        - id: ConfigManagerAdapter.ConfigManagerAdapter
          type: ConstructorDeclaration
          code: |2
              public ConfigManagerAdapter(ActiveEditorListener editorListener, MCPClient mcpClient, IFileCache cache) {
                super(mcpClient, cache);
                cm = this;
                cfg = defaultCfg;
                editorListener.addTextEditorObserver(e -> activateEditor(e));
              }
        - id: ConfigManagerAdapter.activateEditor
          type: MethodDeclaration
          code: |2
              private void activateEditor(IEditorPart editor) {
                String key = resolveKey(editor);
                if (Objects.equals(activeEditorKey, key))
                  return;
                activeEditorKey = key;
                SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, defaultCfg);
                cm.applyConfig(target);
              }
        - id: ConfigManagerAdapter.resolveKey
          type: MethodDeclaration
          code: |2
              private static String resolveKey(IEditorPart editor) {
                if (editor == null)
                  return null;
                IFile file = ResourceUtil.getFile(editor.getEditorInput());
                return file != null ? file.getFullPath().toString() : null;
              }
        - id: ConfigManagerAdapter.ensureOwnConfig
          type: MethodDeclaration
          code: |2
              protected void ensureOwnConfig() {
                if (activeEditorKey == null || editorConfigs.containsKey(activeEditorKey))
                  return;
                cfg = new SessionConfig(cfg);
                editorConfigs.put(activeEditorKey, cfg);
              }
        - id: ConfigManagerAdapter.saveConfig
          type: MethodDeclaration
          code: |2
              public void saveConfig(IMemento memento) {
                MementoConverter.saveConfig(memento, cfg);
              }
        - id: ConfigManagerAdapter.loadConfig
          type: MethodDeclaration
          code: "  public void loadConfig(IMemento memento) {\n    String savedKey = activeEditorKey;\n    activeEditorKey = null;\n    cfg = defaultCfg;\n    try {\n      MementoConverter.Snapshot snap = MementoConverter.loadConfig(memento);\n      if (snap == null)\n        return;\n      /*\n\t\t\t * Order matters: keys must be set (models resolved) before the model itself can\n\t\t\t * be restored, and the model must be set before the remaining,\n\t\t\t * capability-dependent settings are applied - otherwise setModel()'s own\n\t\t\t * defaulting logic would clobber them.\n\t\t\t */\n      if (snap.keys != null)\n        cm.setKey(snap.keys);\n      if (snap.modelProvider != null) {\n        Model resolved = Arrays.stream(cm.getEnabledModels()).filter(m -> m.matches(KeyPattern.valueOf(snap.modelProvider), snap.modelDisplayName)).findFirst().orElse(null);\n        if (resolved != null)\n          cm.setModel(resolved);\n        else\n          LOG.error(\"Unable to resolve persisted model \" + snap.modelProvider + \":\" + snap.modelDisplayName + \", no fallback applied\");\n      }\n      if (snap.temperature != null)\n        cm.setTemperature(snap.temperature);\n      if (snap.topP != null)\n        cm.setTopP(snap.topP);\n      if (snap.maxOutputTokens != null)\n        cm.setMaxOutputTokens(snap.maxOutputTokens);\n      if (snap.reasoningBudget != null)\n        cm.setReasoningBudget(snap.reasoningBudget);\n      if (snap.reasoning != null)\n        cm.setReasoning(Reasoning.valueOf(snap.reasoning));\n      if (snap.cacheMode != null)\n        cm.setCacheMode(CacheMode.valueOf(snap.cacheMode));\n      if (snap.profile != null)\n        cm.setProfile(AgentProfile.valueOf(snap.profile));\n      if (snap.systemPrompt != null)\n        cm.setSystemPrompt(snap.systemPrompt);\n      if (snap.freeText != null)\n        cm.setSystemFree(snap.freeText);\n      if (snap.outputMode != null)\n        cm.setOuputMode(OutputMode.valueOf(snap.outputMode));\n      if (snap.inputModes != null)\n        for (InputMode mode : InputMode.values()) if (mode.ordinal() < snap.inputModes.length)\n          cm.setInputMode(mode, snap.inputModes[mode.ordinal()]);\n      if (snap.enabledTools != null)\n        cm.setEnabledTools(snap.enabledTools);\n      if (snap.ruleSettings != null)\n        cm.setRuleSettings(RuleSettings.importAll(snap.ruleSettings));\n    } catch (Exception e) {\n      LOG.error(e.getMessage(), e);\n      LOG.info(\"Unable to restore config\", e);\n    } finally {\n      activeEditorKey = savedKey;\n      cfg = savedKey == null ? defaultCfg : editorConfigs.getOrDefault(savedKey, defaultCfg);\n    }\n  }\n"
        - id: ConfigManagerAdapter.getManager
          type: MethodDeclaration
          code: |2
              public ConfigManager getManager() {
                return cm;
              }
```
/answer c17e-37-36 allow
Control Request:
```yaml
id: c17e-38-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    regexp: defaultCfg|private .*;
  reason: See fields
```
/answer c17e-38-0 allow
Control Request:
```yaml
id: c17e-39-38
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
        nodes:
        - id: ConfigManagerAdapter.3AMMWd|LiSBBr
          code: |2
              private ConfigManager cm;
              private String activeEditorKey;
              private Map<String, SessionConfig> editorConfigs = new HashMap<>();
              private SessionConfig defaultCfg = new SessionConfig();
        - id: ConfigManagerAdapter.ConfigManagerAdapter
          code: |2
              public ConfigManagerAdapter(ActiveEditorListener editorListener, MCPClient mcpClient, IFileCache cache) {
                super(mcpClient, cache);
                cm = this;
                cfg = defaultCfg;
                editorListener.addTextEditorObserver(e -> activateEditor(e));
              }
        - id: ConfigManagerAdapter.activateEditor
          code: |2
              private void activateEditor(IEditorPart editor) {
                String key = resolveKey(editor);
                if (Objects.equals(activeEditorKey, key))
                  return;
                activeEditorKey = key;
                SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, defaultCfg);
                cm.applyConfig(target);
              }
        - id: ConfigManagerAdapter.loadConfig
          code: "  public void loadConfig(IMemento memento) {\n    String savedKey = activeEditorKey;\n    activeEditorKey = null;\n    cfg = defaultCfg;\n    try {\n      MementoConverter.Snapshot snap = MementoConverter.loadConfig(memento);\n      if (snap == null)\n        return;\n      /*\n\t\t\t * Order matters: keys must be set (models resolved) before the model itself can\n\t\t\t * be restored, and the model must be set before the remaining,\n\t\t\t * capability-dependent settings are applied - otherwise setModel()'s own\n\t\t\t * defaulting logic would clobber them.\n\t\t\t */\n      if (snap.keys != null)\n        cm.setKey(snap.keys);\n      if (snap.modelProvider != null) {\n        Model resolved = Arrays.stream(cm.getEnabledModels()).filter(m -> m.matches(KeyPattern.valueOf(snap.modelProvider), snap.modelDisplayName)).findFirst().orElse(null);\n        if (resolved != null)\n          cm.setModel(resolved);\n        else\n          LOG.error(\"Unable to resolve persisted model \" + snap.modelProvider + \":\" + snap.modelDisplayName + \", no fallback applied\");\n      }\n      if (snap.temperature != null)\n        cm.setTemperature(snap.temperature);\n      if (snap.topP != null)\n        cm.setTopP(snap.topP);\n      if (snap.maxOutputTokens != null)\n        cm.setMaxOutputTokens(snap.maxOutputTokens);\n      if (snap.reasoningBudget != null)\n        cm.setReasoningBudget(snap.reasoningBudget);\n      if (snap.reasoning != null)\n        cm.setReasoning(Reasoning.valueOf(snap.reasoning));\n      if (snap.cacheMode != null)\n        cm.setCacheMode(CacheMode.valueOf(snap.cacheMode));\n      if (snap.profile != null)\n        cm.setProfile(AgentProfile.valueOf(snap.profile));\n      if (snap.systemPrompt != null)\n        cm.setSystemPrompt(snap.systemPrompt);\n      if (snap.freeText != null)\n        cm.setSystemFree(snap.freeText);\n      if (snap.outputMode != null)\n        cm.setOuputMode(OutputMode.valueOf(snap.outputMode));\n      if (snap.inputModes != null)\n        for (InputMode mode : InputMode.values()) if (mode.ordinal() < snap.inputModes.length)\n          cm.setInputMode(mode, snap.inputModes[mode.ordinal()]);\n      if (snap.enabledTools != null)\n        cm.setEnabledTools(snap.enabledTools);\n      if (snap.ruleSettings != null)\n        cm.setRuleSettings(RuleSettings.importAll(snap.ruleSettings));\n    } catch (Exception e) {\n      LOG.error(e.getMessage(), e);\n      LOG.info(\"Unable to restore config\", e);\n    } finally {\n      activeEditorKey = savedKey;\n      cfg = savedKey == null ? defaultCfg : editorConfigs.getOrDefault(savedKey, defaultCfg);\n    }\n  }\n"
```
/answer c17e-39-38 allow
Thinking:
Der Fehler liegt in der Überschreibung `ConfigManagerAdapter.java`, nicht in `ConfigManager.java`: `ensureOwnConfig()` und `saveConfig()` verwenden `cfg` statt `defaultCfg`. Ich korrigiere beides jetzt.


ReasoningToken: 769
Control Request:
```yaml
id: c17e-3a-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    id: ConfigManagerAdapter.ensureOwnConfig
    old_text: cfg = new SessionConfig(cfg);
    new_text: cfg = new SessionConfig(defaultCfg);
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    id: ConfigManagerAdapter.saveConfig
    old_text: "MementoConverter.saveConfig(memento, cfg);"
    new_text: "MementoConverter.saveConfig(memento, defaultCfg);"
  reason: Base new editor configs on defaultCfg and persist defaultCfg instead of the active cfg
```
/answer c17e-3a-0 allow
Result Stats: id=6f0af530-1396-459d-9881-6c641141fc07, total: 22974, in: 14, out: 3183, reason: 0, read: 72063, write: 19777, start: 1796158089493, end: 1796158093117, time: 3572, total: 34558, io: 0, control: 52, sent: 0, recv: 82
Ich habe beide Fehler behoben, aber nicht kompiliert oder getestet.

Die Regression steckt in `src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java`. In `ConfigManager.java` ist `ensureOwnConfig()` nur ein leerer Hook, der Adapter überschreibt ihn.

1. **`ensureOwnConfig()`:** Die neue Editor-Config entstand aus `new SessionConfig(cfg)`, also aus der gerade aktiven Config. Jetzt entsteht sie aus `new SessionConfig(defaultCfg)`.
2. **`saveConfig()`:** Beim Schließen von Eclipse wurde `cfg` gespeichert, also die zuletzt aktive Config. Jetzt wird `defaultCfg` gespeichert.

`loadConfig()` lädt das Memento bereits in `defaultCfg`. Gespeichertes und geladenes Default passen damit wieder zusammen.

Die Pfade in `activateEditor()` und `loadConfig()` haben `cfg` und `defaultCfg` vorher schon korrekt behandelt. Dort habe ich nichts geändert.
Das klingt so als hättest du das umgekehrte gemacht von dem was Aufgabe war?
SystemInit:  id=6f0af530-1396-459d-9881-6c641141fc07, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ja, ich habe deine Beschreibung als Fehlerbeschreibung gelesen. Sie war aber das Sollverhalten, und ich habe es umgekehrt umgesetzt. Ich mache beide Änderungen rückgängig. Danach korrigiere ich die Stelle, an der das Sollverhalten wirklich verletzt wird.

Das Sollverhalten ist:
- Ein neuer Editor übernimmt die zuletzt aktive Config als Basis.
- Beim Schließen wird die zuletzt aktive Config als Default gespeichert.

Der Fehler liegt in `activateEditor()`. Ein Editor ohne eigene Config bekommt dort `defaultCfg` statt der zuletzt aktiven Config.
ReasoningToken: 1320
Control Request:
```yaml
id: c17e-3b-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    id: ConfigManagerAdapter.ensureOwnConfig
    old_text: cfg = new SessionConfig(defaultCfg);
    new_text: cfg = new SessionConfig(cfg);
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    id: ConfigManagerAdapter.saveConfig
    old_text: "MementoConverter.saveConfig(memento, defaultCfg);"
    new_text: "MementoConverter.saveConfig(memento, cfg);"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    id: ConfigManagerAdapter.activateEditor
    old_text: "SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, defaultCfg);"
    new_text: "SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, cfg);"
  reason: Revert the earlier inverted edits and use the last active config as base for editors without own config
```
/answer c17e-3b-0 allow
Result Stats: id=6f0af530-1396-459d-9881-6c641141fc07, total: 28599, in: 18, out: 5839, reason: 0, read: 112096, write: 22742, start: 1796158154355, end: 1796158158827, time: 4421, total: 56193, io: 0, control: 51, sent: 0, recv: 101
Ich habe meine beiden Änderungen zurückgenommen und das Sollverhalten umgesetzt. Kompiliert und getestet habe ich es nicht. Ich kann hier auch keine Git-Historie einsehen. Dass das die ursprüngliche Regression war, ist deshalb eine Annahme aus dem Code.

- **`ensureOwnConfig()`:** wieder `new SessionConfig(cfg)`. Die eigene Config entsteht also aus der zuletzt aktiven Config.
- **`saveConfig()`:** wieder `cfg`. Beim Schließen wird die zuletzt aktive Config gespeichert und beim nächsten Start als Default geladen.
- **`activateEditor()`:** Das ist die eigentliche Korrektur. Für einen Editor ohne eigene Config gilt jetzt `editorConfigs.getOrDefault(key, cfg)` statt `getOrDefault(key, defaultCfg)`.
  - Ein neuer Editor übernimmt damit die zuletzt aktive Config und zeigt sie an.
  - Weicht dort ein Setting ab, kopiert `ensureOwnConfig()` diese Config in eine eigene.
  - Vorher wurde beim Öffnen auf `defaultCfg` zurückgesetzt.

Ohne aktiven Editor (`key == null`) gilt weiterhin `defaultCfg`. Wenn du dort auch die zuletzt aktive Config willst, sag Bescheid.
