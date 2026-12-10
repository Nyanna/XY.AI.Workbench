package xy.ai.workbench.editor.intern;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;
import java.util.function.Supplier;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.TokenStats;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

public class TokenFactorTracker implements Consumer<AIAnswer> {
  private static final int FULL_HISTORY_LENGTH_LIMIT = 512 * 1024;
  private static final int RECENT_SAMPLE_LIMIT = 20;
  private final Supplier<String> filePath;
  private final Scale scale = new Scale();
  private IDocument document;

  public TokenFactorTracker(Supplier<String> filePath) {
    this.filePath = filePath;
  }

  public static boolean usesFullHistory(IDocument doc) {
    return doc != null && doc.getLength() <= FULL_HISTORY_LENGTH_LIMIT;
  }

  public Scale scale() {
    return scale;
  }

  @Override
  public void accept(AIAnswer answer) {
    if (document == null || answer == null || answer.prompt == null || answer.prompt.arg == null)
      return;
    String path = filePath.get();
    if (path == null || !path.equals(answer.prompt.arg.absoluteFilePath))
      return;
    int length = document.getLength();
    if (length > FULL_HISTORY_LENGTH_LIMIT) {
      scale.addRecent(length, answer.stats);
      return;
    }
    scale.recentOnly = false;
    // The observer runs before the response replaces its request tag.
    var tags = IEditorInterface.PROMPT_TAG_PATTERN.matcher(document.get());
    int offset = length;
    while (tags.find()) {
      if (tags.group(2).equals(answer.id)) {
        offset = tags.start();
        break;
      }
    }
    scale.add(offset, answer.stats);
  }

  public void seed(Node root, IDocument doc) {
    document = doc;
    scale.reset();
    if (root != null && usesFullHistory(doc))
      collect(root, doc);
  }

  private void collect(Node node, IDocument doc) {
    if (node.instance == Elements.Agent.RESULT) {
      try {
        AIAnswer answer = AIAnswer.fromString(doc.get(node.getOffset(), node.length()));
        if (answer != null)
          scale.add(node.getOffset(), answer.stats);
      } catch (BadLocationException | NumberFormatException e) {
        // Skip stale AST ranges and malformed stats.
      }
      return;
    }
    for (Node child : node.children) collect(child, doc);
  }

  private static final class Sample {
    final TokenStats stats = new TokenStats();
    final int offset;
    long inputOutput;
    long cacheRead;

    Sample(int offset, TokenStats stats) {
      this.offset = offset;
      this.stats.add(stats);
    }
  }

  public record Totals(double inputOutput, double cacheRead) {
  }

  public static final class Scale {
    static final Scale EMPTY = new Scale();
    private static final Sample ORIGIN = new Sample(0, new TokenStats());
    private static final Totals ZERO = new Totals(0, 0);
    private static final double DEFAULT_CHARACTERS_PER_TOKEN = 1.15;
    private final List<Sample> samples = new ArrayList<>();
    private long earlierInputOutput;
    private long earlierCacheRead;
    private boolean recentOnly;

    private Scale() {
    }

    boolean hasSamples() {
      return !samples.isEmpty();
    }

    private void reset() {
      samples.clear();
      earlierInputOutput = 0;
      earlierCacheRead = 0;
      recentOnly = false;
    }

    private void addRecent(int offset, TokenStats stats) {
      recentOnly = true;
      int size = samples.size();
      int discard = size - RECENT_SAMPLE_LIMIT + 1;
      if (discard > 0) {
        Sample lastDiscarded = samples.get(discard - 1);
        earlierInputOutput = lastDiscarded.inputOutput;
        earlierCacheRead = lastDiscarded.cacheRead;
        samples.subList(0, discard).clear();
      }
      // Large files use append offsets only; don't scan or reorder after earlier edits.
      add(size == 0 ? offset : Math.max(offset, samples.get(samples.size() - 1).offset), stats);
    }

    private void add(int offset, TokenStats stats) {
      int size = samples.size();
      int index = size == 0 || samples.get(size - 1).offset <= offset ? size : lowerBound((long) offset + 1);
      samples.add(index, new Sample(offset, stats));
      long inputOutput = index == 0 ? earlierInputOutput : samples.get(index - 1).inputOutput;
      long cacheRead = index == 0 ? earlierCacheRead : samples.get(index - 1).cacheRead;
      for (int i = index; i < samples.size(); i++) {
        Sample sample = samples.get(i);
        inputOutput += sample.stats.inputToken + sample.stats.outputToken;
        cacheRead += sample.stats.cacheRead;
        sample.inputOutput = inputOutput;
        sample.cacheRead = cacheRead;
      }
    }

    public Totals at(int offset) {
      if (offset < 0)
        return ZERO;
      int size = samples.size();
      if (size == 0)
        return new Totals(offset / DEFAULT_CHARACTERS_PER_TOKEN, 0);
      Sample last = samples.get(size - 1);
      Sample from;
      Sample to;
      if (offset < last.offset) {
        int right = lowerBound(offset);
        from = right == 0 ? ORIGIN : samples.get(right - 1);
        to = lastAtOffset(right);
      } else {
        to = last;
        if (recentOnly && samples.get(0).offset < last.offset)
          from = lastAtOffset(0);
        else {
          int left = size - 2;
          if (left >= 0 && samples.get(left).offset == last.offset)
            left = lowerBound(last.offset) - 1;
          from = left < 0 ? ORIGIN : samples.get(left);
        }
      }
      int span = to.offset - from.offset;
      if (offset == to.offset || span == 0)
        return new Totals(to.inputOutput, to.cacheRead);
      int distance = offset - from.offset;
      return new Totals(from.inputOutput + (double) (to.inputOutput - from.inputOutput) * distance / span, from.cacheRead + (double) (to.cacheRead - from.cacheRead) * distance / span);
    }

    private Sample lastAtOffset(int index) {
      Sample sample = samples.get(index);
      if (index + 1 < samples.size() && samples.get(index + 1).offset == sample.offset)
        return samples.get(lowerBound((long) sample.offset + 1) - 1);
      return sample;
    }

    private int lowerBound(long offset) {
      int lo = 0;
      int hi = samples.size();
      while (lo < hi) {
        int mid = (lo + hi) >>> 1;
        if (samples.get(mid).offset < offset)
          lo = mid + 1;
        else
          hi = mid;
      }
      return lo;
    }
  }
}
