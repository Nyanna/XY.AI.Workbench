package xy.ai.workbench.editor.intern;

import static org.junit.jupiter.api.Assertions.assertEquals;
import org.eclipse.jface.text.Document;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;
import java.util.List;
import xy.ai.workbench.editor.intern.TokenFactorTracker.OffsetStats;

class TokenFactorTrackerTest {

  @Test
  void extendsLastIntervalFromExactStatOffsets() throws Exception {
    var samples = collectStats(new int[] { 1000, 2000, 3000 }, new int[] { 1000, 1000, 2000 }, new int[] { 2000, 2000, 3000 });
    assertTotals(samples, 2000, 2000, 4000);
    assertTotals(samples, 2500, 3000, 5500);
    assertTotals(samples, 3000, 4000, 7000);
    assertTotals(samples, 5000, 8000, 13000);
  }

  @Test
  void extendsLastIntervalEvenWhenItIsShort() throws Exception {
    var samples = collectStats(new int[] { 1000, 2000, 2100 }, new int[] { 1000, 1000, 50000 }, new int[] { 2000, 2000, 100000 });
    assertTotals(samples, 2050, 27000, 54000);
    assertTotals(samples, 2100, 52000, 104000);
    assertTotals(samples, 2150, 77000, 154000);
    assertTotals(samples, 5000, 1502000, 3004000);
  }

  @Test
  void usesTheOriginWhenThereIsOnlyOneStat() throws Exception {
    var samples = collectStats(new int[] { 1000 }, new int[] { 500 }, new int[] { 2000 });
    assertTotals(samples, 0, 0, 0);
    assertTotals(samples, 500, 250, 1000);
    assertTotals(samples, 1000, 500, 2000);
    assertTotals(samples, 5000, 2500, 10000);
  }

  @Test
  void combinesStatsAtTheSameOffsetBeforeExtendingLastInterval() throws Exception {
    var samples = collectStats(new int[] { 1000, 2000, 2000 }, new int[] { 1000, 750, 750 }, new int[] { 2000, 1500, 1500 });
    assertTotals(samples, 2000, 2500, 5000);
    assertTotals(samples, 3000, 4000, 8000);
  }

  private static void assertTotals(List<OffsetStats> samples, int offset, long inputAndOutputTokens, long cacheRead) {
    var points = OffsetRulerColumn.buildPaintPoints(samples, offset, offset);
    int right = OffsetRulerColumn.rightPoint(points, offset);
    assertEquals(inputAndOutputTokens, OffsetRulerColumn.valueAt(points, right, offset, false));
    assertEquals(cacheRead, OffsetRulerColumn.valueAt(points, right, offset, true));
  }

  private static List<OffsetStats> collectStats(int[] offsets, int[] input, int[] cache) throws Exception {
    Document document = new Document(" ".repeat(5000));
    Node root = new Node(null, null);
    for (int i = 0; i < offsets.length; i++) {
      Node result = new Node(root, Elements.Agent.RESULT);
      String text = AIAnswer.RESULT + "id=" + i + ", in: " + input[i] + ", read: " + cache[i];
      result.start = offsets[i];
      result.end = offsets[i] + text.length();
      document.replace(result.start, text.length(), text);
      root.children.add(result);
    }
    TokenFactorTracker tracker = new TokenFactorTracker(null);
    tracker.seed(root, document);
    return tracker.samples();
  }
}
