Aktuell werden die aktivierten Tools bei einem Modellwechsel entfernt. Dies soll nun geändert werden. Sie sollen nach möglichkeit aktiviert bleiben wenn sie nach dem Modellwechsel noch vorhanden sind.
`/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java`

[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=dfa57090-8d8f-433e-9a37-0a497f2a8263, cwd=/home/user/xyan/xy.ai.workbench, model=claude-opus-5-5
ReasoningToken: 19
Control Request:
```yaml
id: 1bbb-64-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
  reason: "Struktur des ConfigManager lesen, um die Logik beim Modellwechsel zu finden"
```
/answer 1bbb-64-0 allow
Control Request:
```yaml
id: 1bbb-65-64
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
          - id: ConfigManager.promptTriggered
            excert: public void promptTriggered()
            docstring: "hook, called whenever a prompt is triggered with the active config"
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
/answer 1bbb-65-64 allow
Control Request:
```yaml
id: 1bbb-66-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    ids:
    - ConfigManager.0mEcEZ|9PgBPn
    - ConfigManager.iAEUAf|qCmTyd
    - ConfigManager.ConfigManager
    - ConfigManager.ensureOwnConfig
    - ConfigManager.applyConfig
    - ConfigManager.setModel
    - ConfigManager.setProfile
    - ConfigManager.setEnabledTools
    - ConfigManager.getEnabledTools
    - ConfigManager.addEnabledToolsObs
    - ConfigManager.getCapabilities
    - ConfigManager.setKey
    - ConfigManager.updateEnabledModels
  reason: Modellwechsel- und Tool-Logik lesen
```
/answer 1bbb-66-0 allow
Control Request:
```yaml
id: 1bbb-67-66
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
        nodes:
        - id: ConfigManager.0mEcEZ|9PgBPn
          type: StatementGroup
          code: |2
              private ModelResolverRegistry resolverRegistry;
              protected SessionConfig cfg;
              private Model[] enabledModels = new Model[0];
              private AgentProfile[] enabledProfiles = new AgentProfile[0];
              private List<Consumer<SessionConfig>> systemPromptObs = new ArrayList<>();
              private List<Consumer<String>> systemFreeObs = new ArrayList<>();
              private List<Consumer<boolean[]>> inputObs = new ArrayList<>();
              private List<Consumer<InputMode>> inputModeObs = new ArrayList<>();
              private List<Consumer<Model>> modelObs = new ArrayList<>();
              private List<Consumer<AgentProfile>> profileObs = new ArrayList<>();
              private List<Consumer<String>> keyObs = new ArrayList<>();
              private List<Consumer<Long>> outTokenObs = new ArrayList<>();
              private List<Consumer<Integer>> budgetObs = new ArrayList<>();
              private List<Consumer<Reasoning>> reasonObs = new ArrayList<>();
              private List<Consumer<CacheMode>> cacheObs = new ArrayList<>();
              private List<Consumer<Model[]>> enabledModelsObs = new ArrayList<>();
        - id: ConfigManager.iAEUAf|qCmTyd
          type: StatementGroup
          code: |2
              private List<Consumer<AgentProfile[]>> enabledProfilesObs = new ArrayList<>();
              private List<Consumer<Double>> temperatureObs = new ArrayList<>();
              private List<Consumer<Double>> topPObs = new ArrayList<>();
              private List<Consumer<OutputMode>> outputModeObs = new ArrayList<>();
              private List<Consumer<String[]>> enabledToolsObs = new ArrayList<>();
              private List<Consumer<Map<String, RuleSettings>>> ruleSettingsObs = new ArrayList<>();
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
        - id: ConfigManager.setProfile
          type: MethodDeclaration
          code: |2
              public void setProfile(AgentProfile profile) {
                if (Objects.equals(cfg.getProfile(), profile))
                  return;
                ensureOwnConfig();
                cfg.setProfile(profile);
                profileObs.forEach(c -> c.accept(cfg.profile));
              }
        - id: ConfigManager.setEnabledTools
          type: MethodDeclaration
          code: |2
              public void setEnabledTools(String[] enabledTools) {
                if (Arrays.equals(cfg.getEnabledTools(), enabledTools))
                  return;
                ensureOwnConfig();
                cfg.setEnabledTools(enabledTools);
                enabledToolsObs.forEach(c -> c.accept(enabledTools));
              }
        - id: ConfigManager.getEnabledTools
          type: MethodDeclaration
          code: |2
              public String[] getEnabledTools() {
                return cfg.getEnabledTools();
              }
        - id: ConfigManager.addEnabledToolsObs
          type: MethodDeclaration
          code: |2
              public void addEnabledToolsObs(Consumer<String[]> obs, boolean initialize) {
                enabledToolsObs.add(obs);
                if (initialize)
                  obs.accept(cfg.getEnabledTools());
              }
        - id: ConfigManager.getCapabilities
          type: MethodDeclaration
          code: |2
              public Capabilities getCapabilities() {
                return cfg.model.cap;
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
        - id: ConfigManager.updateEnabledModels
          type: MethodDeclaration
          code: |2
              private void updateEnabledModels(String[] keys) {
                List<Model> avail = new ArrayList<Model>();
                for (String key : keys) for (KeyPattern pattern : KeyPattern.values()) if (pattern.matches(key))
                  for (Model mod : resolverRegistry.resolve(pattern, key)) if (!avail.contains(mod))
                    avail.add(mod);
                enabledModels = avail.toArray(new Model[0]);
                if (!avail.contains(cfg.model) && !avail.isEmpty())
                  setModel(avail.get(0));
                enabledModelsObs.forEach(c -> c.accept(enabledModels));
                if (cfg.model != null)
                  enabledProfiles = cfg.model.cap.getAgentProfiles();
                enabledProfilesObs.forEach(c -> c.accept(enabledProfiles));
              }
```
/answer 1bbb-67-66 allow
ReasoningToken: 64
Control Request:
```yaml
id: 1bbb-69-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: setEnabledTools|enabledTools
    file_include_mask:
    - '*.java'
    limit: 50
  reason: "Stelle finden, an der aktivierte Tools beim Modell-/Profilwechsel zurückgesetzt werden"
```
/answer 1bbb-69-0 allow
Control Request:
```yaml
id: 1bbb-6b-69
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/core/ConfigManager.java
          matches:
          - "private List<Consumer<String[]>> enabledToolsObs = new ArrayList<>();"
          - enabledToolsObs.clear();
          - enabledToolsObs.forEach(c -> c.accept(cfg.getEnabledTools()));
          - "public void setEnabledTools(String[] enabledTools) {"
          - "if (Arrays.equals(cfg.getEnabledTools(), enabledTools))"
          - cfg.setEnabledTools(enabledTools);
          - enabledToolsObs.forEach(c -> c.accept(enabledTools));
          - enabledToolsObs.add(obs);
        - path: xy/ai/conscious/core/SessionConfig.java
          matches:
          - "public String[] enabledTools = new String[0];"
          - this.enabledTools = other.enabledTools;
          - return enabledTools;
          - "public void setEnabledTools(String[] enabledTools) {"
          - this.enabledTools = enabledTools;
        - path: xy/ai/workbench/MementoConverter.java
          matches:
          - snap.enabledTools = cfg.getEnabledTools();
          - "public String[] enabledTools;"
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          matches:
          - if (snap.enabledTools != null)
          - cm.setEnabledTools(snap.enabledTools);
        - path: xy/ai/workbench/view/session/PresetsTab.java
          matches:
          - "cfg.setEnabledTools(new String[0]);"
          - cfg.setEnabledTools(preset.tools);
        - path: xy/ai/workbench/view/session/ToolsTab.java
          matches:
          - "toolsTable = new MultiSelectTable(comp, () -> cfg.setEnabledTools(toolsTable.getSelection()));"
```
/answer 1bbb-6b-69 allow
Control Request:
```yaml
id: 1bbb-6f-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session/ToolsTab.java
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session/ToolsTab.java
    regexp: Obs|setSelection|setItems|setInput
  reason: "ToolsTab lesen, um zu sehen wie Tools beim Modellwechsel gesetzt/entfernt werden"
```
/answer 1bbb-6f-0 allow
Control Request:
```yaml
id: 1bbb-71-6f
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session/ToolsTab.java
        nodes:
        - id: hlGXE3|06lsi9
          excert: import java.util.Arrays;
        - id: ToolsTab
          excert: "/**  * \"Tools\" tab: multi-select list of tools enabled for the current model.  …"
          docstring: "\"Tools\" tab: multi-select list of tools enabled for the current model."
          children:
          - id: ToolsTab.2HWhSr|CcAzu4
            excert: private MultiSelectTable toolsTable;
          - id: ToolsTab.create
            excert: "public void create(TabFolder instr, ConfigManager cfg)"
          - id: ToolsTab.getSelection
            excert: "public String[] getSelection()"
          - id: ToolsTab.setSelection
            excert: "public void setSelection(String[] items)"
          - id: ToolsTab.clear
            excert: public void clear()
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session/ToolsTab.java
        nodes:
        - id: ToolsTab.create
          code: |2
              public void create(TabFolder instr, ConfigManager cfg) {
                TabItem toolSel = new TabItem(instr, SWT.NONE);
                toolSel.setText("Tools");
                Composite comp = new Composite(instr, SWT.NONE);
                comp.setLayout(new GridLayout());
                GridData ldat3 = new GridData(SWT.FILL, SWT.FILL, true, true);
                ldat3.heightHint = 100;
                comp.setLayoutData(ldat3);
                toolSel.setControl(comp);
                toolsTable = new MultiSelectTable(comp, () -> cfg.setEnabledTools(toolsTable.getSelection()));
                GridData gridData = new GridData(SWT.FILL, SWT.FILL, true, true);
                gridData.widthHint = 1;
                gridData.heightHint = 100;
                toolsTable.setLayoutData(gridData);
                cfg.addModelObs(m -> {
                  if (m != null)
                    toolsTable.setItems(m.cap.getTools());
                }, true);
                cfg.addEnabledToolsObs(t -> {
                  if (!Arrays.equals(toolsTable.getSelection(), t))
                    toolsTable.setSelection(t);
                }, true);
              }
        - id: ToolsTab.setSelection
          code: |2
              @Override
              public void setSelection(String[] items) {
                toolsTable.setSelection(items);
              }
```
/answer 1bbb-71-6f allow
ReasoningToken: 228
Control Request:
```yaml
id: 1bbb-76-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: class MultiSelectTable
    file_include_mask:
    - '*.java'
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
    regexp: enabledTools|setModel
  reason: MultiSelectTable setItems/setSelection-Verhalten prüfen
```
/answer 1bbb-76-0 allow
Control Request:
```yaml
id: 1bbb-77-76
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/view/MultiSelectTable.java
          matches:
          - "public class MultiSelectTable implements Clearable {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
        nodes:
        - id: SessionConfig.mTH3PM|rWufSN
          code: |2
              public String keys = "dummy";
              public Long maxOutputTokens = 128000L;
              public Double temperature = 0d;
              public Double topP = 0.1d;
              public Model model = Model.MCP_TOOLS;
              public AgentProfile profile;
              public String[] systemPrompt = new String[] { //
              "Answer very short and precise", //
              "Be objective and neutral", //
              "Don't repeat the input", //
              "Don't ask follow-up questions", //
              "#Use $ Markdown inline Latex syntax for math formulas", "#keep the input language", "#For generated code use english language", "#Replace all mathematical symbols and formulas in the input with a $ Latex inline syntax without changing or adding to the text." };
              public OutputMode ouputMode = OutputMode.Append;
              public boolean[] inputModes = new boolean[InputMode.values().length];
              public Reasoning reasoning = Reasoning.minimal;
              public CacheMode cacheMode = CacheMode.Default;
              public Integer reasoningBudget = -1;
              public String freeText;
              public String[] enabledTools = new String[0];
        - id: SessionConfig.SessionConfig_2
          code: |2
              public SessionConfig(SessionConfig other) {
                this.keys = other.keys;
                this.maxOutputTokens = other.maxOutputTokens;
                this.temperature = other.temperature;
                this.topP = other.topP;
                this.model = other.model;
                this.profile = other.profile;
                this.systemPrompt = other.systemPrompt != null ? other.systemPrompt.clone() : null;
                this.ouputMode = other.ouputMode;
                this.inputModes = other.inputModes.clone();
                this.reasoning = other.reasoning;
                this.cacheMode = other.cacheMode;
                this.reasoningBudget = other.reasoningBudget;
                this.freeText = other.freeText;
                this.enabledTools = other.enabledTools;
                this.ruleSettings = RuleSettings.copyOf(other.ruleSettings);
              }
        - id: SessionConfig.setModel
          code: |2
              public void setModel(Model model) {
                this.model = model;
              }
        - id: SessionConfig.getEnabledTools
          code: |2
              public String[] getEnabledTools() {
                return enabledTools;
              }
        - id: SessionConfig.setEnabledTools
          code: |2
              public void setEnabledTools(String[] enabledTools) {
                this.enabledTools = enabledTools;
              }
```
/answer 1bbb-77-76 allow
Thinking:
ConfigManager.setModel gar nicht die Tools; das Zurücksetzen kommt vermutlich aus dem Model-Observer in ToolsTab, der toolsTable.setItems aufruft. Ich prüfe als Nächstes MultiSelectTable.


ReasoningToken: 21
Control Request:
```yaml
id: 1bbb-7b-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/MultiSelectTable.java
    regexp: setItems|setSelection|getSelection
    node_type: MethodDeclaration
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: "String\\[\\] getTools\\("
    file_include_mask:
    - '*.java'
  reason: "Prüfen, ob setItems die Auswahl verwirft und wie die Selektion gesetzt wird"
```
/answer 1bbb-7b-0 allow
Control Request:
```yaml
id: 1bbb-7c-7b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/conscious/model/Capabilities.java
          matches:
          - "public String[] getTools() {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/MultiSelectTable.java
        nodes:
        - id: MultiSelectTable.onKeyDown
          type: MethodDeclaration
          code: |2
              private void onKeyDown(Event e) {
                if (e.character != ' ')
                  return;
                int idx = marker ? table.getSelectionIndex() : cursor;
                if (idx >= 0) {
                  click(idx, 0);
                  e.doit = false;
                }
              }
        - id: MultiSelectTable.onNativeSelection
          type: MethodDeclaration
          code: |2
              private void onNativeSelection(Event e) {
                int idx = e.item instanceof TableItem ? table.indexOf((TableItem) e.item) : table.getSelectionIndex();
                if (idx >= 0)
                  cursor = idx;
                table.deselectAll();
              }
        - id: MultiSelectTable.setItems
          type: MethodDeclaration
          code: |2
              public void setItems(String[] items) {
                table.setRedraw(false);
                try {
                  table.removeAll();
                  anchor = -1;
                  cursor = -1;
                  baseline = null;
                  if (items != null)
                    for (String text : items) {
                      TableItem item = new TableItem(table, SWT.NONE);
                      item.setText(textIndex(), text);
                      item.setData(Boolean.FALSE);
                      render(item);
                    }
                  layoutColumns();
                } finally {
                  table.setRedraw(true);
                }
              }
        - id: MultiSelectTable.getSelection
          type: MethodDeclaration
          code: |2
              public String[] getSelection() {
                return java.util.Arrays.stream(getSelectionIndices()).mapToObj(i -> table.getItem(i).getText(textIndex())).toArray(String[]::new);
              }
        - id: MultiSelectTable.getSelectionIndices
          type: MethodDeclaration
          code: |2
              public int[] getSelectionIndices() {
                return java.util.stream.IntStream.range(0, table.getItemCount()).filter(i -> isOn(table.getItem(i))).toArray();
              }
        - id: MultiSelectTable.setSelectionIndices
          type: MethodDeclaration
          code: |2
              public void setSelectionIndices(int[] indices) {
                java.util.Set<Integer> on = new java.util.HashSet<>();
                if (indices != null)
                  for (int i : indices) on.add(i);
                apply(on);
              }
        - id: MultiSelectTable.setSelection
          type: MethodDeclaration
          code: |2
              public void setSelection(String[] items) {
                java.util.List<String> all = java.util.Arrays.asList(getItems());
                java.util.Set<Integer> on = new java.util.HashSet<>();
                if (items != null)
                  for (String item : items) {
                    int idx = all.indexOf(item);
                    if (idx >= 0)
                      on.add(idx);
                  }
                apply(on);
              }
```
/answer 1bbb-7c-7b allow
ReasoningToken: 206
Control Request:
```yaml
id: 1bbb-7d-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Capabilities.java
    name: getTools
  reason: Rückgabewert von Capabilities.getTools prüfen (null-Fall)
```
/answer 1bbb-7d-0 allow
Control Request:
```yaml
id: 1bbb-7e-7d
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Capabilities.java
        nodes:
        - id: Capabilities.getTools
          code: "\tpublic String[] getTools() {\n\t\treturn tools;\n\t}\n"
```
/answer 1bbb-7e-7d allow
Thinking:
Die Ursache ist klar: `MultiSelectTable.setItems` setzt beim Modellwechsel alle Einträge neu und abgewählt. Ich passe `ConfigManager.setModel` an, damit aktivierte Tools erhalten bleiben, und stelle die Auswahl in `ToolsTab` nach `setItems` wieder her.


Control Request:
```yaml
id: 1bbb-84-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    id: ConfigManager.setModel
    old_text: |2-
            setCacheMode(cacheModes.length > 0 ? cacheModes[0] : CacheMode.Default);
          modelObs
    new_text: |2-
            setCacheMode(cacheModes.length > 0 ? cacheModes[0] : CacheMode.Default);
          retainAvailableTools();
          modelObs
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/session/ToolsTab.java
    id: ToolsTab.create
    old_text: |2-
            if (m != null)
              toolsTable.setItems(m.cap.getTools());
    new_text: |2-
            if (m != null) {
              toolsTable.setItems(m.cap.getTools());
              toolsTable.setSelection(cfg.getEnabledTools());
            }
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    id: ConfigManager.setModel
    position: after
    source: |2

        /**
         * Keeps only those enabled tools that are still offered by the current model,
         * so a model switch does not discard tools that remain available.
         */
        private void retainAvailableTools() {
          String[] enabled = cfg.getEnabledTools();
          if (enabled == null || enabled.length == 0)
            return;
          String[] avail = getCapabilities().getTools();
          List<String> availList = avail != null ? Arrays.asList(avail) : List.of();
          setEnabledTools(Arrays.stream(enabled).filter(availList::contains).toArray(String[]::new));
        }
  reason: "Aktivierte Tools beim Modellwechsel auf die beim neuen Modell verfügbaren filtern, statt sie zu verlieren; UI-Auswahl nach dem Neubefüllen wiederherstellen"
```
/answer 1bbb-84-0 allow
Control Request:
```yaml
id: 1bbb-87-0
tool: run_command
arguments:
  items:
  - id: test
    cwd: /home/user/xyan/xy.ai.workbench
  - id: runTests
    cwd: /home/user/xyan/xy.ai.workbench/connector
  reason: Änderungen kompilieren und Tests ausführen
```
/answer 1bbb-87-0 allow
Control Request:
```yaml
id: 1bbb-91-87
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (440 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261205-194946.log)
        OK: 27 tests passed
    - index: 1
      stdout: |
        OK: 59 tests passed
```
/answer 1bbb-91-87 allow
Result Stats: id=dfa57090-8d8f-433e-9a37-0a497f2a8263, total: 26095, in: 18, out: 4269, reason: 98, read: 120476, write: 21808, start: 1796496637393, end: 1796496644439, time: 7031, total: 102967, io: 0, control: 15, sent: 0, recv: 121
ReasoningToken: 98
Aktivierte Tools bleiben beim Modellwechsel jetzt erhalten, wenn das neue Modell sie auch anbietet. Nur Tools, die es beim neuen Modell nicht gibt, werden entfernt. Build und Tests laufen durch (Workbench 27, Connector 59). Den Modellwechsel selbst habe ich nicht in der Oberfläche ausprobiert, und einen eigenen Test dafür gibt es noch nicht.

**Ursache:** `ConfigManager.setModel` hat die Tools nie angefasst. Gelöscht wurden sie im Tools-Tab (`ToolsTab`): Bei einem Modellwechsel füllt `toolsTable.setItems(...)` die Liste neu, und dabei sind alle Einträge abgewählt. Die Einstellung selbst hatte die Tools also noch, nur die Anzeige nicht mehr. Dadurch passten die beiden nicht mehr zusammen.

**Änderungen:**
1. **`connector/.../ConfigManager.java`**: Neue Methode `retainAvailableTools()`. `setModel` ruft sie auf, bevor die Model-Observer benachrichtigt werden. Sie behält nur die aktivierten Tools, die in `getCapabilities().getTools()` des neuen Modells vorkommen, und setzt das Ergebnis über `setEnabledTools(...)`.
2. **`src/.../view/session/ToolsTab.java`**: Nach `toolsTable.setItems(...)` wird die Auswahl mit `cfg.getEnabledTools()` wiederhergestellt. So zeigt die Tabelle nach dem Wechsel dieselben Tools wie die Einstellung.

Soll ich einen Test für `retainAvailableTools` im Connector anlegen?
Ja
SystemInit:  id=dfa57090-8d8f-433e-9a37-0a497f2a8263, cwd=/home/user/xyan/xy.ai.workbench, model=claude-opus-5-5
Control Request:
```yaml
id: 1bbb-94-0
tool: list
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/connector/test
    pattern: \.java$
  reason: "Vorhandene Connector-Tests finden, um Konventionen zu übernehmen"
```
/answer 1bbb-94-0 allow
Control Request:
```yaml
id: 1bbb-95-94
result:
  structuredContent:
    results:
    - path: /home/user/xyan/xy.ai.workbench/connector/test
      entries: No entries
```
/answer 1bbb-95-94 allow
ReasoningToken: 40
Control Request:
```yaml
id: 1bbb-96-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test
    pattern: new ConfigManager|new Capabilities|new Model\(
    file_include_mask:
    - '*.java'
    limit: 30
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model
    pattern: public (Capabilities|Model)\(|tools\s*=|class Model|record Model
    file_include_mask:
    - '*.java'
    limit: 30
  reason: Konstruktion von Model/Capabilities und ConfigManager in Tests verstehen
```
/answer 1bbb-96-0 allow
Control Request:
```yaml
id: 1bbb-97-96
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model
        matches:
        - path: Capabilities.java
          matches:
          - "private String[] tools = new String[0];"
          - this.tools = tools;
        - path: Model.java
          matches:
          - "public class Model {"
          - "public Model(String apiName, String displayName, Capabilities cap) {"
          - "public Model(String apiName, Capabilities cap) {"
        - path: ModelMessage.java
          matches:
          - "public record ModelMessage(Kind kind, String text) {"
        - path: resolver/ModelFilter.java
          matches:
          - "public final class ModelFilter {"
        - path: resolver/ModelHttpCache.java
          matches:
          - "public class ModelHttpCache {"
        - path: resolver/ModelResolverRegistry.java
          matches:
          - "public class ModelResolverRegistry implements IConnectObserver {"
          - "tools = loaded != null ? loaded : new String[0];"
          - tools = sorted;
        - path: resolver/ModelsDevCatalog.java
          matches:
          - "public final class ModelsDevCatalog {"
```
/answer 1bbb-97-96 allow
ReasoningToken: 50
Control Request:
```yaml
id: 1bbb-98-0
tool: list
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/connector
    recursive: false
  - path: /home/user/xyan/xy.ai.workbench/test
    style: hierarchical
  reason: "Verzeichnisstruktur des Connector-Testordners prüfen (Filter ergab nichts, obwohl 59 Tests laufen)"
```
/answer 1bbb-98-0 allow
Control Request:
```yaml
id: 1bbb-99-98
result:
  structuredContent:
    results:
    - path: /home/user/xyan/xy.ai.workbench/connector
      entries: No entries
    - path: /home/user/xyan/xy.ai.workbench/test
      entries:
      - "./xy/ai/workbench/eclipse/":
        - ConfigManagerAdapterTest.java
```
/answer 1bbb-99-98 allow
ReasoningToken: 47
Control Request:
```yaml
id: 1bbb-9b-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test
    pattern: '@Test'
    file_include_mask:
    - '*.java'
    limit: 10
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    regexp: import|new ConfigManager|new Model|new Capabilities|MCPClient|IFileCache|@Before|class
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Capabilities.java
    regexp: tools|Capabilities\(
  reason: "Connector-Testklassen über Suche finden, da das Listing leer ist"
```
/answer 1bbb-9b-0 allow
Control Request:
```yaml
id: 1bbb-9c-9b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
        nodes:
        - id: eqSKDL|zfetiB
          code: |
            import static org.junit.jupiter.api.Assertions.assertEquals;
            import static org.junit.jupiter.api.Assertions.assertNotNull;
            import static org.junit.jupiter.api.Assertions.assertNull;
            import static org.junit.jupiter.api.Assertions.assertTrue;
            import java.io.File;
            import java.lang.reflect.Method;
            import java.lang.reflect.Proxy;
            import java.nio.file.Path;
            import java.util.ArrayList;
            import java.util.HashMap;
            import java.util.List;
            import java.util.Map;
            import java.util.function.Consumer;
            import org.eclipse.core.resources.IFile;
            import org.eclipse.core.runtime.IPath;
            import org.eclipse.ui.IFileEditorInput;
            import org.eclipse.ui.IMemento;
            import org.eclipse.ui.texteditor.ITextEditor;
            import org.junit.jupiter.api.BeforeEach;
            import org.junit.jupiter.api.Test;
            import org.junit.jupiter.api.io.TempDir;
            import xy.ai.conscious.api.ext.IFileCache;
            import xy.ai.conscious.connector.mcp.MCPClient;
            import xy.ai.conscious.core.AgentProfile;
            import xy.ai.conscious.core.OutputMode;
        - id: lM42UG|x11dxH
          code: |
            import xy.ai.conscious.model.CacheMode;
            import xy.ai.conscious.model.Capabilities;
            import xy.ai.conscious.model.Model;
            import xy.ai.conscious.model.Model.KeyPattern;
            import xy.ai.conscious.model.Reasoning;
            import xy.ai.workbench.ActiveEditorListener;
            import java.nio.file.Files;
            import org.eclipse.ui.IWorkbench;
            import org.eclipse.ui.IWorkbenchListener;
            import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
        - id: ConfigManagerAdapterTest
          excert: "/**  * Tests the editor dependent configuration handling of  * {"
          docstring: Tests the editor dependent configuration handling of
          children:
          - id: ConfigManagerAdapterTest.ueZ5kV|ZbmqyY
            code: |2
                private static final Model MODEL = new Model("test-model", "Test Model", new Capabilities().key(KeyPattern.Misc).reasonings(Reasoning.low, Reasoning.high).outTokens(100, 1000).budget(10, 100).tempMax(1.0).agentProfiles(AgentProfile.code, AgentProfile.basic).cacheMode(CacheMode.Minutes_5, CacheMode.Disabled));
                private static final String EDITOR_A = "/project/A.java";
                private static final String EDITOR_B = "/project/B.java";
          - id: ConfigManagerAdapterTest.CapturingListener
            code: |2
                private static class CapturingListener extends ActiveEditorListener {
                  Consumer<ITextEditor> observer;

                  @Override
                  public void addTextEditorObserver(Consumer<ITextEditor> obs) {
                    this.observer = obs;
                  }
                }
          - id: ConfigManagerAdapterTest.NoopClient
            code: |2
                private static class NoopClient extends MCPClient {

                  @Override
                  public void addConnectObserver(IConnectObserver observer) {
                  }
                }
          - id: ConfigManagerAdapterTest.setUp
            code: |2
                @BeforeEach
                void setUp(@TempDir Path tmp) {
                  this.tmp = tmp;
                  listener = new CapturingListener();
                  cm = newAdapter(listener);
                  cm.setModel(MODEL);
                }
          - id: ConfigManagerAdapterTest.newAdapter
            code: |2
                private ConfigManagerAdapter newAdapter(CapturingListener l) {
                  IFileCache cache = new IFileCache() {

                    @Override
                    public File getFile(String fileName) {
                      return new File(tmp.toFile(), fileName);
                    }
                  };
                  return new ConfigManagerAdapter(l, new NoopClient(), cache);
                }
          - id: ConfigManagerAdapterTest.editor
            code: |2
                private static ITextEditor editor(String fullPath) {
                  IFile file = null;
                  if (fullPath != null) {
                    IPath path = proxy(IPath.class, (p, m, a) -> m.getName().equals("toString") ? fullPath : objectMethod(p, m, a));
                    file = proxy(IFile.class, (p, m, a) -> m.getName().equals("getFullPath") ? path : objectMethod(p, m, a));
                  }
                  IFile f = file;
                  IFileEditorInput input = proxy(IFileEditorInput.class, (p, m, a) -> m.getName().equals("getFile") ? f : objectMethod(p, m, a));
                  return proxy(ITextEditor.class, (p, m, a) -> m.getName().equals("getEditorInput") ? input : objectMethod(p, m, a));
                }
          - id: ConfigManagerAdapterTest.memento
            code: |2
                private static IMemento memento() {
                  Map<String, String> strings = new HashMap<>();
                  Map<String, IMemento> children = new HashMap<>();
                  return proxy(IMemento.class, (p, m, a) -> {
                    switch(m.getName()) {
                      case "createChild":
                        IMemento child = memento();
                        children.put((String) a[0], child);
                        return child;
                      case "getChild":
                        return children.get(a[0]);
                      case "putString":
                        strings.put((String) a[0], (String) a[1]);
                        return null;
                      case "getString":
                        return strings.get(a[0]);
                      default:
                        return objectMethod(p, m, a);
                    }
                  });
                }
          - id: ConfigManagerAdapterTest.attachShutdownListener
            code: |2
                private List<IWorkbenchListener> attachShutdownListener(ConfigManagerAdapter adapter) {
                  List<IWorkbenchListener> listeners = new ArrayList<>();
                  IWorkbench workbench = proxy(IWorkbench.class, (p, m, a) -> {
                    if (m.getName().equals("addWorkbenchListener")) {
                      listeners.add((IWorkbenchListener) a[0]);
                      return null;
                    }
                    return objectMethod(p, m, a);
                  });
                  adapter.attachShutdownListener(workbench);
                  adapter.attachShutdownListener(workbench);
                  return listeners;
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Capabilities.java
        nodes:
        - id: Capabilities.46koko|ZSekDr
          code: "\tprivate boolean supportTemperature = false;\n\tprivate boolean supportReasoningTemperature = false;\n\tprivate boolean supportTopP = false;\n\tprivate boolean supportReasoningTopP = false;\n\tprivate boolean supportMaxToken = true;\n\tprivate boolean supportBatch = true;\n\tprivate Reasoning[] reasonings = Reasoning.values();\n\tprivate int rsnBudgetMin = 0;\n\tprivate int rsnBudgetMax = 32768;\n\tprivate int outTknMin = 0;\n\tprivate int outTknMax = 128000; // max for gpt5\n\tprivate double toppMin = 0d;\n\tprivate double toppMax = 1d;\n\tprivate double tempMin = 0d;\n\tprivate double tempMax = 2d;\n\tprivate KeyPattern keyPattern;\n\tprivate AgentProfile[] agentProfiles = new AgentProfile[0];\n\tprivate String[] tools = new String[0];\n\tprivate CacheMode[] cacheMode = new CacheMode[0];\n"
        - id: Capabilities.tools
          code: "\tpublic Capabilities tools(String[] tools) {\n\t\tthis.tools = tools;\n\t\treturn this;\n\t}\n"
        - id: Capabilities.getTools
          code: "\tpublic String[] getTools() {\n\t\treturn tools;\n\t}\n"
```
/answer 1bbb-9c-9b allow
ReasoningToken: 514
Control Request:
```yaml
id: 1bbb-9d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: interface IConnectObserver|public SessionConfig\(\)|public MCPClient\(
    file_include_mask:
    - '*.java'
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    text: IConnectObserver;
  reason: Paket von IConnectObserver und SessionConfig-Konstruktoren für den Test ermitteln
```
/answer 1bbb-9d-0 allow
Control Request:
```yaml
id: 1bbb-9e-9d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/conscious/connector/mcp/MCPClient.java
          matches:
          - "public interface IConnectObserver {"
        - path: xy/ai/conscious/core/SessionConfig.java
          matches:
          - "public SessionConfig() {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
        nodes: []
```
/answer 1bbb-9e-9d allow
Text:
 Ich lege den Test im Paket `xy.ai.conscious.core` an. Dort kann er `cfg` direkt setzen und muss `applyConfig` nicht aufrufen, das sonst die Modellauflösung über Keys anstoßen würde.
Control Request:
```yaml
id: 1bbb-9f-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerToolsTest.java
    source: |
      package xy.ai.conscious.core;

      import static org.junit.jupiter.api.Assertions.assertArrayEquals;

      import java.io.File;
      import java.nio.file.Path;
      import java.util.ArrayList;
      import java.util.List;
      import org.junit.jupiter.api.BeforeEach;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;
      import xy.ai.conscious.api.ext.IFileCache;
      import xy.ai.conscious.connector.mcp.MCPClient;
      import xy.ai.conscious.model.Capabilities;
      import xy.ai.conscious.model.Model;

      /**
       * Tests that enabled tools survive a model switch as far as the new model
       * still offers them.
       */
      class ConfigManagerToolsTest {

        private static class NoopClient extends MCPClient {

          @Override
          public void addConnectObserver(IConnectObserver observer) {
          }
        }

        private ConfigManager cm;

        @BeforeEach
        void setUp(@TempDir Path tmp) {
          IFileCache cache = new IFileCache() {

            @Override
            public File getFile(String fileName) {
              return new File(tmp.toFile(), fileName);
            }
          };
          cm = new ConfigManager(new NoopClient(), cache);
          cm.cfg = new SessionConfig();
        }

        private static Model model(String name, String... tools) {
          return new Model(name, new Capabilities().tools(tools));
        }

        @Test
        void keepsToolsAvailableInNewModel() {
          cm.setModel(model("a", "read", "write", "search"));
          cm.setEnabledTools(new String[] { "read", "search" });

          cm.setModel(model("b", "search", "read", "run"));

          assertArrayEquals(new String[] { "read", "search" }, cm.getEnabledTools());
        }

        @Test
        void dropsToolsMissingInNewModel() {
          cm.setModel(model("a", "read", "write", "search"));
          cm.setEnabledTools(new String[] { "read", "write", "search" });

          cm.setModel(model("b", "write"));

          assertArrayEquals(new String[] { "write" }, cm.getEnabledTools());
        }

        @Test
        void dropsAllToolsIfNewModelHasNone() {
          cm.setModel(model("a", "read"));
          cm.setEnabledTools(new String[] { "read" });

          cm.setModel(model("b"));

          assertArrayEquals(new String[0], cm.getEnabledTools());
        }

        @Test
        void notifiesObserverWithRetainedTools() {
          cm.setModel(model("a", "read", "write"));
          cm.setEnabledTools(new String[] { "read", "write" });
          List<String[]> seen = new ArrayList<>();
          cm.addEnabledToolsObs(seen::add, false);

          cm.setModel(model("b", "read"));

          assertArrayEquals(new String[] { "read" }, seen.get(seen.size() - 1));
        }
      }
  reason: Connector-Test für das Beibehalten aktivierter Tools beim Modellwechsel anlegen (vom User angefordert)
```
/answer 1bbb-9f-0 allow
ReasoningToken: 37
Control Request:
```yaml
id: 1bbb-a2-0
tool: run_command
arguments:
  items:
  - id: runTests
    cwd: /home/user/xyan/xy.ai.workbench/connector
  reason: Neuen Connector-Test ausführen
```
/answer 1bbb-a2-0 allow
Control Request:
```yaml
id: 1bbb-a4-a2
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 63 tests passed
```
/answer 1bbb-a4-a2 allow
Result Stats: id=dfa57090-8d8f-433e-9a37-0a497f2a8263, total: 39368, in: 30, out: 8708, reason: 74, read: 268895, write: 30630, start: 1796496805501, end: 1796496813148, time: 7594, total: 187423, io: 0, control: 53, sent: 0, recv: 133
ReasoningToken: 74
Der Test ist angelegt und läuft: Der Connector hat jetzt 63 statt 59 Tests, alle grün.

**Neue Datei:** `connector/test/xy/ai/conscious/core/ConfigManagerToolsTest.java`

Sie enthält vier Fälle:
- **`keepsToolsAvailableInNewModel`**: Tools, die das neue Modell auch hat, bleiben aktiviert, in der bisherigen Reihenfolge.
- **`dropsToolsMissingInNewModel`**: Tools, die das neue Modell nicht hat, werden entfernt, der Rest bleibt.
- **`dropsAllToolsIfNewModelHasNone`**: Hat das neue Modell keine Tools, ist die Liste danach leer.
- **`notifiesObserverWithRetainedTools`**: Der Observer für aktivierte Tools bekommt die gefilterte Liste.

**Gut zu wissen:**
- Der Test liegt im selben Paket wie `ConfigManager` und setzt `cfg` direkt. Dadurch umgeht er `applyConfig`, das sonst über die Keys Modelle auflösen würde.
- Der erste Fall wäre auch ohne die Änderung grün gewesen, weil die Einstellung die Tools schon vorher behalten hat. Die anderen drei prüfen das neue Herausfiltern und wären ohne die Änderung fehlgeschlagen.
- Ob der Tools-Tab die Auswahl wieder anzeigt (`ToolsTab`), prüft der Test nicht, das ist Oberflächencode.
- Die Werkzeuge zum Auflisten und Durchsuchen haben unter `connector/test` keine Dateien gefunden, obwohl dort 59 Tests laufen. Ich konnte mich deshalb nicht an bestehenden Connector-Tests orientieren und habe mich am Aufbau von `ConfigManagerAdapterTest` aus dem Workbench-Projekt ausgerichtet.
