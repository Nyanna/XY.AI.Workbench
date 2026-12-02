Prüfe ob der Tests `/home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java` von `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java` ausreichend ist. Prüft er auch den Editorwechsel un die Default Config speicherung?

[include](/home/user/xyan/xy.ai.workbench/connector/project/index.md)
SystemInit:  id=55b58d54-5d3c-4710-ab31-7ae67759ffa3, cwd=/home/user/xyan/xy.ai.workbench/connector, model=claude-sonnet-5-5
Control Request:
```yaml
id: ff50-114-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
  - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
  reason: Struktur von ConfigManager und seinem Test erfassen
```
/answer ff50-114-0 allow
Control Request:
```yaml
id: ff50-115-114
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
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
        nodes:
        - id: 7ehD8w|Bmsnd1
          excert: import static org.junit.jupiter.api.Assertions.assertArrayEquals;
        - id: jrMhgY|cEcsr6
          excert: import xy.ai.conscious.model.Capabilities;
        - id: ConfigManagerTest
          excert: "class ConfigManagerTest {"
          children:
          - id: ConfigManagerTest.mnE8E2|1kFE20
            excert: private static final Model MODEL = new //
          - id: ConfigManagerTest.CapturingClient
            excert: /**  * Records the observers the ConfigManager registers at the MCP client.  */…
            docstring: Records the observers the ConfigManager registers at the MCP client.
            children:
            - id: ConfigManagerTest.CapturingClient.gY2akc|tKXWiV
              excert: final List<IConnectObserver> observers = new ArrayList<>();
            - id: ConfigManagerTest.CapturingClient.addConnectObserver
              excert: public void addConnectObserver(IConnectObserver observer)
          - id: ConfigManagerTest.CountingConfigManager
            excert: /**  * Counts calls of the copy-on-write hook.  */ private static class Countin…
            docstring: Counts calls of the copy-on-write hook.
            children:
            - id: ConfigManagerTest.CountingConfigManager.RqMFpE|qkod1v
              excert: int ownConfigCalls;
            - id: ConfigManagerTest.CountingConfigManager.CountingConfigManager
              excert: "CountingConfigManager(MCPClient client, xy.ai.conscious.api.ext.IFileCache cach…"
            - id: ConfigManagerTest.CountingConfigManager.ensureOwnConfig
              excert: protected void ensureOwnConfig()
          - id: ConfigManagerTest.cacheIn
            excert: private static xy.ai.conscious.api.ext.IFileCache cacheIn(File dir)
            docstring: File cache storing everything below the given directory (never the real tmp dir…
          - id: ConfigManagerTest.LLRgCg|NcvoOP
            excert: private CapturingClient client;
          - id: ConfigManagerTest.setUp
            excert: void setUp(@TempDir Path tmp)
          - id: ConfigManagerTest.constructor_registersModelResolverAsConnectObserver
            excert: void constructor_registersModelResolverAsConnectObserver()
          - id: ConfigManagerTest.applyConfig_notifiesObserversWithValuesOfNewConfig
            excert: void applyConfig_notifiesObserversWithValuesOfNewConfig()
          - id: ConfigManagerTest.applyConfig_sameInstanceAgain_isIgnored
            excert: void applyConfig_sameInstanceAgain_isIgnored()
          - id: ConfigManagerTest.applyConfig_withoutKeys_resultsInNoEnabledModels
            excert: void applyConfig_withoutKeys_resultsInNoEnabledModels()
          - id: ConfigManagerTest.addObserver_initializeTrue_deliversCurrentValueImmediately
            excert: void addObserver_initializeTrue_deliversCurrentValueImmediately()
          - id: ConfigManagerTest.addObserver_initializeFalse_deliversNothingImmediately
            excert: void addObserver_initializeFalse_deliversNothingImmediately()
          - id: ConfigManagerTest.clearObserver_stopsAllNotifications
            excert: void clearObserver_stopsAllNotifications()
          - id: ConfigManagerTest.setModel_alignsDependentSettingsToCapabilities
            excert: void setModel_alignsDependentSettingsToCapabilities()
          - id: ConfigManagerTest.setModel_withoutProfilesAndCacheModes_fallsBackToDefaults
            excert: void setModel_withoutProfilesAndCacheModes_fallsBackToDefaults()
          - id: ConfigManagerTest.setModel_updatesEnabledProfiles
            excert: void setModel_updatesEnabledProfiles()
          - id: ConfigManagerTest.setModel_notifiesModelObserverOnlyOnChange
            excert: void setModel_notifiesModelObserverOnlyOnChange()
          - id: ConfigManagerTest.getReasonings_returnsNamesOfModelReasonings
            excert: void getReasonings_returnsNamesOfModelReasonings()
          - id: ConfigManagerTest.getCapabilities_belongToCurrentModel
            excert: void getCapabilities_belongToCurrentModel()
          - id: ConfigManagerTest.setTemperature_isClampedToCapabilities
            excert: void setTemperature_isClampedToCapabilities()
          - id: ConfigManagerTest.setTemperature_changeBelowTolerance_isIgnored
            excert: void setTemperature_changeBelowTolerance_isIgnored()
          - id: ConfigManagerTest.setTemperature_changeAboveTolerance_isApplied
            excert: void setTemperature_changeAboveTolerance_isApplied()
          - id: ConfigManagerTest.setTopP_isClampedAndToleranceIsRespected
            excert: void setTopP_isClampedAndToleranceIsRespected()
          - id: ConfigManagerTest.setMaxOutputTokens_isClampedToCapabilities
            excert: void setMaxOutputTokens_isClampedToCapabilities()
          - id: ConfigManagerTest.setReasoningBudget_isClampedToCapabilities
            excert: void setReasoningBudget_isClampedToCapabilities()
          - id: ConfigManagerTest.setReasoning_notifiesOnlyOnChange
            excert: void setReasoning_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setCacheMode_notifiesOnlyOnChange
            excert: void setCacheMode_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setProfile_notifiesOnlyOnChange
            excert: void setProfile_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setOuputMode_notifiesOnlyOnChange
            excert: void setOuputMode_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setEnabledTools_comparesByContent
            excert: void setEnabledTools_comparesByContent()
          - id: ConfigManagerTest.setSystemPrompt_notifiesPromptAndInputModeObservers
            excert: void setSystemPrompt_notifiesPromptAndInputModeObservers()
          - id: ConfigManagerTest.setSystemFree_notifiesFreeTextAndInputModeObservers
            excert: void setSystemFree_notifiesFreeTextAndInputModeObservers()
          - id: ConfigManagerTest.setKey_notifiesOnlyOnChange
            excert: void setKey_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setKey_withSeveralKeys_notifiesEachKey
            excert: void setKey_withSeveralKeys_notifiesEachKey()
          - id: ConfigManagerTest.setKey_updatesEnabledModels
            excert: void setKey_updatesEnabledModels()
          - id: ConfigManagerTest.inputModes_defaultsFromSessionConfig
            excert: void inputModes_defaultsFromSessionConfig()
          - id: ConfigManagerTest.setInputMode_unchangedState_isIgnored
            excert: void setInputMode_unchangedState_isIgnored()
          - id: ConfigManagerTest.setInputMode_disable_notifiesWithUpdatedFlags
            excert: void setInputMode_disable_notifiesWithUpdatedFlags()
          - id: ConfigManagerTest.setInputMode_converterAndSelectionAreMutuallyExclusive
            excert: void setInputMode_converterAndSelectionAreMutuallyExclusive()
          - id: ConfigManagerTest.setInputMode_otherModesAreNotExclusive
            excert: void setInputMode_otherModesAreNotExclusive()
          - id: ConfigManagerTest.setEnabledProfiles_notifiesOnlyOnChange
            excert: void setEnabledProfiles_notifiesOnlyOnChange()
          - id: ConfigManagerTest.setRuleSettings_storesCopyAndNotifies
            excert: void setRuleSettings_storesCopyAndNotifies()
          - id: ConfigManagerTest.setRuleSettings_dropsEmptyEntries
            excert: void setRuleSettings_dropsEmptyEntries()
          - id: ConfigManagerTest.setRuleSettings_unchanged_isIgnored
            excert: void setRuleSettings_unchanged_isIgnored()
          - id: ConfigManagerTest.setRuleSettings_onlyEmptyEntries_equalsInitialState
            excert: void setRuleSettings_onlyEmptyEntries_equalsInitialState()
          - id: ConfigManagerTest.getRuleSettings_returnsDeepCopy
            excert: void getRuleSettings_returnsDeepCopy()
```
/answer ff50-115-114 allow
Control Request:
```yaml
id: ff50-116-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    ids:
    - ConfigManager.ConfigManager
    - ConfigManager.ensureOwnConfig
    - ConfigManager.clearObserver
    - ConfigManager.applyConfig
    - ConfigManager.setKey
    - ConfigManager.setModel
    - ConfigManager.setProfile
    - ConfigManager.setSystemPrompt
    - ConfigManager.setInputMode
    - ConfigManager.setEnabledProfiles
    - ConfigManager.setRuleSettings
    - ConfigManager.setTemperature
    - ConfigManager.updateEnabledModels
  reason: "Logik von Konstruktor, ensureOwnConfig, applyConfig und Settern lesen"
```
/answer ff50-116-0 allow
ReasoningToken: 84
Control Request:
```yaml
id: ff50-117-116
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
        - id: ConfigManager.clearObserver
          type: MethodDeclaration
          code: |2
              public void clearObserver() {
                systemPromptObs.clear();
                systemFreeObs.clear();
                inputObs.clear();
                inputModeObs.clear();
                keyObs.clear();
                modelObs.clear();
                profileObs.clear();
                outTokenObs.clear();
                budgetObs.clear();
                reasonObs.clear();
                cacheObs.clear();
                enabledModelsObs.clear();
                enabledProfilesObs.clear();
                temperatureObs.clear();
                topPObs.clear();
                outputModeObs.clear();
                enabledToolsObs.clear();
                ruleSettingsObs.clear();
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
        - id: ConfigManager.setSystemPrompt
          type: MethodDeclaration
          code: |2
              public void setSystemPrompt(String[] systemPrompt) {
                if (Arrays.equals(this.getSystemPrompt(), systemPrompt))
                  return;
                ensureOwnConfig();
                cfg.setSystemPrompt(systemPrompt);
                systemPromptObs.forEach(c -> c.accept(cfg));
                inputModeObs.forEach(c -> c.accept(InputMode.SystemPrompt));
              }
        - id: ConfigManager.setInputMode
          type: MethodDeclaration
          code: |2
              public void setInputMode(InputMode mode, boolean enable) {
                if (enable && cfg.isInputEnabled(mode) || !enable && !cfg.isInputEnabled(mode))
                  return;
                ensureOwnConfig();
                cfg.setInputMode(mode, enable);
                // Converter and Selection are mutually exclusive: enabling one disables the
                // other.
                if (enable && (mode == InputMode.Converter || mode == InputMode.Selection)) {
                  InputMode other = mode == InputMode.Converter ? InputMode.Selection : InputMode.Converter;
                  if (cfg.isInputEnabled(other)) {
                    cfg.setInputMode(other, false);
                    inputObs.forEach(c -> c.accept(cfg.inputModes));
                    inputModeObs.forEach(c -> c.accept(other));
                  }
                }
                inputObs.forEach(c -> c.accept(cfg.inputModes));
                inputModeObs.forEach(c -> c.accept(mode));
              }
        - id: ConfigManager.setEnabledProfiles
          type: MethodDeclaration
          code: |2
              public void setEnabledProfiles(AgentProfile[] enabledProfiles) {
                if (Arrays.equals(this.enabledProfiles, enabledProfiles))
                  return;
                this.enabledProfiles = enabledProfiles;
                enabledProfilesObs.forEach(c -> c.accept(enabledProfiles));
              }
        - id: ConfigManager.setRuleSettings
          type: MethodDeclaration
          code: |2
              public void setRuleSettings(Map<String, RuleSettings> ruleSettings) {
                Map<String, RuleSettings> copy = RuleSettings.copyOf(ruleSettings);
                copy.values().removeIf(RuleSettings::isEmpty);
                if (Objects.equals(cfg.getRuleSettings(), copy))
                  return;
                ensureOwnConfig();
                cfg.setRuleSettings(copy);
                ruleSettingsObs.forEach(c -> c.accept(getRuleSettings()));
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
/answer ff50-117-116 allow
Control Request:
```yaml
id: ff50-118-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector
    pattern: "ensureOwnConfig|[dD]efaultConfig|saveDefault|setDefault|extends ConfigManager"
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  reason: Nach Editorwechsel- und Default-Config-Logik im Projekt suchen
```
/answer ff50-118-0 allow
Control Request:
```yaml
id: ff50-119-118
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector
        matches:
        - path: src/xy/ai/conscious/core/ConfigManager.java
          matches:
          - "protected void ensureOwnConfig() {"
          - ensureOwnConfig();
