package xy.ai.conscious.core;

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
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.model.resolver.ModelResolverRegistry;

class ConfigManagerTest {
  /**
   * Model with narrow, easily checkable limits.
   */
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

  /**
   * Records the observers the ConfigManager registers at the MCP client.
   */
  private static class CapturingClient extends MCPClient {
    final List<IConnectObserver> observers = new ArrayList<>();

    @Override
    public void addConnectObserver(IConnectObserver observer) {
      observers.add(observer);
    }
  }

  /**
   * Counts calls of the copy-on-write hook.
   */
  private static class CountingConfigManager extends ConfigManager {
    int ownConfigCalls;

    CountingConfigManager(MCPClient client, xy.ai.conscious.api.ext.IFileCache cache) {
      super(client, cache);
    }

    @Override
    protected void ensureOwnConfig() {
      ownConfigCalls++;
    }
  }

  /**
   * File cache storing everything below the given directory (never the real tmp dir).
   */
  private static xy.ai.conscious.api.ext.IFileCache cacheIn(File dir) {
    return new xy.ai.conscious.api.ext.IFileCache() {

      @Override
      public File getFile(String fileName) {
        return new File(dir, fileName);
      }
    };
  }
  private CapturingClient client;
  private CountingConfigManager cm;

  @BeforeEach
  void setUp(@TempDir Path tmp) {
    client = new CapturingClient();
    cm = new CountingConfigManager(client, cacheIn(tmp.toFile()));
    cm.applyConfig(new SessionConfig());
    cm.setModel(MODEL);
    cm.ownConfigCalls = 0;
  }

  // ---------------------------------------------------------------- construction
  @Test
  void constructor_registersModelResolverAsConnectObserver() {
    assertEquals(1, client.observers.size());
    assertInstanceOf(ModelResolverRegistry.class, client.observers.get(0));
  }

  // ---------------------------------------------------------------- applyConfig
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

  @Test
  void applyConfig_sameInstanceAgain_isIgnored() {
    var target = new SessionConfig();
    cm.applyConfig(target);
    List<Double> temps = new ArrayList<>();
    cm.addTemperatureObs(temps::add, false);
    cm.applyConfig(target);
    assertTrue(temps.isEmpty());
  }

  @Test
  void applyConfig_withoutKeys_resultsInNoEnabledModels() {
    var target = new SessionConfig();
    target.keys = null;
    cm.applyConfig(target);
    assertEquals(0, cm.getEnabledModels().length);
  }

  // ---------------------------------------------------------------- observers
  @Test
  void addObserver_initializeTrue_deliversCurrentValueImmediately() {
    List<Double> temps = new ArrayList<>();
    cm.addTemperatureObs(temps::add, true);
    assertEquals(List.of(cm.getTemperature()), temps);
  }

  @Test
  void addObserver_initializeFalse_deliversNothingImmediately() {
    List<Double> temps = new ArrayList<>();
    cm.addTemperatureObs(temps::add, false);
    assertTrue(temps.isEmpty());
  }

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

  // ---------------------------------------------------------------- model
  @Test
  void setModel_alignsDependentSettingsToCapabilities() {
    assertSame(MODEL, cm.getModel());
    assertEquals(Reasoning.low, cm.getReasoning());
    assertEquals(1000L, cm.getMaxOutputTokens());
    assertEquals(100, cm.getReasoningBudget());
    assertEquals(AgentProfile.code, cm.getProfile());
    assertEquals(CacheMode.Minutes_5, cm.getCacheMode());
    assertArrayEquals(new Object[] { Reasoning.low, Reasoning.high }, MODEL.cap.getReasonings());
  }

  @Test
  void setModel_withoutProfilesAndCacheModes_fallsBackToDefaults() {
    cm.setModel(OTHER);
    assertSame(OTHER, cm.getModel());
    assertEquals(Reasoning.medium, cm.getReasoning());
    assertEquals(500L, cm.getMaxOutputTokens());
    assertEquals(50, cm.getReasoningBudget());
    assertNull(cm.getProfile());
    assertEquals(CacheMode.Default, cm.getCacheMode());
  }

