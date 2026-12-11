package xy.ai.workbench.editor.intern;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.TokenStats;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

public class TokenFactorTracker implements Consumer<AIAnswer> {
  private static final int FULL_HISTORY_LENGTH_LIMIT = 512 * 1024;
  private static final int RECENT_SAMPLE_LIMIT = 10;
  private final String filePath;
  private IDocument document;
  private List<OffsetStats> samples = new ArrayList<>(List.of(new OffsetStats(0)));

  public TokenFactorTracker(String filePath) {
    this.filePath = filePath;
  }

  private static boolean usesFullHistory(IDocument doc) {
    return doc != null && doc.getLength() <= FULL_HISTORY_LENGTH_LIMIT;
  }

  public List<OffsetStats> samples() {
    return samples;
  }

  @Override
  public void accept(AIAnswer answer) {
    if (document == null || answer == null || answer.prompt == null || answer.prompt.arg == null)
      return;
    if (filePath == null || !filePath.equals(answer.prompt.arg.absoluteFilePath))
      return;
    add(new OffsetStats(document.getLength(), answer.stats));
  }

  public void seed(Node root, IDocument doc) {
	if(doc != document) {
		samples = new ArrayList<>(List.of(new OffsetStats(0)));
		document = doc;
	}
    if (doc == document && samples.size() > 1)
      return;
    document = doc;
    collect(root, doc);
  }

  private void collect(Node node, IDocument doc) {
    if (node.instance == Elements.Agent.RESULT) {
      try {
        int offset = node.getOffset();
        AIAnswer answer = AIAnswer.fromString(doc.get(offset, node.length()));
        if (answer != null)
          add(new OffsetStats(offset, answer.stats));
      } catch (BadLocationException | NumberFormatException e) {
        // Skip stale AST ranges and malformed stats.
      }
      return;
    }
    for (Node child : node.children) collect(child, doc);
  }

  private void add(OffsetStats sample) {
    if (usesFullHistory(document)) {
      samples.add(sample);
      return;
    }
    List<OffsetStats> window = new ArrayList<>(RECENT_SAMPLE_LIMIT);
    if (samples.size() < RECENT_SAMPLE_LIMIT)
      window.addAll(samples);
    else {
      int recent = samples.size() - (RECENT_SAMPLE_LIMIT - 4);
      window.add(samples.get(0));
      window.add(samples.get(1));
      OffsetStats older = new OffsetStats(samples.get(recent - 1).offset);
      for (int i = 2; i < recent; i++) older.add(samples.get(i));
      window.add(older);
      window.addAll(samples.subList(recent, samples.size()));
    }
    window.add(sample);
    samples = window;
  }

  public static class OffsetStats extends TokenStats {
    public int offset;

    public OffsetStats(int offset) {
      this.offset = offset;
    }

    public OffsetStats(int offset, TokenStats stats) {
      this(offset);
      add(stats);
    }
  }
}