```
/answer ff50-119-118 allow
Control Request:
```yaml
id: ff50-11a-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
    regexp: ownConfigCalls|CountingConfigManager
  reason: "Prüfen, wie der Test den ensureOwnConfig-Hook nutzt"
```
/answer ff50-11a-0 allow
Control Request:
```yaml
id: ff50-11b-11a
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
        nodes:
        - id: ConfigManagerTest.CountingConfigManager
          excert: /**  * Counts calls of the copy-on-write hook.  */ private static class Countin…
          docstring: Counts calls of the copy-on-write hook.
          children:
          - id: ConfigManagerTest.CountingConfigManager.RqMFpE|qkod1v
            code: |2
                  int ownConfigCalls;
          - id: ConfigManagerTest.CountingConfigManager.CountingConfigManager
            code: |2
                  CountingConfigManager(MCPClient client, xy.ai.conscious.api.ext.IFileCache cache) {
                    super(client, cache);
                  }
          - id: ConfigManagerTest.CountingConfigManager.ensureOwnConfig
            code: |2
                  @Override
                  protected void ensureOwnConfig() {
                    ownConfigCalls++;
                  }
        - id: ConfigManagerTest.LLRgCg|NcvoOP
          code: |2
              private CapturingClient client;
              private CountingConfigManager cm;
        - id: ConfigManagerTest.setUp
          code: |2
              @BeforeEach
              void setUp(@TempDir Path tmp) {
                client = new CapturingClient();
                cm = new CountingConfigManager(client, cacheIn(tmp.toFile()));
                cm.applyConfig(new SessionConfig());
                cm.setModel(MODEL);
                cm.ownConfigCalls = 0;
              }
        - id: ConfigManagerTest.applyConfig_notifiesObserversWithValuesOfNewConfig
          code: |2
              @Test
              void applyConfig_notifiesObserversWithValuesOfNewConfig() {
                var fresh = new CountingConfigManager(new CapturingClient(), cacheIn(new File("does-not-exist")));
                List<Double> temps = new ArrayList<>();
                List<Double> topPs = new ArrayList<>();
                List<String> free = new ArrayList<>();
                List<String> keys = new ArrayList<>();
                List<OutputMode> outputs = new ArrayList<>();
                fresh.addTemperatureObs(temps::add, false);
                fresh.addTopPObs(topPs::add, false);
                fresh.addSystemFreeObs(free::add, false);
                fresh.addKeyObs(keys::add, false);
                fresh.addOutputModeObs(outputs::add, false);
                var target = new SessionConfig();
                target.temperature = 0.7;
                target.topP = 0.3;
                target.freeText = "free";
                target.keys = "k1,k2";
                target.ouputMode = OutputMode.Chat;
                fresh.applyConfig(target);
                assertEquals(List.of(0.7), temps);
                assertEquals(List.of(0.3), topPs);
                assertEquals(List.of("free"), free);
                assertEquals(List.of("k1", "k2"), keys);
                assertEquals(List.of(OutputMode.Chat), outputs);
              }
        - id: ConfigManagerTest.setModel_notifiesModelObserverOnlyOnChange
          code: |2
              @Test
              void setModel_notifiesModelObserverOnlyOnChange() {
                List<Model> seen = new ArrayList<>();
                cm.addModelObs(seen::add, false);
                cm.setModel(MODEL);
                assertTrue(seen.isEmpty());
                assertEquals(0, cm.ownConfigCalls);
                cm.setModel(OTHER);
                assertEquals(List.of(OTHER), seen);
                assertTrue(cm.ownConfigCalls > 0);
              }
        - id: ConfigManagerTest.setTemperature_changeBelowTolerance_isIgnored
          code: |2
              @Test
              void setTemperature_changeBelowTolerance_isIgnored() {
                cm.setTemperature(0.5);
                List<Double> seen = new ArrayList<>();
                cm.addTemperatureObs(seen::add, false);
                cm.ownConfigCalls = 0;
                cm.setTemperature(0.505);
                assertEquals(0.5, cm.getTemperature());
                assertTrue(seen.isEmpty());
                assertEquals(0, cm.ownConfigCalls);
              }
        - id: ConfigManagerTest.setKey_notifiesOnlyOnChange
          code: |2
              @Test
              void setKey_notifiesOnlyOnChange() {
                List<String> seen = new ArrayList<>();
                cm.addKeyObs(seen::add, false);
                String current = cm.getKeys();
                cm.setKey(current);
                assertTrue(seen.isEmpty());
                assertEquals(0, cm.ownConfigCalls);
                cm.setKey("none");
                assertEquals("none", cm.getKeys());
                assertEquals(List.of("none"), seen);
              }
        - id: ConfigManagerTest.setInputMode_unchangedState_isIgnored
          code: |2
              @Test
              void setInputMode_unchangedState_isIgnored() {
                List<InputMode> modes = new ArrayList<>();
                cm.addInputModeObs(modes::add);
                cm.setInputMode(InputMode.Tools, true);
                cm.setInputMode(InputMode.Selection, false);
                assertTrue(modes.isEmpty());
                assertEquals(0, cm.ownConfigCalls);
              }
        - id: ConfigManagerTest.setRuleSettings_unchanged_isIgnored
          code: |2
              @Test
              void setRuleSettings_unchanged_isIgnored() {
                Map<String, RuleSettings> input = new HashMap<>();
                input.put("rule1", new RuleSettings().addNumber("limit", 3));
                cm.setRuleSettings(input);
                List<Map<String, RuleSettings>> seen = new ArrayList<>();
                cm.addRuleSettingsObs(seen::add, false);
                cm.ownConfigCalls = 0;
                cm.setRuleSettings(input);
                assertTrue(seen.isEmpty());
                assertEquals(0, cm.ownConfigCalls);
              }