  @Test
  void setModel_updatesEnabledProfiles() {
    List<AgentProfile[]> seen = new ArrayList<>();
    cm.addEnabledProfilesObs(seen::add, false);
    cm.setModel(OTHER);
    assertEquals(1, seen.size());
    assertEquals(0, seen.get(0).length);
  }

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

  @Test
  void getReasonings_returnsNamesOfModelReasonings() {
    assertArrayEquals(new String[] { "low", "high" }, cm.getReasonings());
  }

  @Test
  void getCapabilities_belongToCurrentModel() {
    assertSame(MODEL.cap, cm.getCapabilities());
  }

  // ---------------------------------------------------------------- numeric settings
  @Test
  void setTemperature_isClampedToCapabilities() {
    List<Double> seen = new ArrayList<>();
    cm.addTemperatureObs(seen::add, false);
    cm.setTemperature(5.0);
    assertEquals(1.0, cm.getTemperature());
    assertEquals(List.of(1.0), seen);
  }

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

  @Test
  void setTemperature_changeAboveTolerance_isApplied() {
    cm.setTemperature(0.5);
    List<Double> seen = new ArrayList<>();
    cm.addTemperatureObs(seen::add, false);
    cm.setTemperature(0.6);
    assertEquals(0.6, cm.getTemperature());
    assertEquals(List.of(0.6), seen);
  }

  @Test
  void setTopP_isClampedAndToleranceIsRespected() {
    List<Double> seen = new ArrayList<>();
    cm.addTopPObs(seen::add, false);
    cm.setTopP(3.0);
    assertEquals(1.0, cm.getTopP());
    cm.setTopP(0.995);
    assertEquals(1.0, cm.getTopP());
    assertEquals(List.of(1.0), seen);
  }

  @Test
  void setMaxOutputTokens_isClampedToCapabilities() {
    List<Long> seen = new ArrayList<>();
    cm.addOutputTokenObs(seen::add, false);
    cm.setMaxOutputTokens(10L);
    assertEquals(100L, cm.getMaxOutputTokens());
    cm.setMaxOutputTokens(5000L);
    assertEquals(1000L, cm.getMaxOutputTokens());
    cm.setMaxOutputTokens(5000L);
    assertEquals(List.of(100L, 1000L), seen);
  }

  @Test
  void setReasoningBudget_isClampedToCapabilities() {
    List<Integer> seen = new ArrayList<>();
    cm.addBudgetObs(seen::add, false);
    cm.setReasoningBudget(1);
    assertEquals(10, cm.getReasoningBudget());
    cm.setReasoningBudget(50);
    assertEquals(50, cm.getReasoningBudget());
    assertEquals(List.of(10, 50), seen);
  }

  // ---------------------------------------------------------------- simple enum/object settings
  @Test
  void setReasoning_notifiesOnlyOnChange() {
    List<Reasoning> seen = new ArrayList<>();
    cm.addReasoningObs(seen::add, false);
    cm.setReasoning(Reasoning.low);
    cm.setReasoning(Reasoning.high);
    cm.setReasoning(Reasoning.high);
    assertEquals(List.of(Reasoning.high), seen);
    assertEquals(Reasoning.high, cm.getReasoning());
  }

  @Test
  void setCacheMode_notifiesOnlyOnChange() {
    List<CacheMode> seen = new ArrayList<>();
    cm.addCacheObs(seen::add, false);
    cm.setCacheMode(CacheMode.Minutes_5);
    cm.setCacheMode(CacheMode.Disabled);
    cm.setCacheMode(CacheMode.Disabled);
    assertEquals(List.of(CacheMode.Disabled), seen);
    assertEquals(CacheMode.Disabled, cm.getCacheMode());
  }

  @Test
  void setProfile_notifiesOnlyOnChange() {
    List<AgentProfile> seen = new ArrayList<>();
    cm.addProfileObs(seen::add, false);
    cm.setProfile(AgentProfile.code);
    cm.setProfile(AgentProfile.basic);
    assertEquals(List.of(AgentProfile.basic), seen);
    assertEquals(AgentProfile.basic, cm.getProfile());
  }

