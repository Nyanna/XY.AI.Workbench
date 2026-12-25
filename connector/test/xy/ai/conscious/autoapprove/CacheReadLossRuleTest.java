package xy.ai.conscious.autoapprove;

import xy.ai.conscious.autoapprove.rules.Verdict;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.AIAnswer;

public class CacheReadLossRuleTest {
  public static void main(String[] args) {
    AutoApprover approver = new AutoApprover();
    approver.evaluate(result("loss", 1001), 0);
    expectNoWarning(approver.evaluate(result("loss", 0), 0));

    AIAnswer lost = result("loss", 0);
    Decision decision = approver.evaluate(lost, 0);
    if (decision.result() != Decision.pass("loss").result() || decision.followUp() != null
        || decision.warnings().size() != 1 || !lost.answer.startsWith(IEditorInterface.LINE_COMMENT + " warning: ")
        || decision.votes().stream().noneMatch(v -> v.vote().verdict() == Verdict.Hold))
      throw new AssertionError("Expected a pass with a cache-loss warning on the third turn");

    expectNoWarning(approver.evaluate(new AIAnswer("loss"), 0));
    expectNoWarning(approver.evaluate(result("loss", 1), 0));

    approver.evaluate(result("threshold", 1000), 0);
    approver.evaluate(result("threshold", 1000), 0);
    expectNoWarning(approver.evaluate(result("threshold", 0), 0));

    approver.evaluate(result("partial", 1001), 0);
    AIAnswer partial = new AIAnswer("partial");
    partial.showStats = false;
    expectNoWarning(approver.evaluate(partial, 0));
    expectNoWarning(approver.evaluate(result("partial", 0), 0));
  }

  private static AIAnswer result(String sessionId, long cacheRead) {
    AIAnswer answer = new AIAnswer(sessionId);
    answer.stats.cacheRead = cacheRead;
    return AIAnswer.fromString(answer.print());
  }

  private static void expectNoWarning(Decision decision) {
    if (!decision.warnings().isEmpty())
      throw new AssertionError("Unexpected warnings: " + decision.warnings());
  }
}