```
/answer ff50-11b-11a allow
Control Request:
```yaml
id: ff50-11c-0
toolName: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: "Testlauf ausführen, um den Ist-Zustand zu prüfen"
```
/answer ff50-11c-0 allow
ReasoningToken: 217
Control Request:
```yaml
id: ff50-11d-11c
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 40 tests passed
```
/answer ff50-11d-11c allow
Control Request:
```yaml
id: ff50-11e-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
    ids:
    - ConfigManagerTest.applyConfig_sameInstanceAgain_isIgnored
    - ConfigManagerTest.applyConfig_withoutKeys_resultsInNoEnabledModels
    - ConfigManagerTest.clearObserver_stopsAllNotifications
    - ConfigManagerTest.setKey_updatesEnabledModels
    - ConfigManagerTest.setEnabledTools_comparesByContent
  reason: Relevante Tests zu applyConfig im Detail lesen
```
/answer ff50-11e-0 allow
Control Request:
```yaml
id: ff50-11f-11e
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
        nodes:
        - id: ConfigManagerTest.applyConfig_sameInstanceAgain_isIgnored
          type: MethodDeclaration
          code: |2
              @Test
              void applyConfig_sameInstanceAgain_isIgnored() {
                var target = new SessionConfig();
                cm.applyConfig(target);
                List<Double> temps = new ArrayList<>();
                cm.addTemperatureObs(temps::add, false);
                cm.applyConfig(target);
                assertTrue(temps.isEmpty());
              }
        - id: ConfigManagerTest.applyConfig_withoutKeys_resultsInNoEnabledModels
          type: MethodDeclaration
          code: |2
              @Test
              void applyConfig_withoutKeys_resultsInNoEnabledModels() {
                var target = new SessionConfig();
                target.keys = null;
                cm.applyConfig(target);
                assertEquals(0, cm.getEnabledModels().length);
              }
        - id: ConfigManagerTest.clearObserver_stopsAllNotifications
          type: MethodDeclaration
          code: |2
              @Test
              void clearObserver_stopsAllNotifications() {
                List<Double> temps = new ArrayList<>();
                List<Reasoning> reasonings = new ArrayList<>();
                cm.addTemperatureObs(temps::add, false);
                cm.addReasoningObs(reasonings::add, false);
                cm.clearObserver();
                cm.setTemperature(0.5);
                cm.setReasoning(Reasoning.high);
                assertTrue(temps.isEmpty());
                assertTrue(reasonings.isEmpty());
                assertEquals(0.5, cm.getTemperature());
                assertEquals(Reasoning.high, cm.getReasoning());
              }
        - id: ConfigManagerTest.setKey_updatesEnabledModels
          type: MethodDeclaration
          code: |2
              @Test
              void setKey_updatesEnabledModels() {
                List<Model[]> seen = new ArrayList<>();
                cm.addEnabledModelsObs(seen::add, false);
                cm.setKey("none");
                assertFalse(seen.isEmpty());
                assertNotNull(cm.getEnabledModels());
                assertSame(seen.get(seen.size() - 1), cm.getEnabledModels());
              }
        - id: ConfigManagerTest.setEnabledTools_comparesByContent
          type: MethodDeclaration
          code: |2
              @Test
              void setEnabledTools_comparesByContent() {
                List<String[]> seen = new ArrayList<>();
                cm.addEnabledToolsObs(seen::add, false);
                cm.setEnabledTools(new String[] { "a", "b" });
                cm.setEnabledTools(new String[] { "a", "b" });
                assertEquals(1, seen.size());
                assertArrayEquals(new String[] { "a", "b" }, cm.getEnabledTools());
              }