  @Test
  void setOuputMode_notifiesOnlyOnChange() {
    List<OutputMode> seen = new ArrayList<>();
    cm.addOutputModeObs(seen::add, false);
    cm.setOuputMode(cm.getOuputMode());
    assertTrue(seen.isEmpty());
    cm.setOuputMode(OutputMode.Chat);
    assertEquals(List.of(OutputMode.Chat), seen);
    assertEquals(OutputMode.Chat, cm.getOuputMode());
  }

  @Test
  void setEnabledTools_comparesByContent() {
    List<String[]> seen = new ArrayList<>();
    cm.addEnabledToolsObs(seen::add, false);
    cm.setEnabledTools(new String[] { "a", "b" });
    cm.setEnabledTools(new String[] { "a", "b" });
    assertEquals(1, seen.size());
    assertArrayEquals(new String[] { "a", "b" }, cm.getEnabledTools());
  }

  // ---------------------------------------------------------------- prompts
  @Test
  void setSystemPrompt_notifiesPromptAndInputModeObservers() {
    List<SessionConfig> prompts = new ArrayList<>();
    List<InputMode> modes = new ArrayList<>();
    cm.addSystemPromptObs(prompts::add, false);
    cm.addInputModeObs(modes::add);
    cm.setSystemPrompt(new String[] { "one", "two" });
    cm.setSystemPrompt(new String[] { "one", "two" });
    assertEquals(1, prompts.size());
    assertEquals(List.of(InputMode.SystemPrompt), modes);
    assertArrayEquals(new String[] { "one", "two" }, cm.getSystemPrompt());
  }

  @Test
  void setSystemFree_notifiesFreeTextAndInputModeObservers() {
    List<String> texts = new ArrayList<>();
    List<InputMode> modes = new ArrayList<>();
    cm.addSystemFreeObs(texts::add, false);
    cm.addInputModeObs(modes::add);
    cm.setSystemFree("hello");
    cm.setSystemFree("hello");
    assertEquals(List.of("hello"), texts);
    assertEquals(List.of(InputMode.SystemPrompt), modes);
    assertEquals("hello", cm.getFreeText());
  }

  // ---------------------------------------------------------------- keys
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

  @Test
  void setKey_withSeveralKeys_notifiesEachKey() {
    List<String> seen = new ArrayList<>();
    cm.addKeyObs(seen::add, false);
    cm.setKey("a,b");
    assertEquals(List.of("a", "b"), seen);
  }

  @Test
  void setKey_updatesEnabledModels() {
    List<Model[]> seen = new ArrayList<>();
    cm.addEnabledModelsObs(seen::add, false);
    cm.setKey("none");
    assertFalse(seen.isEmpty());
    assertNotNull(cm.getEnabledModels());
    assertSame(seen.get(seen.size() - 1), cm.getEnabledModels());
  }

  // ---------------------------------------------------------------- input modes
  @Test
  void inputModes_defaultsFromSessionConfig() {
    assertTrue(cm.isInputEnabled(InputMode.SystemPrompt));
    assertTrue(cm.isInputEnabled(InputMode.Tools));
    assertFalse(cm.isInputEnabled(InputMode.Selection));
    assertFalse(cm.isInputEnabled(InputMode.Converter));
  }

  @Test
  void setInputMode_unchangedState_isIgnored() {
    List<InputMode> modes = new ArrayList<>();
    cm.addInputModeObs(modes::add);
    cm.setInputMode(InputMode.Tools, true);
    cm.setInputMode(InputMode.Selection, false);
    assertTrue(modes.isEmpty());
    assertEquals(0, cm.ownConfigCalls);
  }

  @Test
  void setInputMode_disable_notifiesWithUpdatedFlags() {
    List<boolean[]> flags = new ArrayList<>();
    List<InputMode> modes = new ArrayList<>();
    cm.addInputObs(f -> flags.add(f.clone()), false);
    cm.addInputModeObs(modes::add);
    cm.setInputMode(InputMode.Tools, false);
    assertFalse(cm.isInputEnabled(InputMode.Tools));
    assertEquals(1, flags.size());
    assertFalse(flags.get(0)[InputMode.Tools.ordinal()]);
    assertEquals(List.of(InputMode.Tools), modes);
  }

