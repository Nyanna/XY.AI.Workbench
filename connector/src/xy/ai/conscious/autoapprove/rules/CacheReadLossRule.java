package xy.ai.conscious.autoapprove.rules;

import xy.ai.conscious.autoapprove.ApprovalContext;

public class CacheReadLossRule implements IApprovalRule {
  private static final int MIN_TURN = 3;
  private static final long CACHE_READ_THRESHOLD = 1000;

  @Override
  public RuleSettings getDefaultSetting() {
    return new RuleSettings();
  }

  @Override
  public Vote vote(ApprovalContext ctx) {
    var answer = ctx.answer();
    var session = ctx.session();
    long previousPeak = session.previousPeakCacheRead();
    if (!answer.showStats || !answer.hasResultCacheRead || answer.stats.cacheRead != 0
        || session.turn() < MIN_TURN || previousPeak <= CACHE_READ_THRESHOLD)
      return Vote.abstain();
    return Vote.hold("Possible session cache loss: cache reads dropped to 0 on turn "
        + session.turn() + " (previous peak: " + previousPeak + "). Auto-approval paused.");
  }
}
