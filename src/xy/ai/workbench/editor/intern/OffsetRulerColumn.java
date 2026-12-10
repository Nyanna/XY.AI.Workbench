package xy.ai.workbench.editor.intern;

import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextViewer;
import org.eclipse.jface.text.ITextViewerExtension5;
import org.eclipse.jface.text.JFaceTextUtil;
import org.eclipse.jface.text.source.CompositeRuler;
import org.eclipse.jface.text.source.LineNumberRulerColumn;
import org.eclipse.swt.SWT;
import org.eclipse.swt.custom.StyledText;
import org.eclipse.swt.graphics.Color;
import org.eclipse.swt.graphics.FontMetrics;
import org.eclipse.swt.graphics.GC;
import org.eclipse.swt.graphics.RGB;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.Display;
import xy.ai.workbench.editor.intern.TokenFactorTracker.Scale;
import xy.ai.workbench.editor.intern.TokenFactorTracker.Totals;

public class OffsetRulerColumn extends LineNumberRulerColumn {
  public static final int INTERVAL = 1000;
  private static final int LANES = 3;
  private static final RGB RULER_BACKGROUND = new RGB(236, 236, 236);
  private static final RGB TOKEN_BACKGROUND = new RGB(255, 205, 205);
  private static final RGB CACHE_BACKGROUND = new RGB(205, 230, 255);
  private static final RGB CACHE_FOREGROUND = new RGB(0, 48, 96);
  private Scale tokenScale = Scale.EMPTY;
  private Color tokenBackground;
  private Color cacheBackground;
  private Color cacheForeground;

  @Override
  public Control createControl(CompositeRuler parentRuler, Composite parentControl) {
    Control control = super.createControl(parentRuler, parentControl);
    Display display = control.getDisplay();
    Color rulerBackground = new Color(display, RULER_BACKGROUND);
    tokenBackground = new Color(display, TOKEN_BACKGROUND);
    cacheBackground = new Color(display, CACHE_BACKGROUND);
    cacheForeground = new Color(display, CACHE_FOREGROUND);
    setBackground(rulerBackground);
    control.setToolTipText("From left: characters, input + output tokens, cache read tokens (in thousands)");
    control.addDisposeListener(e -> {
      rulerBackground.dispose();
      tokenBackground.dispose();
      cacheBackground.dispose();
      cacheForeground.dispose();
    });
    return control;
  }

  public void setTokenScale(Scale tokenScale) {
    this.tokenScale = tokenScale;
  }

  @Override
  protected int computeNumberOfDigits() {
    IDocument document = getParentRuler().getTextViewer().getDocument();
    int length = document == null ? 0 : document.getLength();
    long max = length / INTERVAL;
    if (tokenScale.hasSamples() || TokenFactorTracker.usesFullHistory(document)) {
      Totals totals = tokenScale.at(length);
      max = Math.max(max, Math.max(units(totals.inputOutput()), units(totals.cacheRead())));
    }
    return LANES * (Math.max(2, Long.toString(max).length()) + 1);
  }

  @Override
  protected void paintLine(int line, int y, int lineHeight, GC gc, Display display) {
    ITextViewer viewer = getParentRuler().getTextViewer();
    StyledText widget = viewer.getTextWidget();
    int widgetLine = JFaceTextUtil.modelLineToWidgetLine(viewer, line);
    if (widgetLine < 0 || widgetLine >= widget.getLineCount())
      return;
    int widgetStart = widget.getOffsetAtLine(widgetLine);
    int widgetLast = widgetLine + 1 < widget.getLineCount() ? widget.getOffsetAtLine(widgetLine + 1) - 1 : widget.getCharCount();
    int start = toModelOffset(viewer, widgetStart);
    int last = toModelOffset(viewer, widgetLast);
    if (start < 0 || last < start)
      return;
    long characters = Math.max(1, units(start - 1) + 1);
    if (characters > units(last))
      characters = 0;
    long tokens = 0;
    long cache = 0;
    if (tokenScale.hasSamples() || TokenFactorTracker.usesFullHistory(viewer.getDocument())) {
      Totals before = tokenScale.at(start - 1);
      Totals after = tokenScale.at(last);
      tokens = lastCrossedMark(before.inputOutput(), after.inputOutput());
      cache = lastCrossedMark(before.cacheRead(), after.cacheRead());
    }
    if (characters == 0 && tokens == 0 && cache == 0)
      return;
    FontMetrics fm = gc.getFontMetrics();
    int bias = Math.max(0, widget.getBaseline(widgetStart) - (fm.getAscent() + fm.getLeading()));
    int top = y + widget.getLineVerticalIndent(widgetLine);
    int height = widget.getLineHeight(widgetStart);
    Color foreground = gc.getForeground();
    Color background = gc.getBackground();
    try {
      paintMark(gc, 0, top, height, bias, characters, display.getSystemColor(SWT.COLOR_DARK_GRAY), null);
      paintMark(gc, 1, top, height, bias, tokens, display.getSystemColor(SWT.COLOR_LINK_FOREGROUND), tokenBackground);
      paintMark(gc, 2, top, height, bias, cache, cacheForeground, cacheBackground);
    } finally {
      gc.setForeground(foreground);
      gc.setBackground(background);
    }
  }

  private void paintMark(GC gc, int lane, int y, int height, int bias, long mark, Color foreground, Color background) {
    if (mark == 0)
      return;
    int left = getWidth() * lane / LANES;
    int right = getWidth() * (lane + 1) / LANES;
    if (background != null) {
      gc.setBackground(background);
      gc.fillRectangle(left, y, right - left, height);
    }
    String label = Long.toString(mark);
    gc.setForeground(foreground);
    gc.drawString(label, Math.max(left, right - gc.stringExtent(label).x - 2), y + bias, true);
  }

  private static long lastCrossedMark(double before, double after) {
    long mark = units(after);
    return mark > 0 && mark > units(before) ? mark : 0;
  }

  private static long units(double value) {
    return (long) Math.floor(value / INTERVAL);
  }

  private static int toModelOffset(ITextViewer viewer, int widgetOffset) {
    if (viewer instanceof ITextViewerExtension5 ext)
      return ext.widgetOffset2ModelOffset(widgetOffset);
    return widgetOffset;
  }
}
