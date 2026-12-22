package xy.ai.conscious.core;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.function.Consumer;
import java.util.stream.Collectors;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.autoapprove.rules.RuleSettings;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.model.resolver.ModelResolverRegistry;

public class ConfigManager {
  private ModelResolverRegistry resolverRegistry;
  protected SessionConfig cfg;
  private Model[] enabledModels = new Model[0];
  private AgentProfile[] enabledProfiles = new AgentProfile[0];
  private List<Consumer<SessionConfig>> systemPromptObs = new ArrayList<>();
  private List<Consumer<String>> systemFreeObs = new ArrayList<>();
  private List<Consumer<String>> mcpcIgnoreAdditionsObs = new ArrayList<>();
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
  private List<Consumer<AgentProfile[]>> enabledProfilesObs = new ArrayList<>();
  private List<Consumer<Double>> temperatureObs = new ArrayList<>();
  private List<Consumer<Double>> topPObs = new ArrayList<>();
  private List<Consumer<OutputMode>> outputModeObs = new ArrayList<>();
  private List<Consumer<String[]>> enabledToolsObs = new ArrayList<>();
  private List<Consumer<Map<String, RuleSettings>>> ruleSettingsObs = new ArrayList<>();

  public ConfigManager(MCPClient mcpClient, IFileCache cache) {
    resolverRegistry = new ModelResolverRegistry(cache);
    mcpClient.addConnectObserver(resolverRegistry);
  }

  protected void ensureOwnConfig() {
  }

  /**
   * hook, called whenever a prompt is triggered with the active config
   */
  public void promptTriggered() {
  }

