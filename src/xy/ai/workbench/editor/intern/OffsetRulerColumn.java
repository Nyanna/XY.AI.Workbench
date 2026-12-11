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
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import xy.ai.workbench.editor.intern.TokenFactorTracker.OffsetStats;

public class OffsetRulerColumn extends LineNumberRulerColumn {
  public static final int INTERVAL = 1000;
  private static final int CACHE_MARK_LINE_DISTANCE = 20;
  private static final int NO_LINE = Integer.MIN_VALUE;
  private static final RGB RULER_BACKGROUND = new RGB(236, 236, 236);
  private static final RGB TOKEN_BACKGROUND = new RGB(255, 205, 205);
  private static final RGB CACHE_BACKGROUND = new RGB(205, 230, 255);
  private static final RGB CACHE_FOREGROUND = new RGB(0, 48, 96);
  private final TokenFactorTracker tokenFactor;
  private Color tokenBackground, cacheBackground, cacheForeground;
  // UI thread only. The scale is replaced only by a valid scale with stats, never by an empty one.
  private Scale scale = Scale.EMPTY;
  private IDocument scaleDocument;
  private List<OffsetStats> sourceList;
  private int sourceSize = -1;
  private OffsetStats sourceLast;
  // Sample window [windowLow, windowHigh] covering the offsets [windowFrom, windowTo] plus one sample on each side.
  private int windowFrom = 1;
  private int windowTo;
  private int windowLow;
  private int windowHigh;
  private int cursor;
  private int lastPaintedLine = NO_LINE;
  private int lastCacheLine = NO_LINE;

  public OffsetRulerColumn(TokenFactorTracker tokenFactor) {
    this.tokenFactor = tokenFactor;
  }

  @Override
  public Control createControl(CompositeRuler parentRuler, Composite parentControl) {
    Control control = super.createControl(parentRuler, parentControl);
    Display display = control.getDisplay();
    Color rulerBackground = new Color(display, RULER_BACKGROUND);
    tokenBackground = new Color(display, TOKEN_BACKGROUND);
    cacheBackground = new Color(display, CACHE_BACKGROUND);
    cacheForeground = new Color(display, CACHE_FOREGROUND);
    setBackground(rulerBackground);
    control.setToolTipText("Marker priority: file size (characters), input + output tokens, cache read tokens (in thousands)");
    control.addDisposeListener(e -> {
      rulerBackground.dispose();
      tokenBackground.dispose();
      cacheBackground.dispose();
      cacheForeground.dispose();
    });
    return control;
  }

  @Override
  protected int computeNumberOfDigits() {
    IDocument document = getParentRuler().getTextViewer().getDocument();
    int marks = document == null ? 0 : document.getLength() / INTERVAL;
    return marks >= 100 ? 3 : marks >= 10 ? 2 : 1;
  }

  @Override
  protected void paintLine(int line, int y, int lineHeight, GC gc, Display display) {
    if (line < lastPaintedLine)
      lastCacheLine = NO_LINE;
    lastPaintedLine = line;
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
    if (characters == 0 && refreshScale(viewer.getDocument())) {
      int from = Math.max(0, start - 1);
      selectWindow(viewer, from, last);
      int low = scale.indexOf(from, scale.offsetAt(cursor) <= from ? cursor : windowLow, windowHigh);
      int high = scale.indexOf(last, low, windowHigh);
      cursor = high;
      tokens = lastCrossedMark(scale.inputOutput(low, from), scale.inputOutput(high, last));
      if (tokens == 0) {
        cache = lastCrossedMark(scale.cacheRead(low, from), scale.cacheRead(high, last));
        if (cache > 0 && !isCacheMarkAllowed(line))
          cache = 0;
        if (cache > 0)
          lastCacheLine = line;
      }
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
      if (characters > 0)
        paintMark(gc, top, height, bias, characters, display.getSystemColor(SWT.COLOR_DARK_GRAY), null);
      else if (tokens > 0)
        paintMark(gc, top, height, bias, tokens, display.getSystemColor(SWT.COLOR_LINK_FOREGROUND), tokenBackground);
      else
        paintMark(gc, top, height, bias, cache, cacheForeground, cacheBackground);
    } finally {
      gc.setForeground(foreground);
      gc.setBackground(background);
    }
  }

  private boolean isCacheMarkAllowed(int line) {
    return lastCacheLine == NO_LINE || line == lastCacheLine || Math.abs(line - lastCacheLine) >= CACHE_MARK_LINE_DISTANCE;
  }

  /**
   * Returns whether a scale with stats is available; an existing scale is never replaced by an empty or failed snapshot.
   */
  private boolean refreshScale(IDocument document) {
    if (document != scaleDocument) {
      scaleDocument = document;
      useScale(Scale.EMPTY);
      sourceList = null;
      sourceSize = -1;
      sourceLast = null;
    }
    List<OffsetStats> source = tokenFactor == null ? null : tokenFactor.samples();
    if (source == null)
      return scale.hasStats();
    int size;
    OffsetStats last;
    try {
      size = source.size();
      last = size > 0 ? source.get(size - 1) : null;
    } catch (RuntimeException e) {
      return scale.hasStats();
    }
    if (source == sourceList && size == sourceSize && last == sourceLast)
      return scale.hasStats();
    Scale next = Scale.build(source);
    if (next != null) {
      sourceList = source;
      sourceSize = size;
      sourceLast = last;
      if (next.hasStats())
        useScale(next);
    }
    return scale.hasStats();
  }