  @Test
  void setInputMode_converterAndSelectionAreMutuallyExclusive() {
    List<InputMode> modes = new ArrayList<>();
    cm.addInputModeObs(modes::add);
    cm.setInputMode(InputMode.Selection, true);
    assertTrue(cm.isInputEnabled(InputMode.Selection));
    modes.clear();
    cm.setInputMode(InputMode.Converter, true);
    assertTrue(cm.isInputEnabled(InputMode.Converter));
    assertFalse(cm.isInputEnabled(InputMode.Selection));
    assertEquals(List.of(InputMode.Selection, InputMode.Converter), modes);
  }

  @Test
  void setInputMode_otherModesAreNotExclusive() {
    cm.setInputMode(InputMode.Selection, true);
    cm.setInputMode(InputMode.Tools, true);
    cm.setInputMode(InputMode.SystemPrompt, true);
    assertTrue(cm.isInputEnabled(InputMode.Selection));
    assertTrue(cm.isInputEnabled(InputMode.Tools));
    assertTrue(cm.isInputEnabled(InputMode.SystemPrompt));
  }

  // ---------------------------------------------------------------- enabled profiles
  @Test
  void setEnabledProfiles_notifiesOnlyOnChange() {
    List<AgentProfile[]> seen = new ArrayList<>();
    cm.addEnabledProfilesObs(seen::add, false);
    cm.setEnabledProfiles(new AgentProfile[] { AgentProfile.code });
    cm.setEnabledProfiles(new AgentProfile[] { AgentProfile.code });
    assertEquals(1, seen.size());
    assertArrayEquals(new AgentProfile[] { AgentProfile.code }, seen.get(0));
  }

  // ---------------------------------------------------------------- rule settings
  @Test
  void setRuleSettings_storesCopyAndNotifies() {
    List<Map<String, RuleSettings>> seen = new ArrayList<>();
    cm.addRuleSettingsObs(seen::add, false);
    var rule = new RuleSettings().addNumber("limit", 3);
    Map<String, RuleSettings> input = new HashMap<>();
    input.put("rule1", rule);
    cm.setRuleSettings(input);
    assertEquals(1, seen.size());
    assertEquals(3L, cm.getRuleSettings().get("rule1").getNumber("limit"));
    assertNotSame(rule, cm.getRuleSettings().get("rule1"));
  }

  @Test
  void setRuleSettings_dropsEmptyEntries() {
    Map<String, RuleSettings> input = new HashMap<>();
    input.put("empty", RuleSettings.empty());
    input.put("full", new RuleSettings().addNumber("limit", 1));
    cm.setRuleSettings(input);
    assertEquals(1, cm.getRuleSettings().size());
    assertTrue(cm.getRuleSettings().containsKey("full"));
    assertFalse(cm.getRuleSettings().containsKey("empty"));
  }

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

  @Test
  void setRuleSettings_onlyEmptyEntries_equalsInitialState() {
    List<Map<String, RuleSettings>> seen = new ArrayList<>();
    cm.addRuleSettingsObs(seen::add, false);
    Map<String, RuleSettings> input = new HashMap<>();
    input.put("empty", RuleSettings.empty());
    cm.setRuleSettings(input);
    assertTrue(seen.isEmpty());
    assertTrue(cm.getRuleSettings().isEmpty());
  }

  @Test
  void getRuleSettings_returnsDeepCopy() {
    Map<String, RuleSettings> input = new HashMap<>();
    input.put("rule1", new RuleSettings().addNumber("limit", 3));
    cm.setRuleSettings(input);
    Map<String, RuleSettings> copy = cm.getRuleSettings();
    copy.get("rule1").addNumber("limit", 99);
    copy.clear();
    assertEquals(1, cm.getRuleSettings().size());
    assertEquals(3L, cm.getRuleSettings().get("rule1").getNumber("limit"));
  }
}
