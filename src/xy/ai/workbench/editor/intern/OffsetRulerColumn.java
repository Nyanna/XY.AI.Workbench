package xy.ai.workbench.editor.intern;

import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextViewer;
import org.eclipse.jface.text.ITextViewerExtension5;
import org.eclipse.jface.text.JFaceTextUtil;
import org.eclipse.jface.text.source.LineNumberRulerColumn;
import org.eclipse.swt.custom.StyledText;
import org.eclipse.swt.graphics.FontMetrics;
import org.eclipse.swt.graphics.GC;
import org.eclipse.swt.graphics.Point;
import org.eclipse.swt.widgets.Display;
import org.eclipse.swt.SWT;
import org.eclipse.swt.graphics.Color;

/**
 * Ruler column that labels every {@link #INTERVAL} characters instead of every
 * line. The label {@code n} is drawn next to the line containing the character
 * at offset {@code n * INTERVAL}. Needs no line information of the document.
 */
public class OffsetRulerColumn extends LineNumberRulerColumn {
  public static final int INTERVAL = 1000;
  /**
   * Estimated characters per token.
   */
  public static final double TOKEN_FACTOR = 1.25;
  /**
   * Offset distance between two token labels ({@code INTERVAL * TOKEN_FACTOR}).
   */
  private static final int TOKEN_INTERVAL = (int) Math.round(INTERVAL * TOKEN_FACTOR);

  @Override
  protected int computeNumberOfDigits() {
    IDocument document = getParentRuler().getTextViewer().getDocument();
    int max = document == null ? 0 : document.getLength() / INTERVAL;
    return Math.max(2, Integer.toString(max).length());
  }

  @Override
  protected void paintLine(int line, int y, int lineHeight, GC gc, Display display) {
    ITextViewer viewer = getParentRuler().getTextViewer();
    StyledText widget = viewer.getTextWidget();
    int widgetLine = JFaceTextUtil.modelLineToWidgetLine(viewer, line);
    if (widgetLine < 0 || widgetLine >= widget.getLineCount())
      return;
    int widgetStart = widget.getOffsetAtLine(widgetLine);
    int widgetEnd = widgetLine + 1 < widget.getLineCount() ? widget.getOffsetAtLine(widgetLine + 1) : widget.getCharCount() + 1;
    int start = toModelOffset(viewer, widgetStart);
    int end = toModelOffset(viewer, widgetEnd);
    if (start < 0 || end < 0)
      return;
    String label;
    boolean token;
    int tokenMark = firstMark(start, TOKEN_INTERVAL);
    if (tokenMark < end) {
      label = Integer.toString(tokenMark / TOKEN_INTERVAL) + "k";
      token = true;
    } else {
      int mark = firstMark(start, INTERVAL);
      if (mark >= end)
        return;
      label = Integer.toString(mark / INTERVAL) + "b";
      token = false;
    }
    Point extent = gc.stringExtent(label);
    FontMetrics fm = gc.getFontMetrics();
    int bias = Math.max(0, widget.getBaseline(widgetStart) - (fm.getAscent() + fm.getLeading()));
    int x = Math.max(0, getWidth() - extent.x);
    Color previous = gc.getForeground();
    if (token)
      gc.setForeground(display.getSystemColor(SWT.COLOR_LINK_FOREGROUND));
    try {
      gc.drawString(label, x, y + bias + widget.getLineVerticalIndent(widgetLine), true);
    } finally {
      gc.setForeground(previous);
    }
  }

  /**
   * Smallest positive multiple of {@code interval} that is {@code >= start}.
   */
  private static int firstMark(int start, int interval) {
    return Math.max(interval, (start + interval - 1) / interval * interval);
  }

  private static int toModelOffset(ITextViewer viewer, int widgetOffset) {
    if (viewer instanceof ITextViewerExtension5 ext)
      return ext.widgetOffset2ModelOffset(widgetOffset);
    return widgetOffset;
  }
}