  private void useScale(Scale next) {
    scale = next;
    windowFrom = 1;
    windowTo = 0;
    cursor = 0;
    lastCacheLine = NO_LINE;
  }

  private void selectWindow(ITextViewer viewer, int from, int to) {
    if (from >= windowFrom && to <= windowTo)
      return;
    int top = viewer.getTopIndexStartOffset();
    windowFrom = top < 0 ? from : Math.min(from, top);
    windowTo = Math.max(to, viewer.getBottomIndexEndOffset());
    windowLow = scale.floorIndex(windowFrom);
    windowHigh = scale.ceilIndex(windowTo);
    cursor = windowLow;
  }

  private void paintMark(GC gc, int y, int height, int bias, long mark, Color foreground, Color background) {
    int width = getWidth();
    if (background != null) {
      gc.setBackground(background);
      gc.fillRectangle(0, y, width, height);
    }
    String label = Long.toString(mark);
    gc.setForeground(foreground);
    gc.drawString(label, Math.max(0, width - gc.stringExtent(label).x - 2), y + bias, true);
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

  /**
   * Immutable cumulative token totals over document offsets. Starts at the origin, is linear between
   * the stat offsets and continues after the last stat offset with the slope of the last interval.
   */
  static class Scale {
    static final Scale EMPTY = new Scale(new int[] { 0 }, new double[1], new double[1]);
    private static final Comparator<OffsetStats> BY_OFFSET = Comparator.comparingInt((OffsetStats s) -> s.offset);
    private final int[] offsets;
    private final double[] inputOutput;
    private final double[] cacheRead;
    private final double inputOutputSlope;
    private final double cacheReadSlope;

    private Scale(int[] offsets, double[] inputOutput, double[] cacheRead) {
      this.offsets = offsets;
      this.inputOutput = inputOutput;
      this.cacheRead = cacheRead;
      int last = offsets.length - 1;
      inputOutputSlope = slope(offsets, inputOutput, last);
      cacheReadSlope = slope(offsets, cacheRead, last);
    }

    /**
     * Returns null if the source cannot be read consistently. Tolerates unsorted, null or negative entries.
     */
    static Scale build(List<OffsetStats> source) {
      OffsetStats[] samples;
      try {
        samples = source.toArray(new OffsetStats[0]);
      } catch (RuntimeException e) {
        return null;
      }
      int count = 0;
      for (OffsetStats sample : samples) if (sample != null)
        samples[count++] = sample;
      Arrays.sort(samples, 0, count, BY_OFFSET);
      int[] offsets = new int[count + 1];
      double[] inputOutput = new double[count + 1];
      double[] cacheRead = new double[count + 1];
      int size = 1;
      double io = 0;
      double cache = 0;
      for (int i = 0; i < count; i++) {
        OffsetStats sample = samples[i];
        io += Math.max(0, sample.inputToken) + Math.max(0, sample.outputToken);
        cache += Math.max(0, sample.cacheRead);
        int offset = Math.max(0, sample.offset);
        if (offset > offsets[size - 1])
          size++;
        offsets[size - 1] = offset;
        inputOutput[size - 1] = io;
        cacheRead[size - 1] = cache;
      }
      return new Scale(Arrays.copyOf(offsets, size), Arrays.copyOf(inputOutput, size), Arrays.copyOf(cacheRead, size));
    }

    boolean hasStats() {
      int last = offsets.length - 1;
      return inputOutput[last] > 0 || cacheRead[last] > 0;
    }

    double inputOutputAt(int offset) {
      int x = Math.max(0, offset);
      return inputOutput(floorIndex(x), x);
    }

    double cacheReadAt(int offset) {
      int x = Math.max(0, offset);
      return cacheRead(floorIndex(x), x);
    }

    int offsetAt(int index) {
      return offsets[index];
    }

    /**
     * Largest index in [from, high] whose offset is not after the given offset; offsets[from] must not be after it.
     */
    int indexOf(int offset, int from, int high) {
      int i = from;
      while (i < high && offsets[i + 1] <= offset) i++;
      return i;
    }

    int floorIndex(int offset) {
      int r = Arrays.binarySearch(offsets, offset);
      return r >= 0 ? r : Math.max(0, -r - 2);
    }

    int ceilIndex(int offset) {
      int r = Arrays.binarySearch(offsets, offset);
      return r >= 0 ? r : Math.min(offsets.length - 1, -r - 1);
    }

    double inputOutput(int index, int offset) {
      return value(inputOutput, inputOutputSlope, index, offset);
    }

    double cacheRead(int index, int offset) {
      return value(cacheRead, cacheReadSlope, index, offset);
    }

    private double value(double[] values, double tailSlope, int index, int offset) {
      int last = offsets.length - 1;
      if (index >= last)
        return values[last] + tailSlope * (offset - offsets[last]);
      return values[index] + (values[index + 1] - values[index]) * (offset - offsets[index]) / (offsets[index + 1] - offsets[index]);
    }

    private static double slope(int[] offsets, double[] values, int last) {
      return last < 1 ? 0 : (values[last] - values[last - 1]) / (offsets[last] - offsets[last - 1]);
    }
  }
}