  public void clearObserver() {
    systemPromptObs.clear();
    systemFreeObs.clear();
    mcpcIgnoreAdditionsObs.clear();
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

  public void applyConfig(SessionConfig target) {
    if (target == cfg)
      return;
    cfg = target;
    systemPromptObs.forEach(c -> c.accept(cfg));
    systemFreeObs.forEach(c -> c.accept(cfg.freeText));
    mcpcIgnoreAdditionsObs.forEach(c -> c.accept(cfg.getMcpcIgnoreAdditions()));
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

  public void setKey(String keys) {
    if (Objects.equals(cfg.getKeys(), keys))
      return;
    ensureOwnConfig();
    cfg.setKeys(keys);
    String[] keysa = cfg.keys.split(",");
    updateEnabledModels(keysa);
    for (String key : keysa) keyObs.forEach(c -> c.accept(key));
  }

  public void setMaxOutputTokens(Long maxOutputTokens) {
    maxOutputTokens = (long) getCapabilities().alignOutpuTokens(maxOutputTokens.intValue());
    if (Objects.equals(cfg.getMaxOutputTokens(), maxOutputTokens))
      return;
    ensureOwnConfig();
    cfg.setMaxOutputTokens(maxOutputTokens);
    outTokenObs.forEach(c -> c.accept(cfg.maxOutputTokens));
  }

  public void setTemperature(Double temp) {
    temp = getCapabilities().alignTemperature(temp);
    var old = cfg.getTemperature();
    if (Objects.equals(temp, old) || (temp != null && old != null && Math.abs(temp - old) < 0.01))
      return;
    ensureOwnConfig();
    cfg.setTemperature(temp);
    temperatureObs.forEach(c -> c.accept(cfg.temperature));
  }

  public void setTopP(Double topP) {
    topP = getCapabilities().alignTopP(topP);
    var old = cfg.getTopP();
    if (Objects.equals(topP, old) || (topP != null && old != null && Math.abs(topP - old) < 0.01))
      return;
    ensureOwnConfig();
    cfg.setTopP(topP);
    topPObs.forEach(c -> c.accept(cfg.topP));
  }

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
    retainAvailableTools();
    modelObs.forEach(c -> c.accept(model));
  }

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

  public void setReasoningBudget(Integer reasoningBudget) {
    reasoningBudget = getCapabilities().alignBudget(reasoningBudget);
    if (Objects.equals(cfg.getReasoningBudget(), reasoningBudget))
      return;
    ensureOwnConfig();
    cfg.setReasoningBudget(reasoningBudget);
    budgetObs.forEach(c -> c.accept(cfg.reasoningBudget));
  }

  public void setReasoning(Reasoning reasoning) {
    if (Objects.equals(cfg.getReasoning(), reasoning))
      return;
    ensureOwnConfig();
    cfg.setReasoning(reasoning);
    reasonObs.forEach(c -> c.accept(cfg.reasoning));
  }

  public void setCacheMode(CacheMode cacheMode) {
    if (Objects.equals(cfg.getCacheMode(), cacheMode))
      return;
    ensureOwnConfig();
    cfg.setCacheMode(cacheMode);
    cacheObs.forEach(c -> c.accept(cfg.cacheMode));
  }

  public void setProfile(AgentProfile profile) {
    if (Objects.equals(cfg.getProfile(), profile))
      return;
    ensureOwnConfig();
    cfg.setProfile(profile);
    profileObs.forEach(c -> c.accept(cfg.profile));
  }

  public void setSystemPrompt(String[] systemPrompt) {
    if (Arrays.equals(this.getSystemPrompt(), systemPrompt))
      return;
    ensureOwnConfig();
    cfg.setSystemPrompt(systemPrompt);
    systemPromptObs.forEach(c -> c.accept(cfg));
    inputModeObs.forEach(c -> c.accept(InputMode.SystemPrompt));
  }

  public void setSystemFree(String freeText) {
    if (Objects.equals(cfg.getFreeText(), freeText))
      return;
    ensureOwnConfig();
    cfg.setFreeText(freeText);
    systemFreeObs.forEach(c -> c.accept(cfg.freeText));
    inputModeObs.forEach(c -> c.accept(InputMode.SystemPrompt));
  }

  public void setEnabledTools(String[] enabledTools) {
    if (Arrays.equals(cfg.getEnabledTools(), enabledTools))
      return;
    ensureOwnConfig();
    cfg.setEnabledTools(enabledTools);
    enabledToolsObs.forEach(c -> c.accept(enabledTools));
  }

  public void setOuputMode(OutputMode ouputMode) {
    if (Objects.equals(cfg.ouputMode, ouputMode))
      return;
    ensureOwnConfig();
    cfg.ouputMode = ouputMode;
    outputModeObs.forEach(c -> c.accept(cfg.ouputMode));
  }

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

  public String getKeys() {
    return cfg.getKeys();
  }

  public Long getMaxOutputTokens() {
    return cfg.getMaxOutputTokens();
  }

  public Double getTemperature() {
    return cfg.getTemperature();
  }

  public Double getTopP() {
    return cfg.getTopP();
  }

  public Model getModel() {
    return cfg.getModel();
  }

  public Integer getReasoningBudget() {
    return cfg.getReasoningBudget();
  }

  public AgentProfile getProfile() {
    return cfg.getProfile();
  }

  public Reasoning getReasoning() {
    return cfg.getReasoning();
  }

  public CacheMode getCacheMode() {
    return cfg.getCacheMode();
  }

  public String[] getSystemPrompt() {
    return cfg.getSystemPrompt();
  }

  public String getFreeText() {
    return cfg.getFreeText();
  }

  public OutputMode getOuputMode() {
    return cfg.ouputMode;
  }

  public boolean isInputEnabled(InputMode mode) {
    return cfg.isInputEnabled(mode);
  }

  public void addSystemPromptObs(Consumer<SessionConfig> obs, boolean initialize) {
    systemPromptObs.add(obs);
    if (initialize)
      obs.accept(cfg);
  }

  public void addSystemFreeObs(Consumer<String> obs, boolean initialize) {
    systemFreeObs.add(obs);
    if (initialize)
      obs.accept(cfg.freeText);
  }

  public void setMcpcIgnoreAdditions(String mcpcIgnoreAdditions) {
    if (Objects.equals(cfg.getMcpcIgnoreAdditions(), mcpcIgnoreAdditions))
      return;
    ensureOwnConfig();
    cfg.setMcpcIgnoreAdditions(mcpcIgnoreAdditions);
    mcpcIgnoreAdditionsObs.forEach(c -> c.accept(cfg.getMcpcIgnoreAdditions()));
  }

  public String getMcpcIgnoreAdditions() {
    return cfg.getMcpcIgnoreAdditions();
  }

  public void addMcpcIgnoreAdditionsObs(Consumer<String> obs, boolean initialize) {
    mcpcIgnoreAdditionsObs.add(obs);
    if (initialize)
      obs.accept(cfg.getMcpcIgnoreAdditions());
  }

  public void addProfileObs(Consumer<AgentProfile> obs, boolean initialize) {
    profileObs.add(obs);
    if (initialize)
      obs.accept(cfg.profile);
  }

  public void addTemperatureObs(Consumer<Double> obs, boolean initialize) {
    temperatureObs.add(obs);
    if (initialize)
      obs.accept(cfg.temperature);
  }

  public void addTopPObs(Consumer<Double> obs, boolean initialize) {
    topPObs.add(obs);
    if (initialize)
      obs.accept(cfg.topP);
  }

  public void addInputObs(Consumer<boolean[]> obs, boolean initialize) {
    inputObs.add(obs);
    if (initialize)
      obs.accept(cfg.inputModes);
  }

  public void addBudgetObs(Consumer<Integer> obs, boolean initialize) {
    budgetObs.add(obs);
    if (initialize)
      obs.accept(cfg.reasoningBudget);
  }

  public void addReasoningObs(Consumer<Reasoning> obs, boolean initialize) {
    reasonObs.add(obs);
    if (initialize)
      obs.accept(cfg.reasoning);
  }

  public void addCacheObs(Consumer<CacheMode> obs, boolean initialize) {
    cacheObs.add(obs);
    if (initialize)
      obs.accept(cfg.cacheMode);
  }

  public void addKeyObs(Consumer<String> obs, boolean initialize) {
    keyObs.add(obs);
    if (initialize && cfg.keys != null)
      for (String key : cfg.keys.split(",")) obs.accept(key);
  }

  public void addModelObs(Consumer<Model> obs, boolean initialize) {
    modelObs.add(obs);
    if (initialize)
      obs.accept(cfg.model);
  }

  public void addOutputTokenObs(Consumer<Long> obs, boolean initialize) {
    outTokenObs.add(obs);
    if (initialize)
      obs.accept(cfg.maxOutputTokens);
  }

  public void addEnabledModelsObs(Consumer<Model[]> obs, boolean initialize) {
    enabledModelsObs.add(obs);
    if (initialize)
      obs.accept(enabledModels);
  }

  public void addEnabledProfilesObs(Consumer<AgentProfile[]> obs, boolean initialize) {
    enabledProfilesObs.add(obs);
    if (initialize)
      obs.accept(enabledProfiles);
  }

  public void addInputModeObs(Consumer<InputMode> obs) {
    inputModeObs.add(obs);
  }

  public void addOutputModeObs(Consumer<OutputMode> obs, boolean initialize) {
    outputModeObs.add(obs);
    if (initialize)
      obs.accept(cfg.ouputMode);
  }

  public void addEnabledToolsObs(Consumer<String[]> obs, boolean initialize) {
    enabledToolsObs.add(obs);
    if (initialize)
      obs.accept(cfg.getEnabledTools());
  }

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

  public void setEnabledProfiles(AgentProfile[] enabledProfiles) {
    if (Arrays.equals(this.enabledProfiles, enabledProfiles))
      return;
    this.enabledProfiles = enabledProfiles;
    enabledProfilesObs.forEach(c -> c.accept(enabledProfiles));
  }

  public Model[] getEnabledModels() {
    return enabledModels;
  }

  public String[] getReasonings() {
    Reasoning[] reasonings = getCapabilities().getReasonings();
    String[] options = Arrays.stream(reasonings).map((m) -> m.name()).collect(Collectors.toList()).toArray(new String[0]);
    return options;
  }

  public Capabilities getCapabilities() {
    return cfg.model.cap;
  }

  public String[] getEnabledTools() {
    return cfg.getEnabledTools();
  }

  /**
   * Replaces the per-rule overrides. Callers pass only settings that deviate from
   * the rule defaults; rules without an entry use their defaults.
   */
  public void setRuleSettings(Map<String, RuleSettings> ruleSettings) {
    Map<String, RuleSettings> copy = RuleSettings.copyOf(ruleSettings);
    copy.values().removeIf(RuleSettings::isEmpty);
    if (Objects.equals(cfg.getRuleSettings(), copy))
      return;
    ensureOwnConfig();
    cfg.setRuleSettings(copy);
    ruleSettingsObs.forEach(c -> c.accept(getRuleSettings()));
  }

  /**
   * Deep copy of the per-rule overrides.
   */
  public Map<String, RuleSettings> getRuleSettings() {
    return RuleSettings.copyOf(cfg.getRuleSettings());
  }

  public void addRuleSettingsObs(Consumer<Map<String, RuleSettings>> obs, boolean initialize) {
    ruleSettingsObs.add(obs);
    if (initialize)
      obs.accept(getRuleSettings());
  }
}
