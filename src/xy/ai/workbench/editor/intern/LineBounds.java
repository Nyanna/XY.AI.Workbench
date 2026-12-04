package xy.ai.workbench.editor.intern;

import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.IRegion;
import org.eclipse.jface.text.Region;

/**
 * Determines line boundaries around an offset by searching for newlines, without
 * using the line information of the document. The search is limited to
 * {@link #LIMIT} characters in each direction.
 */
public final class LineBounds {
  public static final int LIMIT = 1000;

  private LineBounds() {
  }

  /** Region of the line containing {@code offset}, without line delimiter. */
  public static IRegion of(IDocument doc, int offset) throws BadLocationException {
    int start = start(doc, offset);
    return new Region(start, end(doc, offset) - start);
  }

  public static int start(IDocument doc, int offset) throws BadLocationException {
    int from = Math.max(0, offset - LIMIT);
    int newline = doc.get(from, offset - from).lastIndexOf('\n');
    if (newline >= 0)
      return from + newline + 1;
    if (from == 0)
      return 0;
    throw new BadLocationException("No line start within " + LIMIT + " characters");
  }

  /** Offset of the line delimiter, or the document length for the last line. */
  public static int end(IDocument doc, int offset) throws BadLocationException {
    int length = doc.getLength();
    int to = Math.min(length, offset + LIMIT);
    int newline = doc.get(offset, to - offset).indexOf('\n');
    int end;
    if (newline >= 0)
      end = offset + newline;
    else if (to == length)
      end = length;
    else
      throw new BadLocationException("No line end within " + LIMIT + " characters");
    if (end > offset && doc.getChar(end - 1) == '\r')
      end--;
    return end;
  }
}
