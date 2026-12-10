package xy.ai.workbench.editor.intern;

import static org.junit.jupiter.api.Assertions.assertEquals;
import org.eclipse.jface.text.Document;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.workbench.editor.intern.TokenFactorTracker.Scale;
import xy.ai.workbench.editor.intern.TokenFactorTracker.Totals;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

class TokenFactorTrackerTest {

  @Test
  void extendsLastIntervalFromExactStatOffsets() throws Exception {
    Scale scale = scaleWithStats(new int[] { 1000, 2000, 3000 }, new int[] { 1000, 1000, 2000 }, new int[] { 2000, 2000, 3000 });
    assertEquals(new Totals(2000, 4000), scale.at(2000));
    assertEquals(new Totals(3000, 5500), scale.at(2500));
    assertEquals(new Totals(4000, 7000), scale.at(3000));
    assertEquals(new Totals(8000, 13000), scale.at(5000));
  }

  @Test
  void extendsLastIntervalEvenWhenItIsShort() throws Exception {
    Scale scale = scaleWithStats(new int[] { 1000, 2000, 2100 }, new int[] { 1000, 1000, 50000 }, new int[] { 2000, 2000, 100000 });
    assertEquals(new Totals(27000, 54000), scale.at(2050));
    assertEquals(new Totals(52000, 104000), scale.at(2100));
    assertEquals(new Totals(77000, 154000), scale.at(2150));
    assertEquals(new Totals(1502000, 3004000), scale.at(5000));
  }

  @Test
  void usesTheOriginWhenThereIsOnlyOneStat() throws Exception {
    Scale scale = scaleWithStats(new int[] { 1000 }, new int[] { 500 }, new int[] { 2000 });
    assertEquals(new Totals(0, 0), scale.at(0));
    assertEquals(new Totals(250, 1000), scale.at(500));
    assertEquals(new Totals(500, 2000), scale.at(1000));
    assertEquals(new Totals(2500, 10000), scale.at(5000));
  }

  @Test
  void combinesStatsAtTheSameOffsetBeforeExtendingLastInterval() throws Exception {
    Scale scale = scaleWithStats(new int[] { 1000, 2000, 2000 }, new int[] { 1000, 750, 750 }, new int[] { 2000, 1500, 1500 });
    assertEquals(new Totals(2500, 5000), scale.at(2000));
    assertEquals(new Totals(4000, 8000), scale.at(3000));
  }

  private static Scale scaleWithStats(int[] offsets, int[] input, int[] cache) throws Exception {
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
    TokenFactorTracker tracker = new TokenFactorTracker(() -> null);
    tracker.seed(root, document);
    return tracker.scale();
  }
}
