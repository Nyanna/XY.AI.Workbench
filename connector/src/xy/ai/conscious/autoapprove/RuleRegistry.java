package xy.ai.conscious.autoapprove;

import java.util.List;
import xy.ai.conscious.autoapprove.rules.HoldMarkdownRule;
import java.util.Objects;
import java.util.Optional;
import xy.ai.conscious.autoapprove.rules.RuleSettings;
import java.util.concurrent.CopyOnWriteArrayList;
import xy.ai.conscious.autoapprove.rules.AllowedToolsRule;
import xy.ai.conscious.autoapprove.rules.DeepPathReadRule;
import xy.ai.conscious.autoapprove.rules.DenyRootPathRule;
import xy.ai.conscious.autoapprove.rules.IApprovalRule;
import xy.ai.conscious.autoapprove.rules.SmallResultRule;
import xy.ai.conscious.autoapprove.rules.LargeResultRule;
import xy.ai.conscious.autoapprove.rules.ChainLimitRule;
import xy.ai.conscious.autoapprove.rules.DenyOwnPromptFileRule;
import xy.ai.conscious.autoapprove.rules.HoldOutsideProjectRule;
import xy.ai.conscious.autoapprove.rules.SmallEditRule;
import xy.ai.conscious.autoapprove.rules.CacheReadLossRule;
import xy.ai.conscious.autoapprove.rules.HoldProtectedPathRule;

/**
 * Ordered registry of rules.
 */
public class RuleRegistry {
  private final CopyOnWriteArrayList<IApprovalRule> rules = new CopyOnWriteArrayList<>();

  public RuleRegistry() {
    register(new AllowedToolsRule());
    register(new SmallResultRule());
    register(new LargeResultRule());
    register(new SmallEditRule());
    register(new ChainLimitRule());
    register(new CacheReadLossRule());
    register(new DeepPathReadRule());
    register(new DenyRootPathRule());
    register(new HoldOutsideProjectRule());
    register(new DenyOwnPromptFileRule());
    register(new HoldMarkdownRule());
    register(new HoldProtectedPathRule());
  }

  public RuleRegistry(List<IApprovalRule> rules) {
    this.rules.addAll(rules);
  }

  public void register(IApprovalRule rule) {
    rules.addIfAbsent(Objects.requireNonNull(rule));
  }

  public boolean unregister(IApprovalRule rule) {
    return rules.remove(rule);
  }

  public List<IApprovalRule> rules() {
    return rules;
  }

  public Optional<IApprovalRule> find(String id) {
    return rules.stream().filter(r -> r.id().equals(id)).findFirst();
  }

  /**
   * Default settings of the rule as an independent clone; empty settings for an
   * unknown id.
   */
  public RuleSettings defaultSettings(String id) {
    return find(id).map(r -> r.getDefaultSetting().clone()).orElseGet(RuleSettings::new);
  }
}
