package xy.ai.conscious.model;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import org.junit.jupiter.api.Test;

class AIAnswerTest {
  private static final String LINE = "Result Stats: id=788303b1-36ee-4ec8-9e6d-f47705ebefef, total: 75633, in: 32, out: 23168, reason: 1246, " + "read: 422081, write: 52433, start: 1796676789182, end: 1796676808739, time: 19450, total: 296978, control: 107, sent: 1, recv: 247";

  @Test
  void tokenTotalIsNotOverwrittenByTimeTotal() {
    AIAnswer answer = AIAnswer.fromString(LINE);
    assertNotNull(answer);
    assertEquals(75633, answer.stats.totalToken);
    assertEquals(32, answer.stats.inputToken);
    assertEquals(23168, answer.stats.outputToken);
    assertEquals(1246, answer.stats.reasoningToken);
    assertEquals(422081, answer.stats.cacheRead);
    assertEquals(52433, answer.stats.cacheCreate);
  }

  @Test
  void timeStatsAreParsed() {
    AIAnswer answer = AIAnswer.fromString(LINE);
    assertNotNull(answer);
    assertEquals(19450, answer.time.durationMs);
    assertEquals(19450, answer.time.totalMs);
  }
}
