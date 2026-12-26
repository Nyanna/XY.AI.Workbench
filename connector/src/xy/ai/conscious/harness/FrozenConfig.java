package xy.ai.conscious.harness;

import java.util.Arrays;
import java.util.List;
import java.util.Map;
import xy.ai.conscious.autoapprove.rules.RuleSettings;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.core.OutputMode;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.tools.Hash;

public class FrozenConfig {
  public Model model;
  public String keys;
  public final AgentProfile profile;
  public final Reasoning reasoning;
  public final List<String> tools;
  public final List<String> systemPrompt;
  public final String systemFreeText;
  public final Double topP;
  public final Double temperature;
  public final Long maxOutputTokens;
  public final Integer reasoningBudget;
  public final CacheMode cacheMode;
  public final OutputMode outputMode;
  /**
   * Session-specific additional .mcpcignore allow lines. Not part of the hash:
   * it can be changed at any time within the same session.
   */
  public final String mcpcIgnoreAdditions;
  /**
   * Rule id to settings deviating from the rule defaults. Not part of the hash:
   * it only steers the evaluation of answers, not the session.
   */
  public final Map<String, RuleSettings> ruleSettings;
  private String hash;

  private FrozenConfig(String keys, Model model, AgentProfile profile, Reasoning reasoning, List<String> tools, List<String> systemPrompt, String systemFreeText, Double topP, Double temperature, Long maxOutputTokens, Integer reasoningBudget, CacheMode cacheMode, OutputMode outputMode, String mcpcIgnoreAdditions, Map<String, RuleSettings> ruleSettings) {
    this.keys = keys;
    this.model = model;
    this.profile = profile;
    this.reasoning = reasoning;
    this.tools = tools;
    this.systemPrompt = systemPrompt;
    this.systemFreeText = systemFreeText;
    this.topP = topP;
    this.temperature = temperature;
    this.maxOutputTokens = maxOutputTokens;
    this.reasoningBudget = reasoningBudget;
    this.cacheMode = cacheMode;
    this.outputMode = outputMode;
    this.mcpcIgnoreAdditions = mcpcIgnoreAdditions;
    this.ruleSettings = Map.copyOf(RuleSettings.copyOf(ruleSettings));
  }

  public FrozenConfig copy() {
    return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, systemFreeText, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, outputMode, mcpcIgnoreAdditions, ruleSettings);
  }

  public FrozenConfig withOutputMode(OutputMode mode) {
    return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, systemFreeText, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, mode, mcpcIgnoreAdditions, ruleSettings);
  }

  public static FrozenConfig from(ConfigManager cfg) {
    List<String> systemPrompt = null;
    String systemFreeText = null;
    if (cfg.isInputEnabled(InputMode.SystemPrompt)) {
      String[] rawPrompt = cfg.getSystemPrompt();
      systemPrompt = Arrays.stream(rawPrompt != null ? rawPrompt : new String[0]).filter(e -> !e.startsWith("#")).toList();
      String freeText = cfg.getFreeText();
      if (freeText != null && !freeText.isBlank())
        systemFreeText = freeText;
    }
    String[] rawTools = cfg.isInputEnabled(InputMode.Tools) ? cfg.getEnabledTools() : null;
    List<String> tools = List.of(rawTools != null ? rawTools : new String[0]);
    String keys = cfg.getKeys();
    for (String key : keys.split(",")) if (cfg.getModel().cap.acceptsKey(key))
      keys = key;
    return new FrozenConfig(keys, cfg.getModel(), cfg.getProfile(), cfg.getReasoning(), tools, systemPrompt, systemFreeText, cfg.getTopP(), cfg.getTemperature(), cfg.getMaxOutputTokens(), cfg.getReasoningBudget(), cfg.getCacheMode(), cfg.getOuputMode(), cfg.getMcpcIgnoreAdditions(), cfg.getRuleSettings());
  }

  public boolean hasSystemPrompt() {
    return systemPrompt != null && systemPrompt.stream().anyMatch(e -> !e.isBlank()) || systemFreeText != null;
  }

  /**
   * Unrendered system prompt used for session identity; null when disabled.
   */
  public String rawSystemPrompt() {
    if (systemPrompt == null)
      return null;
    String entries = String.join("\n", systemPrompt);
    return systemFreeText == null ? entries : entries + "\n\n" + systemFreeText;
  }

  /**
   * Deterministic hash over exactly: model, profile, reasoning, tools,
   * systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget.
   */
  public String getHash() {
    if (hash == null)
      hash = computeHash();
    return hash;
  }

  private String computeHash() {
    String input = (model != null ? model.apiName : "") + "|" + (profile != null ? profile.name : "") + "|" + (reasoning != null ? reasoning.name() : "") + "|" + String.join(",", tools) + "|" + systemPrompt + "|" + systemFreeText + "|" + topP + "|" + temperature + "|" + maxOutputTokens + "|" + reasoningBudget;
    return Hash.hash(input);
  }
}
