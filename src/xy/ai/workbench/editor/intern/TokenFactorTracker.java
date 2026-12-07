package xy.ai.workbench.editor.intern;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;
import java.util.function.Consumer;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.IRegion;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

/**
 * Derives the characters-per-token factor of one prompt file from the token total of its answers.
 * Samples come from the answer observer and, once per opened document, from the result lines in the AST.
 * Both use the document offset where the answer starts, so they yield the same value.
 */
public class TokenFactorTracker implements Consumer<AIAnswer> {
  private static final int WINDOW = 5;
  private final Supplier<String> filePath;
  private final IntSupplier documentLength;
  private final Deque<Double> samples = new ArrayDeque<>();
  private volatile double factor = OffsetRulerColumn.DEFAULT_TOKEN_FACTOR;

  public TokenFactorTracker(Supplier<String> filePath, IntSupplier documentLength) {
    this.filePath = filePath;
    this.documentLength = documentLength;
  }

  /**
   * Moving average over the last answers, never below the default factor.
   */
  public double factor() {
    return factor;
  }

  @Override
  public synchronized void accept(AIAnswer answer) {
    if (answer == null || answer.prompt == null || answer.prompt.arg == null || answer.stats.totalToken <= 0)
      return;
    String path = filePath.get();
    if (path == null || !path.equals(answer.prompt.arg.absoluteFilePath))
      return;
    int length = documentLength.getAsInt();
    if (length <= 0)
      return;
    samples.addLast((double) length / answer.stats.totalToken);
    if (samples.size() > WINDOW)
      samples.removeFirst();
    update();
  }

  /**
   * Replaces the samples by those of the last result lines found in the given AST.
   */
  public synchronized void seed(Node root, IDocument doc) {
    List<Double> found = new ArrayList<>();
    collect(root, doc, found);
    if (found.isEmpty())
      return;
    samples.clear();
    samples.addAll(found.subList(Math.max(0, found.size() - WINDOW), found.size()));
    update();
  }

  private void update() {
    double mean = samples.stream().mapToDouble(Double::doubleValue).average().orElse(0);
    factor = Math.max(OffsetRulerColumn.DEFAULT_TOKEN_FACTOR, mean);
  }

  private static void collect(Node node, IDocument doc, List<Double> out) {
    if (node.instance == Elements.Agent.RESULT) {
      sample(node, doc, out);
      return;
    }
    for (Node child : node.children) collect(child, doc, out);
  }

  private static void sample(Node node, IDocument doc, List<Double> out) {
    int offset = node.getOffset();
    if (offset <= 0)
      return;
    try {
      IRegion line = doc.getLineInformationOfOffset(offset);
      AIAnswer answer = AIAnswer.fromString(doc.get(offset, line.getOffset() + line.getLength() - offset));
      if (answer != null && answer.stats.totalToken > 0)
        out.add((double) offset / answer.stats.totalToken);
    } catch (BadLocationException e) {
      // stale AST or unparsable line: skip this sample
    }
  }
}
