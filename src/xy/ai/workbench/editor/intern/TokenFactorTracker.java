package xy.ai.workbench.editor.intern;

import java.util.ArrayDeque;
import java.util.Deque;
import java.util.function.Consumer;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import xy.ai.conscious.model.AIAnswer;

/**
 * Derives the characters-per-token factor of one prompt file from the token totals of its answers.
 * Must be called on the UI thread, since it reads the document length.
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
  public void accept(AIAnswer answer) {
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
    double mean = samples.stream().mapToDouble(Double::doubleValue).average().orElse(0);
    factor = Math.max(OffsetRulerColumn.DEFAULT_TOKEN_FACTOR, mean);
  }
}
