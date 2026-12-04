package xy.ai.workbench.editor.intern;

import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;

/**
 * Line independent check for the last line of a document. Only the tail of the
 * document is inspected.
 */
public final class LastLine {
  public static final int WINDOW = 1000;

  private LastLine() {
  }

  /**
   * Returns true if {@code offset} is behind the last newline within the last
   * {@link #WINDOW} characters. Without a newline in that window the last line is
   * assumed to start at the window start.
   */
  public static boolean contains(IDocument doc, int offset) throws BadLocationException {
    int length = doc.getLength();
    int from = Math.max(0, length - WINDOW);
    String tail = doc.get(from, length - from);
    int newline = tail.lastIndexOf('\n');
    int lineStart = newline < 0 ? from : from + newline + 1;
    return offset >= lineStart;
  }
}