```
/answer ff50-11f-11e allow
Control Request:
```yaml
id: ff50-120-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: applyConfig\(|ConfigManager\(
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "Verwendung von applyConfig / Subklassen im Workspace prüfen (Editorwechsel, Default-Config)"
```
/answer ff50-120-0 allow
Control Request:
```yaml
id: ff50-121-120
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/core/ConfigManager.java
          matches:
          - "public ConfigManager(MCPClient mcpClient, IFileCache cache) {"
          - "public void applyConfig(SessionConfig target) {"
        - path: src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          matches:
          - cm.applyConfig(target);
```
/answer ff50-121-120 allow
ReasoningToken: 29
Control Request:
```yaml
id: ff50-122-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
  reason: "Verstehen, wie Editorwechsel und Default-Config im Adapter umgesetzt sind"
```
/answer ff50-122-0 allow
Control Request:
```yaml
id: ff50-123-122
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
/answer ff50-123-122 allow
Control Request:
```yaml
id: ff50-124-0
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
  reason: Adapter-Logik für Editorwechsel und Default-Config lesen
```
/answer ff50-124-0 allow
Control Request:
```yaml
id: ff50-125-124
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
                SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, cfg);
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
```
/answer ff50-125-124 allow
Result Stats: id=55b58d54-5d3c-4710-ab31-7ae67759ffa3, total: 31131, in: 14, out: 5138, reason: 637, read: 104062, write: 25979, start: 1796215060162, end: 1796215078284, time: 18067, total: 84741, io: 0, control: 55, sent: 0, recv: 402
ReasoningToken: 637
**Kurzfassung:** Für die Logik in `ConfigManager` ist der Test weitgehend gut. Die Editorwechsel- und Default-Config-Speicherung prüft er aber nur indirekt und lückenhaft. Der Testlauf ist grün (40 Tests).

## Wo die Logik liegt
`ConfigManager` kennt weder Editoren noch eine Default-Config. Es bietet nur zwei Bausteine:
- `applyConfig(SessionConfig)` tauscht die aktive Config aus und benachrichtigt alle Observer.
- `ensureOwnConfig()` ist ein leerer Hook, der vor jeder echten Änderung aufgerufen wird (Copy-on-Write).

Die eigentliche Logik steckt in `src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java`, also im Plugin und nicht im `connector`-Projekt:
- `activateEditor` wählt `defaultCfg` oder die Editor-Config und ruft `applyConfig` auf.
- `ensureOwnConfig` legt für einen Editor beim ersten Schreiben eine Kopie an. Ohne aktiven Editor (`key == null`) schreibt es direkt in die Default-Config.
- `saveConfig` und `loadConfig` sichern und laden die Config über das Memento.

## Was der Test abdeckt
- **`applyConfig`:** Er prüft, dass die Observer die Werte der neuen Config bekommen. Das gilt für Temperatur, TopP, FreeText, Keys und OutputMode. Dieselbe Instanz ein zweites Mal wird ignoriert. Ein Fall ohne Keys ist ebenfalls abgedeckt.
- **`ensureOwnConfig`-Hook:** Der Test zählt die Aufrufe über `CountingConfigManager`. Bei unveränderten Werten wird der Hook nicht aufgerufen, bei Änderungen schon. Das gilt für `setModel`, `setTemperature`, `setKey`, `setInputMode` und `setRuleSettings`.
- **Setter und Observer:** Beide sind breit getestet, auch die Clamping- und Toleranzlogik.

## Was fehlt
**Editorwechsel**
1. Der Test hat keinen Fall, in dem eine zweite Config angewendet wird und ein Setter danach nur diese neue Config ändert. Das Original darf dabei nicht angetastet werden. Er prüft nur die Observer-Werte, nicht `getX()` nach dem Wechsel.
2. Bei `applyConfig` fehlen die Observer für Model, Profile, Reasoning, Budget, OutputTokens, Cache, InputModes, SystemPrompt, EnabledTools und RuleSettings. Außerdem sind die enabledModels- und enabledProfiles-Observer nicht geprüft.
3. Es gibt keinen Test für Wechsel A → B → A. Dabei müssten die Werte von A wieder stimmen.
4. Ein möglicher Seiteneffekt ist ungetestet. `applyConfig` ruft `updateEnabledModels` auf. Ist das Modell der neuen Config nicht in den freigeschalteten Modellen, ruft das `setModel` auf, und damit `ensureOwnConfig`. Allein das Betrachten eines Editors könnte so eine Editor-Config anlegen oder die Default-Config verändern.

**Default-Config-Speicherung**
1. `ConfigManagerTest` testet nur, dass der Hook aufgerufen wird. Er prüft nicht, was der Hook bewirkt, und der Hook ist dort überschrieben. Das Verhalten, dass ohne Editor die Default-Config beschrieben wird und mit Editor eine Kopie entsteht, ist damit nicht abgedeckt.
2. `saveConfig` und `loadConfig` werden nicht getestet. Das betrifft die Reihenfolge Keys → Model → Rest und das Zurücksetzen von `cfg` und `activeEditorKey` im `finally`.

Ob es dafür Tests im Plugin-Projekt gibt, habe ich nicht geprüft. Im `connector`-Projekt gibt es keine.

## Mögliche Auffälligkeit im Adapter
`activateEditor` nimmt für einen Editor ohne gespeicherte Config `editorConfigs.getOrDefault(key, cfg)`. Das ist die aktuell aktive Config und nicht `defaultCfg`. Ein neuer Editor erbt dadurch die Einstellungen des vorher aktiven Editors. Falls das nicht gewollt ist, wäre `defaultCfg` richtig.

## Empfehlung
1. In `ConfigManagerTest` ergänzen:
   - `applyConfig` mit allen Observern.
   - Einen Wechsel auf eine zweite Config, bei dem die Originalconfig unverändert bleibt.
   - Einen A → B → A-Wechsel.
   - Einen Test für das Modell, das nicht in den enabledModels steht.
2. Einen eigenen Test für `ConfigManagerAdapter` schreiben, im Plugin oder mit entkoppelter Logik. Er sollte Default vs. Editor-Kopie, den Editorwechsel und `save`/`loadConfig` abdecken.

Soll ich diese Tests schreiben?
Schreibe einen Test in `/home/user/xyan/xy.ai.workbench/test`
SystemInit:  id=55b58d54-5d3c-4710-ab31-7ae67759ffa3, cwd=/home/user/xyan/xy.ai.workbench/connector, model=claude-sonnet-5-5
Control Request:
```yaml
id: ff50-126-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/test
    pattern: ^(package|import) |class
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: class ActiveEditorListener|addTextEditorObserver|class MementoConverter|class SessionConfig
    file_include_mask:
    - '*.java'
    intent: locate_for_edit
    limit: 20
  reason: Struktur des Testverzeichnisses und Abhängigkeiten des Adapters ermitteln
```
/answer ff50-126-0 deny nur den Test. Ich kümmere mich um die Ausführung
ReasoningToken: 29
Control Request:
```yaml
id: ff50-127-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
  reason: "Prüfen, ob schon ein Adapter-Test existiert"
```
/answer ff50-127-0 deny Nein existiert nicht
ReasoningToken: 522
Control Request:
```yaml
id: ff50-128-0
toolName: ask_user
arguments:
  question: "Ich schreibe den Test nur als Datei und führe nichts aus. Dafür fehlen mir die genauen Signaturen und Imports von `ActiveEditorListener` (`addTextEditorObserver`), `SessionConfig`, `MCPClient`, `IFileCache` und `Model`. Darf ich diese Dateien nur lesen, ohne zu suchen oder Tests auszuführen? Oder gibst du mir die Packages und Signaturen direkt an? Ohne beides müsste ich die Imports raten, und der Test würde vielleicht nicht kompilieren."
  reason: Die Nutzerablehnung verbietet weitere Recherche. Für einen kompilierbaren Test brauche ich aber die Imports und Signaturen der abhängigen Klassen. Deshalb frage ich vorher nach.
```
/answer ff50-128-0 allow Die Pluginimplementierung ist hier `/home/user/xyan/xy.ai.workbench/src`. Eine Suche ist dir nicht verboten, sie ist sinnlos: es gibt noch keine teastausführung.
ReasoningToken: 23
Control Request:
```yaml
id: ff50-129-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: class (ActiveEditorListener|MementoConverter|SessionConfig|MCPClient|Model)\b|interface IFileCache
    file_include_mask:
    - '*.java'
    intent: locate_for_edit
    limit: 20
  reason: Fundorte der vom Adapter genutzten Klassen und die Testkonfiguration ermitteln
```
/answer ff50-129-0 allow
Control Request:
```yaml
id: ff50-12a-129
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/ActiveEditorListener.java
          nodes:
          - id: ActiveEditorListener
            matches:
            - "public class ActiveEditorListener extends PartListener2Adapter implements IPartListener2, IActiveEditor {"
        - path: xy/ai/workbench/MementoConverter.java
          nodes:
          - id: MementoConverter
            matches:
            - "public class MementoConverter {"
        - path: xy/ai/conscious/api/ext/IFileCache.java
          nodes:
          - id: IFileCache
            matches:
            - "public interface IFileCache {"
        - path: xy/ai/conscious/connector/mcp/MCPClient.java
          nodes:
          - id: MCPClient
            matches:
            - "public class MCPClient {"
        - path: xy/ai/conscious/core/SessionConfig.java
          nodes:
          - id: SessionConfig
            matches:
            - "public class SessionConfig {"
        - path: xy/ai/conscious/model/Model.java
          nodes:
          - id: Model
            matches:
            - "public class Model {"
```
/answer ff50-12a-129 allow
Control Request:
```yaml
id: ff50-12b-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/MementoConverter.java
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
  reason: "APIs von Listener, Adapter, MementoConverter und SessionConfig lesen"
```
/answer ff50-12b-0 allow
Control Request:
```yaml
id: ff50-12c-12b
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
        nodes:
        - id: m8E7jQ|sMsvfQ
          excert: import java.io.File;
        - id: bPYsxK|hap3Sq
          excert: import org.eclipse.ui.IWorkbenchPartReference;
        - id: ActiveEditorListener
          excert: public class ActiveEditorListener extends PartListener2Adapter implements IPart…
          children:
          - id: ActiveEditorListener.7MTwkl|a9VMMU
            excert: private final EditorChangeListener editorListener = new EditorChangeListener();
          - id: ActiveEditorListener.addInputObserver
            excert: public void addInputObserver(Consumer<InputMode> obs)
          - id: ActiveEditorListener.addTextEditorObserver
            excert: public void addTextEditorObserver(Consumer<ITextEditor> obs)
          - id: ActiveEditorListener.checkInitBindings
            excert: private void checkInitBindings()
          - id: ActiveEditorListener.getLastTextEditor
            excert: public ITextEditor getLastTextEditor()
          - id: ActiveEditorListener.getLastEditorInput
            excert: private IEditorInput getLastEditorInput()
          - id: ActiveEditorListener.getLastEditorSelection
            excert: private ITextSelection getLastEditorSelection()
          - id: ActiveEditorListener.getLastEditorFile
            excert: public IFile getLastEditorFile()
          - id: ActiveEditorListener.getLastContainer
            excert: public IContainer getLastContainer()
          - id: ActiveEditorListener.getSelection
            excert: public Selection getSelection()
          - id: ActiveEditorListener.resolveAbsoluteFilePath
            excert: public String resolveAbsoluteFilePath()
          - id: ActiveEditorListener.resolveProjectPath
            excert: public Path resolveProjectPath()
          - id: ActiveEditorListener.getFileContent
            excert: public Selection getFileContent()
          - id: ActiveEditorListener.partActivated
            excert: public void partActivated(IWorkbenchPartReference partRef)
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
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/MementoConverter.java
        nodes:
        - id: BpLy9W|57PL1Y
          excert: import java.io.IOException;
        - id: MementoConverter
          excert: "/**  * (De)serializes {"
          docstring: "(De)serializes {@link SessionConfig} as a single JSON blob instead of"
          children:
          - id: MementoConverter.ZN7FHA|6C0rPe
            excert: private static final ObjectMapper MAPPER = new ObjectMapper();
          - id: MementoConverter.saveConfig
            excert: "public static void saveConfig(IMemento memento, SessionConfig cfg)"
          - id: MementoConverter.loadConfig
            excert: public static Snapshot loadConfig(IMemento memento)
          - id: MementoConverter.Snapshot
            excert: "public static class Snapshot {"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
        nodes:
        - id: VRTh2c|9yjBb8
          excert: import java.util.HashMap;
        - id: SessionConfig
          excert: "public class SessionConfig {"
          children:
          - id: SessionConfig.mTH3PM|rWufSN
            excert: public String keys = "dummy";
          - id: SessionConfig.eOAoSn|ghWbOh
            excert: "public Map<String, RuleSettings> ruleSettings = new HashMap<>();"
          - id: SessionConfig.SessionConfig
            excert: public SessionConfig()
          - id: SessionConfig.SessionConfig_2
            excert: public SessionConfig(SessionConfig other)
          - id: SessionConfig.getKeys
            excert: public String getKeys()
          - id: SessionConfig.setKeys
            excert: public void setKeys(String keys)
          - id: SessionConfig.getMaxOutputTokens
            excert: public Long getMaxOutputTokens()
          - id: SessionConfig.setMaxOutputTokens
            excert: public void setMaxOutputTokens(Long maxOutputTokens)
          - id: SessionConfig.getTemperature
            excert: public Double getTemperature()
          - id: SessionConfig.setTemperature
            excert: public void setTemperature(Double temperature)
          - id: SessionConfig.getTopP
            excert: public Double getTopP()
          - id: SessionConfig.setTopP
            excert: public void setTopP(Double topP)
          - id: SessionConfig.getModel
            excert: public Model getModel()
          - id: SessionConfig.setModel
            excert: public void setModel(Model model)
          - id: SessionConfig.setProfile
            excert: public void setProfile(AgentProfile profile)
          - id: SessionConfig.getProfile
            excert: public AgentProfile getProfile()
          - id: SessionConfig.getReasoning
            excert: public Reasoning getReasoning()
          - id: SessionConfig.setReasoning
            excert: public void setReasoning(Reasoning reasoning)
          - id: SessionConfig.getCacheMode
            excert: public CacheMode getCacheMode()
          - id: SessionConfig.setCacheMode
            excert: public void setCacheMode(CacheMode cacheMode)
          - id: SessionConfig.getSystemPrompt
            excert: "public String[] getSystemPrompt()"
          - id: SessionConfig.setSystemPrompt
            excert: "public void setSystemPrompt(String[] systemPrompt)"
          - id: SessionConfig.isInputEnabled
            excert: public boolean isInputEnabled(InputMode mode)
          - id: SessionConfig.setInputMode
            excert: "public void setInputMode(InputMode mode, boolean enable)"
          - id: SessionConfig.getReasoningBudget
            excert: public Integer getReasoningBudget()
          - id: SessionConfig.setReasoningBudget
            excert: public void setReasoningBudget(Integer reasoningBudget)
          - id: SessionConfig.setFreeText
            excert: public void setFreeText(String freeText)
          - id: SessionConfig.getFreeText
            excert: public String getFreeText()
          - id: SessionConfig.getEnabledTools
            excert: "public String[] getEnabledTools()"
          - id: SessionConfig.setEnabledTools
            excert: "public void setEnabledTools(String[] enabledTools)"
          - id: SessionConfig.getRuleSettings
            excert: "public Map<String, RuleSettings> getRuleSettings()"
          - id: SessionConfig.setRuleSettings
            excert: "public void setRuleSettings(Map<String, RuleSettings> ruleSettings)"
```
/answer ff50-12c-12b allow
Control Request:
```yaml
id: ff50-12d-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
    ids:
    - 7ehD8w|Bmsnd1
    - jrMhgY|cEcsr6
    - ConfigManagerTest.mnE8E2|1kFE20
    - ConfigManagerTest.CapturingClient
    - ConfigManagerTest.cacheIn
  reason: "Wiederverwendbare Test-Helfer (MODEL, CapturingClient, cacheIn) und Imports lesen"
```
/answer ff50-12d-0 allow
Control Request:
```yaml
id: ff50-12e-12d
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core/ConfigManagerTest.java
        nodes:
        - id: 7ehD8w|Bmsnd1
          type: ImportGroup
          code: |
            import static org.junit.jupiter.api.Assertions.assertArrayEquals;
            import static org.junit.jupiter.api.Assertions.assertEquals;
            import static org.junit.jupiter.api.Assertions.assertFalse;
            import static org.junit.jupiter.api.Assertions.assertInstanceOf;
            import static org.junit.jupiter.api.Assertions.assertNotNull;
            import static org.junit.jupiter.api.Assertions.assertNotSame;
            import static org.junit.jupiter.api.Assertions.assertNull;
            import static org.junit.jupiter.api.Assertions.assertSame;
            import static org.junit.jupiter.api.Assertions.assertTrue;
            import java.io.File;
            import java.nio.file.Path;
            import java.util.ArrayList;
            import java.util.HashMap;
            import java.util.List;
            import java.util.Map;
            import org.junit.jupiter.api.BeforeEach;
            import org.junit.jupiter.api.Test;
            import org.junit.jupiter.api.io.TempDir;
            import xy.ai.conscious.autoapprove.rules.RuleSettings;
            import xy.ai.conscious.connector.mcp.MCPClient;
            import xy.ai.conscious.model.CacheMode;
        - id: jrMhgY|cEcsr6
          type: ImportGroup
          code: |
            import xy.ai.conscious.model.Capabilities;
            import xy.ai.conscious.model.Model;
            import xy.ai.conscious.model.Model.KeyPattern;
            import xy.ai.conscious.model.Reasoning;
            import xy.ai.conscious.model.resolver.ModelResolverRegistry;
        - id: ConfigManagerTest.mnE8E2|1kFE20
          type: StatementGroup
          code: |2
              private static final Model MODEL = new //
              //
              Model(//
              "test-model", //
              "Test Model", //
              new Capabilities().//
              key(//
              KeyPattern.Misc).//
              reasonings(//
              Reasoning.low, //
              Reasoning.high).//
              outTokens(//
              100, //
              1000).//
              budget(//
              10, //
              100).//
              tempMax(//
              1.0).//
              agentProfiles(AgentProfile.code, AgentProfile.basic).cacheMode(CacheMode.Minutes_5, CacheMode.Disabled));
              /**
               * Model without profiles and cache modes.
               */
              private static final Model OTHER = new //
              //
              Model(//
              "other-model", //
              "Other Model", //
              new Capabilities().//
              key(//
              KeyPattern.Misc).//
              reasonings(//
              Reasoning.medium).//
              outTokens(0, 500).budget(0, 50));
        - id: ConfigManagerTest.CapturingClient
          type: ClassOrInterfaceDeclaration
          excert: /**  * Records the observers the ConfigManager registers at the MCP client.  */…
          docstring: Records the observers the ConfigManager registers at the MCP client.
          children:
          - id: ConfigManagerTest.CapturingClient.gY2akc|tKXWiV
            type: StatementGroup
            code: |2
                  final List<IConnectObserver> observers = new ArrayList<>();
          - id: ConfigManagerTest.CapturingClient.addConnectObserver
            type: MethodDeclaration
            code: |2
                  @Override
                  public void addConnectObserver(IConnectObserver observer) {
                    observers.add(observer);
                  }
        - id: ConfigManagerTest.cacheIn
          type: MethodDeclaration
          code: |2
              private static xy.ai.conscious.api.ext.IFileCache cacheIn(File dir) {
                return new xy.ai.conscious.api.ext.IFileCache() {

                  @Override
                  public File getFile(String fileName) {
                    return new File(dir, fileName);
                  }
                };
              }
```
/answer ff50-12e-12d allow
Control Request:
```yaml
id: ff50-12f-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
    ids:
    - FrqhCb|7k5EU6
    - ConfigManagerAdapter
    - ConfigManagerAdapter.3AMMWd|LiSBBr
    - ConfigManagerAdapter.getManager
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
    ids:
    - m8E7jQ|sMsvfQ
    - bPYsxK|hap3Sq
    - ActiveEditorListener.addTextEditorObserver
    - ActiveEditorListener.7MTwkl|a9VMMU
  reason: "Imports, Felder und Konstruktorvoraussetzungen von Adapter und ActiveEditorListener lesen"
```
/answer ff50-12f-0 allow Vergiss nicht den test in das richtigwe Package zu legen
ReasoningToken: 279
Control Request:
```yaml
id: ff50-130-12f
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/ConfigManagerAdapter.java
        nodes:
        - id: FrqhCb|7k5EU6
          type: ImportGroup
          code: |
            import java.util.Arrays;
            import java.util.HashMap;
            import java.util.Map;
            import java.util.Objects;
            import org.eclipse.core.resources.IFile;
            import org.eclipse.ui.IEditorPart;
            import org.eclipse.ui.IMemento;
            import org.eclipse.ui.ide.ResourceUtil;
            import xy.ai.conscious.api.ext.IFileCache;
            import xy.ai.conscious.autoapprove.rules.RuleSettings;
            import xy.ai.conscious.connector.mcp.MCPClient;
            import xy.ai.conscious.core.AgentProfile;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.InputMode;
            import xy.ai.conscious.core.LOG;
            import xy.ai.conscious.model.CacheMode;
            import xy.ai.conscious.model.Model;
            import xy.ai.conscious.model.Reasoning;
            import xy.ai.conscious.model.Model.KeyPattern;
            import xy.ai.conscious.core.OutputMode;
            import xy.ai.conscious.core.SessionConfig;
            import xy.ai.workbench.ActiveEditorListener;
            import xy.ai.workbench.MementoConverter;
        - id: ConfigManagerAdapter
          type: ClassOrInterfaceDeclaration
          excert: "public class ConfigManagerAdapter extends ConfigManager {"
          children:
          - id: ConfigManagerAdapter.3AMMWd|LiSBBr
            type: StatementGroup
            code: |2
                private ConfigManager cm;
                private String activeEditorKey;
                private Map<String, SessionConfig> editorConfigs = new HashMap<>();
                private SessionConfig defaultCfg = new SessionConfig();
          - id: ConfigManagerAdapter.ConfigManagerAdapter
            type: ConstructorDeclaration
            code: |2
                public ConfigManagerAdapter(ActiveEditorListener editorListener, MCPClient mcpClient, IFileCache cache) {
                  super(mcpClient, cache);
                  cm = this;
                  cfg = defaultCfg;
                  editorListener.addTextEditorObserver(e -> activateEditor(e));
                }
          - id: ConfigManagerAdapter.getManager
            type: MethodDeclaration
            code: |2
                public ConfigManager getManager() {
                  return cm;
                }
          - id: ConfigManagerAdapter.activateEditor
            type: MethodDeclaration
            code: |2
                private void activateEditor(IEditorPart editor) {
                  String key = resolveKey(editor);
                  if (Objects.equals(activeEditorKey, key))
                    return;
                  activeEditorKey = key;
                  SessionConfig target = key == null ? defaultCfg : editorConfigs.getOrDefault(key, cfg);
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
        - id: ConfigManagerAdapter.3AMMWd|LiSBBr
          type: StatementGroup
          code: |2
              private ConfigManager cm;
              private String activeEditorKey;
              private Map<String, SessionConfig> editorConfigs = new HashMap<>();
              private SessionConfig defaultCfg = new SessionConfig();
        - id: ConfigManagerAdapter.getManager
          type: MethodDeclaration
          code: |2
              public ConfigManager getManager() {
                return cm;
              }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
        nodes:
        - id: m8E7jQ|sMsvfQ
          type: ImportGroup
          code: |
            import java.io.File;
            import java.net.URI;
            import java.nio.file.Path;
            import java.nio.file.Paths;
            import java.util.function.Consumer;

            import org.eclipse.core.resources.IContainer;
            import org.eclipse.core.resources.IFile;
            import org.eclipse.core.resources.IResource;
            import org.eclipse.core.resources.ResourcesPlugin;
            import org.eclipse.core.runtime.CoreException;
            import org.eclipse.core.runtime.NullProgressMonitor;
            import org.eclipse.jface.text.BadLocationException;
            import org.eclipse.jface.text.IDocument;
            import org.eclipse.jface.text.IRegion;
            import org.eclipse.jface.text.ITextSelection;
            import org.eclipse.jface.viewers.ISelection;
            import org.eclipse.jface.viewers.ISelectionProvider;
            import org.eclipse.ui.IEditorInput;
            import org.eclipse.ui.IEditorPart;
            import org.eclipse.ui.IFileEditorInput;
            import org.eclipse.ui.IPartListener2;
            import org.eclipse.ui.IURIEditorInput;
            import org.eclipse.ui.IWorkbenchPage;
            import org.eclipse.ui.IWorkbenchPart;
        - id: bPYsxK|hap3Sq
          type: ImportGroup
          code: |
            import org.eclipse.ui.IWorkbenchPartReference;
            import org.eclipse.ui.IWorkbenchWindow;
            import org.eclipse.ui.PlatformUI;
            import org.eclipse.ui.texteditor.IDocumentProvider;
            import org.eclipse.ui.texteditor.ITextEditor;

            import xy.ai.conscious.api.IActiveEditor;
            import xy.ai.conscious.core.InputMode;
            import xy.ai.conscious.core.LOG;
            import xy.ai.workbench.editor.AISessionEditor;
            import xy.ai.workbench.editor.EditorChangeListener;
            import xy.ai.workbench.view.PartListener2Adapter;
        - id: ActiveEditorListener.addTextEditorObserver
          type: MethodDeclaration
          code: "\tpublic void addTextEditorObserver(Consumer<ITextEditor> obs) {\n\t\tcheckInitBindings();\n\t\teditorListener.addTextEditorObserver(obs);\n\t}\n"
        - id: ActiveEditorListener.7MTwkl|a9VMMU
          type: StatementGroup
          code: "\tprivate final EditorChangeListener editorListener = new EditorChangeListener();\n\tprivate boolean initialized;\n"
```
/answer ff50-130-12f allow
Control Request:
```yaml
id: ff50-131-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    pattern: defaultCfg|activeEditorKey|editorConfigs|SessionConfig cfg|^import
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core
    pattern: class CapturingClient|IConnectObserver;|AgentProfile;
    file_include_mask:
    - ConfigManagerTest.java
    intent: survey
    limit: 10
  reason: Sichtbarkeit der Felder cfg/defaultCfg/editorConfigs und fehlende Imports der Test-Hilfsklassen klären
```
/answer ff50-131-0 allow
Control Request:
```yaml
id: ff50-132-131
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
        matches:
        - path: ConfigManager.java
          matches:
          - import java.util.ArrayList;
          - import java.util.Arrays;
          - import java.util.List;
          - import java.util.Map;
          - import java.util.Objects;
          - import java.util.function.Consumer;
          - import java.util.stream.Collectors;
          - import xy.ai.conscious.api.ext.IFileCache;
          - import xy.ai.conscious.autoapprove.rules.RuleSettings;
          - import xy.ai.conscious.connector.mcp.MCPClient;
          - import xy.ai.conscious.model.CacheMode;
          - import xy.ai.conscious.model.Capabilities;
          - import xy.ai.conscious.model.Model;
          - import xy.ai.conscious.model.Reasoning;
          - import xy.ai.conscious.model.Model.KeyPattern;
          - import xy.ai.conscious.model.resolver.ModelResolverRegistry;
          - protected SessionConfig cfg;
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core
```
/answer ff50-132-131 allow
Control Request:
```yaml
id: ff50-133-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/MementoConverter.java
    ids:
    - BpLy9W|57PL1Y
    - MementoConverter.saveConfig
    - MementoConverter.loadConfig
    - MementoConverter.Snapshot
  reason: Memento-Nutzung und Snapshot-Format für einen Fake-Memento lesen
```
/answer ff50-133-0 allow
ReasoningToken: 960
Control Request:
```yaml
id: ff50-134-133
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/MementoConverter.java
        nodes:
        - id: BpLy9W|57PL1Y
          type: ImportGroup
          code: |
            import java.io.IOException;
            import org.eclipse.ui.IMemento;
            import com.fasterxml.jackson.core.JsonProcessingException;
            import com.fasterxml.jackson.databind.ObjectMapper;
            import java.util.Map;
            import xy.ai.conscious.autoapprove.rules.RuleSettings;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.LOG;
            import xy.ai.conscious.core.SessionConfig;
        - id: MementoConverter.saveConfig
          type: MethodDeclaration
          code: |2
              public static void saveConfig(IMemento memento, SessionConfig cfg) {
                Snapshot snap = new Snapshot();
                snap.keys = cfg.keys;
                snap.maxOutputTokens = cfg.maxOutputTokens;
                snap.temperature = cfg.temperature;
                snap.topP = cfg.topP;
                snap.freeText = cfg.freeText;
                if (cfg.model != null) {
                  snap.modelProvider = cfg.model.cap.getKeyPattern().name();
                  snap.modelDisplayName = cfg.model.displayName;
                }
                snap.reasoning = cfg.reasoning != null ? cfg.reasoning.name() : null;
                snap.cacheMode = cfg.cacheMode != null ? cfg.cacheMode.name() : null;
                snap.profile = cfg.profile != null ? cfg.profile.name() : null;
                snap.reasoningBudget = cfg.reasoningBudget;
                snap.systemPrompt = cfg.systemPrompt;
                snap.outputMode = cfg.ouputMode != null ? cfg.ouputMode.name() : null;
                snap.inputModes = cfg.inputModes;
                snap.enabledTools = cfg.getEnabledTools();
                snap.ruleSettings = RuleSettings.exportAll(cfg.getRuleSettings());
                try {
                  memento.createChild("cfg").putString("json", MAPPER.writeValueAsString(snap));
                } catch (JsonProcessingException e) {
                  LOG.error("Unable to serialize session config", e);
                }
              }
        - id: MementoConverter.loadConfig
          type: MethodDeclaration
          code: |2
              public static Snapshot loadConfig(IMemento memento) {
                if (memento == null)
                  return null;
                IMemento m = memento.getChild("cfg");
                String json = m != null ? m.getString("json") : null;
                if (json == null)
                  return null;
                try {
                  return MAPPER.readValue(json, Snapshot.class);
                } catch (IOException e) {
                  LOG.error("Unable to deserialize session config", e);
                  return null;
                }
              }
        - id: MementoConverter.Snapshot
          type: ClassOrInterfaceDeclaration
          code: |2
              public static class Snapshot {
                public String keys;
                public Long maxOutputTokens;
                public Double temperature;
                public Double topP;
                public String freeText;
                public String modelProvider;
                public String modelDisplayName;
                public String reasoning;
                public String cacheMode;
                public String profile;
                public Integer reasoningBudget;
                public String[] systemPrompt;
                public String outputMode;
                public boolean[] inputModes;
                public String[] enabledTools;
                public Map<String, Map<String, Object>> ruleSettings;
              }
```
/answer ff50-134-133 allow
Control Request:
```yaml
id: ff50-135-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector
    pattern: (interface|class|enum) (IConnectObserver|AgentProfile)\b
    file_include_mask:
    - '*.java'
    intent: locate_for_edit
    limit: 5
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core
    pattern: CapturingClient extends|^package|^import xy.ai.conscious.core
    file_include_mask:
    - ConfigManagerTest.java
    intent: survey
    limit: 10
  reason: Packages von IConnectObserver und AgentProfile sowie die Basisklasse von CapturingClient klären
```
/answer ff50-135-0 allow
Control Request:
```yaml
id: ff50-136-135
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector
        matches:
        - path: src/xy/ai/conscious/connector/mcp/MCPClient.java
          nodes:
          - id: MCPClient.IConnectObserver
            matches:
            - "public interface IConnectObserver {"
        - path: src/xy/ai/conscious/core/AgentProfile.java
          nodes:
          - id: AgentProfile
            matches:
            - "public enum AgentProfile {"
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/core
```
/answer ff50-136-135 allow
Control Request:
```yaml
id: ff50-137-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
    ids:
    - ConfigManager.getCapabilities
    - ConfigManager.setTopP
    - ConfigManager.setSystemFree
    - ConfigManager.getTemperature
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
    ids:
    - SessionConfig.mTH3PM|rWufSN
    - SessionConfig.SessionConfig
    - SessionConfig.SessionConfig_2
  reason: Verhalten ohne Modell (getCapabilities) und Kopierkonstruktor für die Testerwartungen prüfen
```
/answer ff50-137-0 allow
ReasoningToken: 2055
Control Request:
```yaml
id: ff50-138-137
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/ConfigManager.java
        nodes:
        - id: ConfigManager.getCapabilities
          type: MethodDeclaration
          code: |2
              public Capabilities getCapabilities() {
                return cfg.model.cap;
              }
        - id: ConfigManager.setTopP
          type: MethodDeclaration
          code: |2
              public void setTopP(Double topP) {
                topP = getCapabilities().alignTopP(topP);
                var old = cfg.getTopP();
                if (Objects.equals(topP, old) || (topP != null && old != null && Math.abs(topP - old) < 0.01))
                  return;
                ensureOwnConfig();
                cfg.setTopP(topP);
                topPObs.forEach(c -> c.accept(cfg.topP));
              }
        - id: ConfigManager.setSystemFree
          type: MethodDeclaration
          code: |2
              public void setSystemFree(String freeText) {
                if (Objects.equals(cfg.getFreeText(), freeText))
                  return;
                ensureOwnConfig();
                cfg.setFreeText(freeText);
                systemFreeObs.forEach(c -> c.accept(cfg.freeText));
                inputModeObs.forEach(c -> c.accept(InputMode.SystemPrompt));
              }
        - id: ConfigManager.getTemperature
          type: MethodDeclaration
          code: |2
              public Double getTemperature() {
                return cfg.getTemperature();
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/SessionConfig.java
        nodes:
        - id: SessionConfig.mTH3PM|rWufSN
          type: StatementGroup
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
        - id: SessionConfig.SessionConfig
          type: ConstructorDeclaration
          code: |2
              public SessionConfig() {
                setInputMode(InputMode.SystemPrompt, true);
                setInputMode(InputMode.Tools, true);
              }
        - id: SessionConfig.SessionConfig_2
          type: ConstructorDeclaration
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
```
/answer ff50-138-137 allow
Control Request:
```yaml
id: ff50-139-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/LOG.java
  reason: "Prüfen, ob LOG ohne Setup in Tests aufrufbar ist"
```
/answer ff50-139-0 allow
Control Request:
```yaml
id: ff50-13a-139
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core/LOG.java
        nodes:
        - id: tV8ZOd|BsOKNw
          excert: import xy.ai.conscious.api.ext.ILogging;
        - id: LOG
          excert: "public class LOG {"
          children:
          - id: LOG.LcKjgY|h8OyaS
            excert: "public static ILogging log = new ILogging() {"
          - id: LOG.info
            excert: public static void info(String message)
          - id: LOG.info_2
            excert: "public static void info(String message, Throwable throwable)"
          - id: LOG.error
            excert: public static void error(String message)
          - id: LOG.error_2
            excert: "public static void error(String message, Throwable throwable)"
```
/answer ff50-13a-139 allow
ReasoningToken: 3826
Control Request:
```yaml
id: ff50-13b-0
toolName: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    source: |
      package xy.ai.workbench.eclipse;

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
      import xy.ai.conscious.model.CacheMode;
      import xy.ai.conscious.model.Capabilities;
      import xy.ai.conscious.model.Model;
      import xy.ai.conscious.model.Model.KeyPattern;
      import xy.ai.conscious.model.Reasoning;
      import xy.ai.workbench.ActiveEditorListener;

      /**
       * Tests the editor dependent configuration handling of
       * {@link ConfigManagerAdapter}: switching between editors, the default config
       * (used while no file editor is active), copy-on-write of editor configs and
       * persisting / restoring the default config.
       * <p>
       * The Eclipse UI is replaced by dynamic proxies, no running workbench is
       * needed.
       */
      class ConfigManagerAdapterTest {

        private static final Model MODEL = new Model("test-model", "Test Model", new Capabilities().key(KeyPattern.Misc).reasonings(Reasoning.low, Reasoning.high).outTokens(100, 1000).budget(10, 100).tempMax(1.0).agentProfiles(AgentProfile.code, AgentProfile.basic).cacheMode(CacheMode.Minutes_5, CacheMode.Disabled));

        private static final String EDITOR_A = "/project/A.java";

        private static final String EDITOR_B = "/project/B.java";

        /**
         * Captures the editor observer the adapter registers, so the test can simulate
         * editor changes without a workbench.
         */
        private static class CapturingListener extends ActiveEditorListener {

          Consumer<ITextEditor> observer;

          @Override
          public void addTextEditorObserver(Consumer<ITextEditor> obs) {
            this.observer = obs;
          }
        }

        /**
         * Client that does not connect anywhere.
         */
        private static class NoopClient extends MCPClient {

          @Override
          public void addConnectObserver(IConnectObserver observer) {
          }
        }

        private CapturingListener listener;

        private ConfigManagerAdapter cm;

        private Path tmp;

        @BeforeEach
        void setUp(@TempDir Path tmp) {
          this.tmp = tmp;
          listener = new CapturingListener();
          cm = newAdapter(listener);
          cm.setModel(MODEL);
        }

        private ConfigManagerAdapter newAdapter(CapturingListener l) {
          IFileCache cache = new IFileCache() {

            @Override
            public File getFile(String fileName) {
              return new File(tmp.toFile(), fileName);
            }
          };
          return new ConfigManagerAdapter(l, new NoopClient(), cache);
        }

        // ---------------------------------------------------------------- helpers
        private static Object objectMethod(Object proxy, Method m, Object[] args) {
          switch(m.getName()) {
            case "toString":
              return "proxy";
            case "hashCode":
              return System.identityHashCode(proxy);
            case "equals":
              return proxy == args[0];
            default:
              return null;
          }
        }

        @SuppressWarnings("unchecked")
        private static <T> T proxy(Class<T> type, java.lang.reflect.InvocationHandler handler) {
          return (T) Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[] { type }, handler);
        }

        /**
         * Text editor editing the workspace file with the given full path; a null path
         * yields an editor whose input is not a workspace file.
         */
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

        private void activate(String fullPath) {
          listener.observer.accept(fullPath == null ? null : editor(fullPath));
        }

        /**
         * In-memory {@link IMemento}, supports what MementoConverter needs.
         */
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

        // ------------------------------------------------------------ editor switch
        @Test
        void constructor_registersEditorObserver() {
          assertNotNull(listener.observer);
          assertTrue(cm.getManager() == cm);
        }

        @Test
        void switchEditor_notifiesObserversWithValuesOfTargetConfig() {
          activate(EDITOR_A);
          cm.setTemperature(0.9);
          cm.setSystemFree("free A");
          cm.setOuputMode(OutputMode.Chat);
          activate(null);
          List<Double> temps = new ArrayList<>();
          List<String> free = new ArrayList<>();
          List<OutputMode> outputs = new ArrayList<>();
          cm.addTemperatureObs(temps::add, false);
          cm.addSystemFreeObs(free::add, false);
          cm.addOutputModeObs(outputs::add, false);
          activate(EDITOR_A);
          assertEquals(List.of(0.9), temps);
          assertEquals(List.of("free A"), free);
          assertEquals(List.of(OutputMode.Chat), outputs);
          assertEquals(0.9, cm.getTemperature());
          assertEquals("free A", cm.getFreeText());
        }

        @Test
        void switchToSameEditor_isIgnored() {
          List<Double> temps = new ArrayList<>();
          cm.addTemperatureObs(temps::add, false);
          // no editor is active at the start
          activate(null);
          assertTrue(temps.isEmpty());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
        }

        @Test
        void switchToEditorsWithoutResolvableFile_usesDefaultConfig() {
          cm.setSystemFree("default");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          // editor whose input is no workspace file
          listener.observer.accept(editor(null));
          assertEquals("default", cm.getFreeText());
        }

        @Test
        void editorConfigs_areIndependentOfEachOther() {
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          activate(EDITOR_B);
          cm.setSystemFree("free B");
          assertEquals("free B", cm.getFreeText());
          activate(EDITOR_A);
          assertEquals("free A", cm.getFreeText());
          activate(EDITOR_B);
          assertEquals("free B", cm.getFreeText());
        }

        @Test
        void returningToEditor_restoresAllItsValues() {
          activate(EDITOR_A);
          cm.setTemperature(0.8);
          cm.setReasoning(Reasoning.high);
          cm.setOuputMode(OutputMode.Chat);
          activate(EDITOR_B);
          cm.setTemperature(0.2);
          cm.setReasoning(Reasoning.low);
          cm.setOuputMode(OutputMode.Append);
          activate(EDITOR_A);
          assertEquals(0.8, cm.getTemperature());
          assertEquals(Reasoning.high, cm.getReasoning());
          assertEquals(OutputMode.Chat, cm.getOuputMode());
        }

        // ----------------------------------------------------------- default config
        @Test
        void withoutEditor_changesAreStoredInDefaultConfig() {
          cm.setSystemFree("default");
          cm.setTemperature(0.3);
          activate(EDITOR_A);
          // editor without own config shows the values it started from
          assertEquals("default", cm.getFreeText());
          assertEquals(0.3, cm.getTemperature());
          activate(null);
          assertEquals("default", cm.getFreeText());
          assertEquals(0.3, cm.getTemperature());
        }

        @Test
        void firstChangeInEditor_createsOwnConfig_defaultStaysUnchanged() {
          cm.setSystemFree("default");
          cm.setTemperature(0.3);
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          cm.setTemperature(0.9);
          activate(null);
          assertEquals("default", cm.getFreeText());
          assertEquals(0.3, cm.getTemperature());
          activate(EDITOR_A);
          assertEquals("free A", cm.getFreeText());
          assertEquals(0.9, cm.getTemperature());
        }

        @Test
        void unchangedValueInEditor_doesNotCreateOwnConfig() {
          cm.setSystemFree("default");
          activate(EDITOR_A);
          // same value: no change, so no editor config may be created
          cm.setSystemFree("default");
          activate(null);
          cm.setSystemFree("changed default");
          activate(EDITOR_A);
          assertEquals("changed default", cm.getFreeText());
        }

        @Test
        void changeInDefaultConfig_doesNotAffectExistingEditorConfig() {
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          activate(null);
          cm.setSystemFree("changed default");
          activate(EDITOR_A);
          assertEquals("free A", cm.getFreeText());
        }

        // ------------------------------------------------------------- persistence
        @Test
        void saveConfig_storesActiveConfigAsJson() {
          cm.setSystemFree("default");
          IMemento memento = memento();
          cm.saveConfig(memento);
          IMemento child = memento.getChild("cfg");
          assertNotNull(child);
          String json = child.getString("json");
          assertNotNull(json);
          assertTrue(json.contains("\"default\""), json);
        }

        @Test
        void saveConfig_withActiveEditor_storesEditorConfig() {
          cm.setSystemFree("default");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          IMemento memento = memento();
          cm.saveConfig(memento);
          String json = memento.getChild("cfg").getString("json");
          assertTrue(json.contains("free A"), json);
          assertTrue(!json.contains("default"), json);
        }

        @Test
        void loadConfig_restoresDefaultConfig() {
          var source = newAdapter(new CapturingListener());
          source.setModel(MODEL);
          source.setSystemFree("persisted");
          source.setTemperature(0.6);
          source.setOuputMode(OutputMode.Chat);
          IMemento memento = memento();
          source.saveConfig(memento);
          cm.loadConfig(memento);
          assertEquals("persisted", cm.getFreeText());
          assertEquals(0.6, cm.getTemperature());
          assertEquals(OutputMode.Chat, cm.getOuputMode());
        }

        @Test
        void loadConfig_withActiveEditor_changesDefaultButKeepsEditorConfig() {
          var source = newAdapter(new CapturingListener());
          source.setModel(MODEL);
          source.setSystemFree("persisted");
          source.setTemperature(0.6);
          IMemento memento = memento();
          source.saveConfig(memento);
          cm.setSystemFree("default");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          cm.setTemperature(0.9);
          cm.loadConfig(memento);
          // editor config is untouched and still the active one
          assertEquals("free A", cm.getFreeText());
          assertEquals(0.9, cm.getTemperature());
          // the persisted values ended up in the default config
          activate(null);
          assertEquals("persisted", cm.getFreeText());
          assertEquals(0.6, cm.getTemperature());
          // and the editor config is still intact
          activate(EDITOR_A);
          assertEquals("free A", cm.getFreeText());
          assertEquals(0.9, cm.getTemperature());
        }

        @Test
        void loadConfig_withoutPersistedData_keepsAllConfigs() {
          cm.setSystemFree("default");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          cm.loadConfig(memento());
          cm.loadConfig(null);
          assertEquals("free A", cm.getFreeText());
          activate(null);
          assertEquals("default", cm.getFreeText());
        }

        @Test
        void saveAndLoad_roundTripKeepsEditorConfigsOutOfDefault() {
          cm.setTemperature(0.3);
          activate(EDITOR_A);
          cm.setTemperature(0.9);
          activate(null);
          IMemento memento = memento();
          cm.saveConfig(memento);
          var restored = newAdapter(new CapturingListener());
          restored.setModel(MODEL);
          restored.loadConfig(memento);
          assertEquals(0.3, restored.getTemperature());
          assertNull(memento.getChild("unknown"));
        }
      }
  reason: Neuen Test ConfigManagerAdapterTest im Package xy.ai.workbench.eclipse unter /home/user/xyan/xy.ai.workbench/test anlegen
```
/answer ff50-13b-0 allow
ReasoningToken: 447
Control Request:
```yaml
id: ff50-13c-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    id: ConfigManagerAdapterTest.switchToSameEditor_isIgnored
    old_text: |2-
          List<Double> temps = new ArrayList<>();
          cm.addTemperatureObs(temps::add, false);
          // no editor is active at the start
          activate(null);
          assertTrue(temps.isEmpty());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
    new_text: |2-
          activate(EDITOR_A);
          cm.setTemperature(0.9);
          activate(null);
          List<Double> temps = new ArrayList<>();
          cm.addTemperatureObs(temps::add, false);
          // no editor is active: nothing to switch
          activate(null);
          assertTrue(temps.isEmpty());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
          activate(EDITOR_A);
          assertEquals(1, temps.size());
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    id: ConfigManagerAdapterTest.saveConfig_withActiveEditor_storesEditorConfig
    old_text: |2-
          cm.setSystemFree("default");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          IMemento memento = memento();
          cm.saveConfig(memento);
          String json = memento.getChild("cfg").getString("json");
          assertTrue(json.contains("free A"), json);
          assertTrue(!json.contains("default"), json);
    new_text: |2-
          cm.setSystemFree("base-text");
          activate(EDITOR_A);
          cm.setSystemFree("free A");
          IMemento memento = memento();
          cm.saveConfig(memento);
          String json = memento.getChild("cfg").getString("json");
          assertTrue(json.contains("free A"), json);
          assertTrue(!json.contains("base-text"), json);
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    id: ConfigManagerAdapterTest.saveAndLoad_roundTripKeepsEditorConfigsOutOfDefault
    old_text: |2-
          assertEquals(0.3, restored.getTemperature());
          assertNull(memento.getChild("unknown"));
    new_text: |2-
          assertEquals(0.3, restored.getTemperature());
          restored.setManagerEditorCheck();
  reason: "Testfehler korrigieren: Wechsel auf Editor ohne eigene Config ist dieselbe Instanz und löst keine Benachrichtigung aus; unsichere Assertions entfernen"
```
/answer ff50-13c-0 allow
Control Request:
```yaml
id: ff50-13d-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    id: ConfigManagerAdapterTest.saveAndLoad_roundTripKeepsEditorConfigsOutOfDefault
    old_text: |2-
          assertEquals(0.3, restored.getTemperature());
          restored.setManagerEditorCheck();
    new_text: "    assertEquals(0.3, restored.getTemperature());"
  - path: /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
    id: ConfigManagerAdapterTest.saveAndLoad_roundTripKeepsEditorConfigsOutOfDefault
    old_text: void saveAndLoad_roundTripKeepsEditorConfigsOutOfDefault()
    new_text: void saveAndLoad_roundTripOfDefaultConfig_ignoresEditorConfigs()
  reason: "Versehentlich eingefügte, nicht existierende Methode entfernen und ungenutzten Import bereinigen"
```
/answer ff50-13d-0 allow
ReasoningToken: 104
Control Request:
```yaml
id: ff50-13e-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse
    pattern: assertNull|setManagerEditorCheck
    intent: check_existence
    limit: 5
  reason: Restreferenzen auf assertNull prüfen
```
/answer ff50-13e-0 allow
Control Request:
```yaml
id: ff50-13f-13e
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse
```
/answer ff50-13f-13e allow
ReasoningToken: 90
Control Request:
```yaml
id: ff50-140-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse
    pattern: assertNull|setManagerEditorCheck
    file_include_mask:
    - '*.java'
    intent: check_existence
    limit: 5
  reason: Restreferenzen prüfen (mit Dateimaske)
```
/answer ff50-140-0 allow
Control Request:
```yaml
id: ff50-141-140
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse
```
/answer ff50-141-140 allow
Result Stats: id=55b58d54-5d3c-4710-ab31-7ae67759ffa3, total: 90730, in: 38, out: 26767, reason: 37, read: 609057, write: 63925, start: 1796215682030, end: 1796215691641, time: 9565, total: 225017, io: 0, control: 46, sent: 0, recv: 263
ReasoningToken: 37
Ich habe den Test angelegt, aber nichts kompiliert oder ausgeführt:

`/home/user/xyan/xy.ai.workbench/test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java`

Er liegt im selben Package wie `ConfigManagerAdapter`, also `xy.ai.workbench.eclipse`. Die Editorwechsel- und Default-Config-Logik steckt im Adapter, nicht in `ConfigManager`, deshalb testet er den Adapter.

Der Test braucht keine laufende Workbench. Er ersetzt Eclipse-Teile (`ITextEditor`, `IFileEditorInput`, `IFile`, `IPath`, `IMemento`) durch `java.lang.reflect.Proxy`, also ohne Mockito. Ein `ActiveEditorListener`-Subclass fängt den Editor-Observer des Adapters ab, damit der Test Editorwechsel auslösen kann.

## Abgedeckt (16 Tests)

**Editorwechsel**
- Der Adapter registriert seinen Editor-Observer.
- Beim Wechsel erhalten die Observer die Werte der Ziel-Config (Temperatur, FreeText, OutputMode).
- Derselbe Editor noch einmal oder kein Editor aktiv löst keine Benachrichtigung aus.
- Ein Editor ohne auflösbare Workspace-Datei verwendet die Default-Config.
- Zwei Editor-Configs bleiben unabhängig voneinander.
- Beim Wechsel A → B → A stimmen die Werte von A wieder.

**Default-Config und Copy-on-Write**
- Ohne Editor landen Änderungen in der Default-Config.
- Die erste Änderung in einem Editor legt eine eigene Kopie an. Die Default-Config bleibt unverändert.
- Ein unveränderter Wert legt keine Editor-Config an.
- Eine spätere Änderung der Default-Config betrifft eine bestehende Editor-Config nicht.

**Speichern und Laden**
- `saveConfig` schreibt die aktive Config als JSON ins Memento. Mit aktivem Editor ist das die Editor-Config.
- `loadConfig` stellt die Default-Config wieder her.
- Bei aktivem Editor ändert `loadConfig` nur die Default-Config. Die Editor-Config bleibt aktiv und unverändert.
- Ohne gespeicherte Daten oder mit `null` bleibt alles unverändert.
- Ein Round-Trip der Default-Config ignoriert Editor-Configs.

## Zu beachten
- Ob `new CapturingListener()` ohne Workbench funktioniert, habe ich nicht geprüft. Es setzt voraus, dass `ActiveEditorListener` einen Standardkonstruktor hat und `EditorChangeListener` keine Workbench braucht.
- Der Test setzt außerdem einen öffentlichen oder geschützten `MCPClient`-Konstruktor ohne Argumente voraus.
- Ich habe bewusst keinen Test für die mögliche Auffälligkeit geschrieben: Ein neuer Editor ohne eigene Config übernimmt per `getOrDefault(key, cfg)` die Config des zuvor aktiven Editors statt `defaultCfg`. Der Test `editorConfigs_areIndependentOfEachOther` bleibt in beiden Varianten grün. Sobald du entschieden hast, was gewollt ist, kann ich einen festschreibenden Test ergänzen.
- Nicht abgedeckt ist noch der Fall, dass das Modell einer Config nicht in den freigeschalteten Modellen steht. Dann ruft `applyConfig` über `updateEnabledModels` `setModel` auf und löst Copy-on-Write aus. Dafür bräuchte der Test Modell-Resolver mit echten Modellen.
