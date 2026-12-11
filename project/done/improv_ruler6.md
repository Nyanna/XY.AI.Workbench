Prüfe:
`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java`

Offene Punkte:
- Beim Scrollen nach oben wird nur der neu sichtbare Bereich gezeichnet. Die Zeile des letzten Cache-Markers darunter ist dann unbekannt, deshalb können dort zwei Cache-Marker näher als 20 Zeilen zusammenstehen. Das ist die Folge der Regel „Ruler merkt sich nur die davorliegende Zeile“.
- Ein Redraw nach einer neuen Antwort baue ich nicht ein, weil du das Zeichnen rein passiv willst. Der Marker erscheint deshalb erst beim nächsten Repaint. Die Antwort kommt sehr wahrscheinlich nach der Textänderung an, die das Zeichnen auslöst, und das könnte ein Teil deines „einige Zeit kein Marker“ sein.

Das Rendering geschieht vergleichsweise häufig gegenüber den Updates der Stats. Eine Vorberechnung der Slopes spart hier Computing.
Ich denke die Spacing Bedingung lässt sich auch anders Ableiten. Da der Slope bekannt ist, ist im Grunde vorberechenbar auf welche Offsets ein Cache Read Marker fällt. Könnte man nicht anhand der Höhe der Slope rein rechnerisch die Anzahl der Cache Read in der Offset Range des Widgets errechnen. Die Anzahl der Lines ind er view ist abgesehen von kleinen Höhenschwankungen Konstant. Ist die ANzahl der Cache Read Marker rechnerisch in der View für die geschätze Zeilenanzahl zu hoch liese sich ein Mudolo anwenden um nur noch jeden Nten Cache Read marker anzuzeigen. Das garantiert keine 20 Zeilen aber dennoch ausreichend Abstand.   
SystemInit:  id=bc4a495a-01f7-4d14-aa42-27cd23da370b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 12
Control Request:
```yaml
id: c790-37-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
  reason: Datei-Struktur der zu prüfenden Klasse lesen
```
/answer c790-37-0 allow
Control Request:
```yaml
id: c790-38-37
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: xJAQTc|TBMZQZ
          excert: import org.eclipse.jface.text.IDocument;
        - id: OffsetRulerColumn
          excert: "public class OffsetRulerColumn extends LineNumberRulerColumn {"
          children:
          - id: OffsetRulerColumn.QhnWjw|yhZqCh
            excert: public static final int INTERVAL = 1000;
          - id: OffsetRulerColumn.cdgpvh|ohpaTk
            excert: private int cursor;
          - id: OffsetRulerColumn.OffsetRulerColumn
            excert: public OffsetRulerColumn(TokenFactorTracker tokenFactor)
          - id: OffsetRulerColumn.createControl
            excert: "public Control createControl(CompositeRuler parentRuler, Composite parentContro…"
          - id: OffsetRulerColumn.computeNumberOfDigits
            excert: protected int computeNumberOfDigits()
          - id: OffsetRulerColumn.paintLine
            excert: "protected void paintLine(int line, int y, int lineHeight, GC gc, Display displa…"
          - id: OffsetRulerColumn.isCacheMarkAllowed
            excert: private boolean isCacheMarkAllowed(int line)
          - id: OffsetRulerColumn.refreshScale
            excert: private boolean refreshScale(IDocument document)
            docstring: Returns whether a scale with stats is available; an existing scale is never rep…
          - id: OffsetRulerColumn.useScale
            excert: private void useScale(Scale next)
          - id: OffsetRulerColumn.selectWindow
            excert: "private void selectWindow(ITextViewer viewer, int from, int to)"
          - id: OffsetRulerColumn.paintMark
            excert: "private void paintMark(GC gc, int y, int height, int bias, long mark, Color for…"
          - id: OffsetRulerColumn.lastCrossedMark
            excert: "private static long lastCrossedMark(double before, double after)"
          - id: OffsetRulerColumn.units
            excert: private static long units(double value)
          - id: OffsetRulerColumn.toModelOffset
            excert: "private static int toModelOffset(ITextViewer viewer, int widgetOffset)"
          - id: OffsetRulerColumn.Scale
            excert: /**  * Immutable cumulative token totals over document offsets. Starts at the o…
            docstring: "Immutable cumulative token totals over document offsets. Starts at the origin, …"
            children:
            - id: OffsetRulerColumn.Scale.VPtDJD|kgex0V
              excert: "static final Scale EMPTY = new Scale(new int[] { 0 }, new double[1], new double…"
            - id: OffsetRulerColumn.Scale.Scale
              excert: "private Scale(int[] offsets, double[] inputOutput, double[] cacheRead)"
            - id: OffsetRulerColumn.Scale.build
              excert: static Scale build(List<OffsetStats> source)
              docstring: "Returns null if the source cannot be read consistently. Tolerates unsorted, nul…"
            - id: OffsetRulerColumn.Scale.hasStats
              excert: boolean hasStats()
            - id: OffsetRulerColumn.Scale.inputOutputAt
              excert: double inputOutputAt(int offset)
            - id: OffsetRulerColumn.Scale.cacheReadAt
              excert: double cacheReadAt(int offset)
            - id: OffsetRulerColumn.Scale.offsetAt
              excert: int offsetAt(int index)
            - id: OffsetRulerColumn.Scale.indexOf
              excert: "int indexOf(int offset, int from, int high)"
              docstring: "Largest index in [from, high] whose offset is not after the given offset; offse…"
            - id: OffsetRulerColumn.Scale.floorIndex
              excert: int floorIndex(int offset)
            - id: OffsetRulerColumn.Scale.ceilIndex
              excert: int ceilIndex(int offset)
            - id: OffsetRulerColumn.Scale.inputOutput
              excert: "double inputOutput(int index, int offset)"
            - id: OffsetRulerColumn.Scale.cacheRead
              excert: "double cacheRead(int index, int offset)"
            - id: OffsetRulerColumn.Scale.value
              excert: "private double value(double[] values, double tailSlope, int index, int offset)"
            - id: OffsetRulerColumn.Scale.slope
              excert: "private static double slope(int[] offsets, double[] values, int last)"
```
/answer c790-38-37 allow
Control Request:
```yaml
id: c790-39-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
  reason: Gesamten Quelltext zur Prüfung lesen
```
/answer c790-39-0 allow
Control Request:
```yaml
id: c790-3a-39
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: xJAQTc|TBMZQZ
          excert: import org.eclipse.jface.text.IDocument;
        - id: OffsetRulerColumn
          excert: "public class OffsetRulerColumn extends LineNumberRulerColumn {"
          children:
          - id: OffsetRulerColumn.QhnWjw|yhZqCh
            excert: public static final int INTERVAL = 1000;
          - id: OffsetRulerColumn.cdgpvh|ohpaTk
            excert: private int cursor;
          - id: OffsetRulerColumn.OffsetRulerColumn
            excert: public OffsetRulerColumn(TokenFactorTracker tokenFactor)
          - id: OffsetRulerColumn.createControl
            excert: "public Control createControl(CompositeRuler parentRuler, Composite parentContro…"
          - id: OffsetRulerColumn.computeNumberOfDigits
            excert: protected int computeNumberOfDigits()
          - id: OffsetRulerColumn.paintLine
            excert: "protected void paintLine(int line, int y, int lineHeight, GC gc, Display displa…"
          - id: OffsetRulerColumn.isCacheMarkAllowed
            excert: private boolean isCacheMarkAllowed(int line)
          - id: OffsetRulerColumn.refreshScale
            excert: private boolean refreshScale(IDocument document)
            docstring: Returns whether a scale with stats is available; an existing scale is never rep…
          - id: OffsetRulerColumn.useScale
            excert: private void useScale(Scale next)
          - id: OffsetRulerColumn.selectWindow
            excert: "private void selectWindow(ITextViewer viewer, int from, int to)"
          - id: OffsetRulerColumn.paintMark
            excert: "private void paintMark(GC gc, int y, int height, int bias, long mark, Color for…"
          - id: OffsetRulerColumn.lastCrossedMark
            excert: "private static long lastCrossedMark(double before, double after)"
          - id: OffsetRulerColumn.units
            excert: private static long units(double value)
          - id: OffsetRulerColumn.toModelOffset
            excert: "private static int toModelOffset(ITextViewer viewer, int widgetOffset)"
          - id: OffsetRulerColumn.Scale
            excert: /**  * Immutable cumulative token totals over document offsets. Starts at the o…
            docstring: "Immutable cumulative token totals over document offsets. Starts at the origin, …"
            children:
            - id: OffsetRulerColumn.Scale.VPtDJD|kgex0V
              excert: "static final Scale EMPTY = new Scale(new int[] { 0 }, new double[1], new double…"
            - id: OffsetRulerColumn.Scale.Scale
              excert: "private Scale(int[] offsets, double[] inputOutput, double[] cacheRead)"
            - id: OffsetRulerColumn.Scale.build
              excert: static Scale build(List<OffsetStats> source)
              docstring: "Returns null if the source cannot be read consistently. Tolerates unsorted, nul…"
            - id: OffsetRulerColumn.Scale.hasStats
              excert: boolean hasStats()
            - id: OffsetRulerColumn.Scale.inputOutputAt
              excert: double inputOutputAt(int offset)
            - id: OffsetRulerColumn.Scale.cacheReadAt
              excert: double cacheReadAt(int offset)
            - id: OffsetRulerColumn.Scale.offsetAt
              excert: int offsetAt(int index)
            - id: OffsetRulerColumn.Scale.indexOf
              excert: "int indexOf(int offset, int from, int high)"
              docstring: "Largest index in [from, high] whose offset is not after the given offset; offse…"
            - id: OffsetRulerColumn.Scale.floorIndex
              excert: int floorIndex(int offset)
            - id: OffsetRulerColumn.Scale.ceilIndex
              excert: int ceilIndex(int offset)
            - id: OffsetRulerColumn.Scale.inputOutput
              excert: "double inputOutput(int index, int offset)"
            - id: OffsetRulerColumn.Scale.cacheRead
              excert: "double cacheRead(int index, int offset)"
            - id: OffsetRulerColumn.Scale.value
              excert: "private double value(double[] values, double tailSlope, int index, int offset)"
            - id: OffsetRulerColumn.Scale.slope
              excert: "private static double slope(int[] offsets, double[] values, int last)"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java instead."
```
/answer c790-3a-39 allow
Text:
 Ich brauche den Quelltext der Klasse selbst, deshalb lese ich die Knoten gezielt.
Control Request:
```yaml
id: c790-3b-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    regexp: .
  reason: Vollständigen Quelltext der Klasse und aller Methoden abrufen
```
/answer c790-3b-0 allow
Control Request:
```yaml
id: c790-3c-3b
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: xJAQTc|TBMZQZ
          code: |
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
        - id: OffsetRulerColumn
          excert: "public class OffsetRulerColumn extends LineNumberRulerColumn {"
          children:
          - id: OffsetRulerColumn.QhnWjw|yhZqCh
            code: |2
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
          - id: OffsetRulerColumn.cdgpvh|ohpaTk
            code: |2
                private int cursor;
                private int lastPaintedLine = NO_LINE;
                private int lastCacheLine = NO_LINE;
          - id: OffsetRulerColumn.OffsetRulerColumn
            code: |2
                public OffsetRulerColumn(TokenFactorTracker tokenFactor) {
                  this.tokenFactor = tokenFactor;
                }
          - id: OffsetRulerColumn.createControl
            code: |2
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
          - id: OffsetRulerColumn.computeNumberOfDigits
            code: |2
                @Override
                protected int computeNumberOfDigits() {
                  IDocument document = getParentRuler().getTextViewer().getDocument();
                  int marks = document == null ? 0 : document.getLength() / INTERVAL;
                  return marks >= 100 ? 3 : marks >= 10 ? 2 : 1;
                }
          - id: OffsetRulerColumn.paintLine
            code: |2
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
          - id: OffsetRulerColumn.isCacheMarkAllowed
            code: |2
                private boolean isCacheMarkAllowed(int line) {
                  return lastCacheLine == NO_LINE || line == lastCacheLine || Math.abs(line - lastCacheLine) >= CACHE_MARK_LINE_DISTANCE;
                }
          - id: OffsetRulerColumn.refreshScale
            code: |2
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
          - id: OffsetRulerColumn.useScale
            code: |2
                private void useScale(Scale next) {
                  scale = next;
                  windowFrom = 1;
                  windowTo = 0;
                  cursor = 0;
                  lastCacheLine = NO_LINE;
                }
          - id: OffsetRulerColumn.selectWindow
            code: |2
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
          - id: OffsetRulerColumn.paintMark
            code: |2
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
          - id: OffsetRulerColumn.lastCrossedMark
            code: |2
                private static long lastCrossedMark(double before, double after) {
                  long mark = units(after);
                  return mark > 0 && mark > units(before) ? mark : 0;
                }
          - id: OffsetRulerColumn.units
            code: |2
                private static long units(double value) {
                  return (long) Math.floor(value / INTERVAL);
                }
          - id: OffsetRulerColumn.toModelOffset
            code: |2
                private static int toModelOffset(ITextViewer viewer, int widgetOffset) {
                  if (viewer instanceof ITextViewerExtension5 ext)
                    return ext.widgetOffset2ModelOffset(widgetOffset);
                  return widgetOffset;
                }
          - id: OffsetRulerColumn.Scale
            excert: /**  * Immutable cumulative token totals over document offsets. Starts at the o…
            docstring: "Immutable cumulative token totals over document offsets. Starts at the origin, …"
            children:
            - id: OffsetRulerColumn.Scale.VPtDJD|kgex0V
              code: |2
                    static final Scale EMPTY = new Scale(new int[] { 0 }, new double[1], new double[1]);
                    private static final Comparator<OffsetStats> BY_OFFSET = Comparator.comparingInt((OffsetStats s) -> s.offset);
                    private final int[] offsets;
                    private final double[] inputOutput;
                    private final double[] cacheRead;
                    private final double inputOutputSlope;
                    private final double cacheReadSlope;
            - id: OffsetRulerColumn.Scale.Scale
              code: |2
                    private Scale(int[] offsets, double[] inputOutput, double[] cacheRead) {
                      this.offsets = offsets;
                      this.inputOutput = inputOutput;
                      this.cacheRead = cacheRead;
                      int last = offsets.length - 1;
                      inputOutputSlope = slope(offsets, inputOutput, last);
                      cacheReadSlope = slope(offsets, cacheRead, last);
                    }
            - id: OffsetRulerColumn.Scale.build
              code: |2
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
            - id: OffsetRulerColumn.Scale.hasStats
              code: |2
                    boolean hasStats() {
                      int last = offsets.length - 1;
                      return inputOutput[last] > 0 || cacheRead[last] > 0;
                    }
            - id: OffsetRulerColumn.Scale.inputOutputAt
              code: |2
                    double inputOutputAt(int offset) {
                      int x = Math.max(0, offset);
                      return inputOutput(floorIndex(x), x);
                    }
            - id: OffsetRulerColumn.Scale.cacheReadAt
              code: |2
                    double cacheReadAt(int offset) {
                      int x = Math.max(0, offset);
                      return cacheRead(floorIndex(x), x);
                    }
            - id: OffsetRulerColumn.Scale.offsetAt
              code: |2
                    int offsetAt(int index) {
                      return offsets[index];
                    }
            - id: OffsetRulerColumn.Scale.indexOf
              code: |2
                    int indexOf(int offset, int from, int high) {
                      int i = from;
                      while (i < high && offsets[i + 1] <= offset) i++;
                      return i;
                    }
            - id: OffsetRulerColumn.Scale.floorIndex
              code: |2
                    int floorIndex(int offset) {
                      int r = Arrays.binarySearch(offsets, offset);
                      return r >= 0 ? r : Math.max(0, -r - 2);
                    }
            - id: OffsetRulerColumn.Scale.ceilIndex
              code: |2
                    int ceilIndex(int offset) {
                      int r = Arrays.binarySearch(offsets, offset);
                      return r >= 0 ? r : Math.min(offsets.length - 1, -r - 1);
                    }
            - id: OffsetRulerColumn.Scale.inputOutput
              code: |2
                    double inputOutput(int index, int offset) {
                      return value(inputOutput, inputOutputSlope, index, offset);
                    }
            - id: OffsetRulerColumn.Scale.cacheRead
              code: |2
                    double cacheRead(int index, int offset) {
                      return value(cacheRead, cacheReadSlope, index, offset);
                    }
            - id: OffsetRulerColumn.Scale.value
              code: |2
                    private double value(double[] values, double tailSlope, int index, int offset) {
                      int last = offsets.length - 1;
                      if (index >= last)
                        return values[last] + tailSlope * (offset - offsets[last]);
                      return values[index] + (values[index + 1] - values[index]) * (offset - offsets[index]) / (offsets[index + 1] - offsets[index]);
                    }
            - id: OffsetRulerColumn.Scale.slope
              code: |2
                    private static double slope(int[] offsets, double[] values, int last) {
                      return last < 1 ? 0 : (values[last] - values[last - 1]) / (offsets[last] - offsets[last - 1]);
                    }
```
/answer c790-3c-3b allow
ReasoningToken: 6133
Control Request:
```yaml
id: c790-3d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: class OffsetStats|samples\(\)|OffsetRulerColumn
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "Prüfen, wie TokenFactorTracker die Samples liefert (Thread-Sicherheit, Mutabilität von OffsetStats) und wo OffsetRulerColumn verwendet wird"
```
/answer c790-3d-0 allow
Control Request:
```yaml
id: c790-3e-3d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/editor/AITextEditor.java
          matches:
          - import xy.ai.workbench.editor.intern.OffsetRulerColumn;
          - OffsetRulerColumn ruler = new OffsetRulerColumn(tokenFactor());
        - path: xy/ai/workbench/editor/intern/OffsetRulerColumn.java
          matches:
          - "public class OffsetRulerColumn extends LineNumberRulerColumn {"
          - "public OffsetRulerColumn(TokenFactorTracker tokenFactor) {"
          - "List<OffsetStats> source = tokenFactor == null ? null : tokenFactor.samples();"
        - path: xy/ai/workbench/editor/intern/TokenFactorTracker.java
          matches:
          - "public List<OffsetStats> samples() {"
          - "public static class OffsetStats extends TokenStats {"
```
/answer c790-3e-3d allow
Control Request:
```yaml
id: c790-3f-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/TokenFactorTracker.java
    regexp: samples|class OffsetStats|class TokenStats|synchronized|CopyOnWrite|offset
  reason: "Quelltext von samples() und OffsetStats lesen, um Annahmen der Ruler-Klasse zu prüfen"
```
/answer c790-3f-0 allow
Control Request:
```yaml
id: c790-40-3f
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/TokenFactorTracker.java
        nodes:
        - id: TokenFactorTracker.ERsT0i|wpmvvC
          code: |2
              private static final int FULL_HISTORY_LENGTH_LIMIT = 512 * 1024;
              private static final int RECENT_SAMPLE_LIMIT = 10;
              private final String filePath;
              private IDocument document;
              private List<OffsetStats> samples = new ArrayList<>(List.of(new OffsetStats(0)));
        - id: TokenFactorTracker.samples
          code: |2
              public List<OffsetStats> samples() {
                return samples;
              }
        - id: TokenFactorTracker.seed
          code: "  public void seed(Node root, IDocument doc) {\n\tif(doc != document) {\n\t\tsamples = new ArrayList<>(List.of(new OffsetStats(0)));\n\t\tdocument = doc;\n\t}\n    if (doc == document && samples.size() > 1)\n      return;\n    document = doc;\n    collect(root, doc);\n  }\n"
        - id: TokenFactorTracker.collect
          code: |2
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
        - id: TokenFactorTracker.add
          code: |2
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
        - id: TokenFactorTracker.OffsetStats
          excert: "public static class OffsetStats extends TokenStats {"
          children:
          - id: TokenFactorTracker.OffsetStats.NFJ87m|BAqamb
            code: |2
                  public int offset;
          - id: TokenFactorTracker.OffsetStats.OffsetStats
            code: |2
                  public OffsetStats(int offset) {
                    this.offset = offset;
                  }
          - id: TokenFactorTracker.OffsetStats.OffsetStats_2
            code: |2
                  public OffsetStats(int offset, TokenStats stats) {
                    this(offset);
                    add(stats);
                  }
```
/answer c790-40-3f allow
Result Stats: id=bc4a495a-01f7-4d14-aa42-27cd23da370b, total: 39508, in: 12, out: 13521, reason: 3756, read: 69506, write: 25975, start: 1796988675932, end: 1796988726514, time: 50450, total: 112836, control: 132, recv: 615
ReasoningToken: 3756
Ich habe die Datei gelesen und `TokenFactorTracker.samples()` und `OffsetStats` zum Abgleich geprüft. Geändert habe ich nichts.

## Zu deinen offenen Punkten

1. **Scroll nach oben:** Deine Analyse stimmt. Die Ursache ist aber größer als die Folge „zwei Marker unter 20 Zeilen Abstand“. Die Anzeige hängt von der Zeichenreihenfolge ab (`lastCacheLine`, `lastPaintedLine`, der Reset bei `line < lastPaintedLine`). Dieselbe Zeile kann bei einem Teil-Repaint anders aussehen als bei einem Voll-Repaint. Das Flackern bei Teil-Repaints hat dieselbe Ursache.
2. **Kein Redraw nach neuer Antwort:** Das ist mit passivem Zeichnen konsistent. Der Marker erscheint erst beim nächsten Repaint. Das Verhalten ist nachvollziehbar, aber nicht falsch.

## Dein Vorschlag: Stride statt Zeilenabstand

Die Richtung ist gut. Eine reine Funktion von (Marker, Stride) ersetzt den zustandsbehafteten Abstandstest. Damit entfallen `lastCacheLine`, `lastPaintedLine`, `NO_LINE`, `CACHE_MARK_LINE_DISTANCE` und `isCacheMarkAllowed`. Zwei Dinge würde ich anders machen.

**1. Die Slopes sparen kaum Rechenzeit.**
- `value()` macht pro Zeile höchstens vier Interpolationen mit je einer Division.
- Die Kosten liegen bei den `StyledText`-Aufrufen (`getOffsetAtLine`, `getBaseline`, `getLineHeight`), beim Offset-Mapping und beim `drawString`.
- Vorberechnete Slopes lohnen sich trotzdem, aber für den Stride. Dafür brauchst du die Anzahl der Marker pro Segment, und die liefert der Slope direkt.

**2. Den Stride würde ich nicht aus dem sichtbaren Bereich ableiten.**
- Wenn der Stride vom Viewport abhängt, ändert er sich beim Scrollen.
- Bei Teil-Repaints (dein Punkt 1) bekäme der neu gezeichnete Streifen dann einen anderen Stride als der stehengebliebene Rest. Das gäbe ein inkonsistentes Bild auf demselben Bildschirm.
- Stabil bleibt der Stride, wenn er eine Funktion der Position ist. Er kommt dann aus dem Cache-Slope des Segments und der durchschnittlichen Zeilenlänge des Dokuments:

```
Zeilen pro Marker = INTERVAL / (slope * charsPerLine)
stride            = nächste Zweierpotenz >= 20 * slope * charsPerLine / INTERVAL   (mindestens 1)
```

- `charsPerLine` ist `document.getLength() / document.getNumberOfLines()`. Es ist unabhängig vom Scrollen und ändert sich nur bei Edits.
- Das nutzt deine Beobachtung (konstante Zeilenzahl, Slope bekannt). Es ist lokal adaptiv: Ein Segment mit hohem Cache-Read bekommt einen großen Stride, ein flaches Segment zeigt jeden Marker.
- Die Variante „Anzahl der Marker im Viewport durch erlaubte Anzahl“ ist einfacher. Ich würde sie nur nehmen, wenn dir die Konsistenz beim Scrollen egal ist.

**Zweierpotenzen statt beliebigem N:**
- Die Markermengen sind dann ineinander verschachtelt (Stride 4 ist eine Teilmenge von Stride 2).
- Bei einem Wechsel des Strides verschwinden oder erscheinen Marker, aber sie springen nicht.
- Bei Stride 3 gegenüber Stride 2 würden sie dagegen verrutschen.

**Mehrere Marker in einer Zeile:** Beim Stride darf nicht einfach `mark % stride == 0` auf den letzten überschrittenen Marker geprüft werden. Sonst fällt eine Zeile weg, obwohl ein Vielfaches des Strides in ihr liegt. Richtig ist:

```java
long before = units(scale.cacheRead(low, from));
long after = units(scale.cacheRead(high, last));
long shown = after / stride * stride;
cache = shown > before && shown > 0 ? shown : 0;
```

Bei Stride 1 ist das identisch zum heutigen `lastCrossedMark`.

**Skizze in `Scale`:**

```java
private final double[] cacheSlopes; // pro Segment, in build() einmal berechnet; Tail = letzter Slope

int cacheStride(int index, double charsPerLine) {
  double perLine = cacheSlopes[index] * charsPerLine / INTERVAL;
  int stride = 1;
  while (stride * 1.0 < perLine * CACHE_MARK_LINE_DISTANCE) stride <<= 1;
  return stride;
}
```

`value()` kann dieselben Slopes für die Interpolation verwenden: `values[i] + slopes[i] * (offset - offsets[i])`. Das spart die Division. Der Zusatzcode beträgt ein Array und etwa zehn Zeilen.

**Grenzen:**
- Der Abstand von 20 Zeilen ist damit nur im Mittel gesichert. Das hattest du schon so eingeschätzt.
- Sehr unterschiedlich lange Zeilen verfälschen `charsPerLine`. Eine Antwort mit vielen kurzen Zeilen kann dichter werden als berechnet.
- Läuft eine Zeile über eine Segmentgrenze, nehme ich den Stride des Endsegments (`high`).

## Weitere Befunde beim Prüfen

- **Datenquelle:** `Scale.build` und `refreshScale` sind robust genug. `toArray` auf der `ArrayList` wirft keine `ConcurrentModificationException`. Nullwerte werden gefiltert. Die Änderungserkennung über Liste, Größe und letztes Element deckt beide Modi von `TokenFactorTracker.add` ab (In-place-Anhängen und neue Fensterliste).
- **`samples` nicht `volatile`:** Das ist nur relevant, falls `seed` nicht im UI-Thread läuft. Dein Kommentar „UI thread only“ gilt für die Ruler-Klasse, nicht für den Tracker. Das habe ich nicht weiter verfolgt.
- **Segmentzahl:** Ohne Full-History hat die Liste höchstens etwa 10 Samples. Die lineare Suche in `indexOf` ist dort unkritisch. Im Full-History-Modus (bis 512 KB Dokumentlänge) kann sie größer werden, aber `cursor` hält die Suche pro Zeile kurz.
- **Kein Fehler gefunden** in `characters`-Berechnung, Window-Auswahl oder `lastCrossedMark`.

Soll ich den Stride-Ansatz mit Zweierpotenzen und Segment-Slopes umsetzen und den alten Abstandsmechanismus entfernen?
Gib mir eine Minute
Result Stats: id=bc4a495a-01f7-4d14-aa42-27cd23da370b, total: 45962, in: 14, out: 13558, read: 95481, write: 32390, start: 1796988982751, end: 1796988984960, time: 2162, total: 114998, control: 47, sent: 1, recv: 20
SystemInit:  id=bc4a495a-01f7-4d14-aa42-27cd23da370b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Klar, nimm dir die Zeit. Ich ändere bis dahin nichts an der Datei.

Ja aber Springende Marker wären kein Problem. Die Cache Marker sind ein reines Indiz. Sie sollten auf den Stat Offsets nahezu exakt sein. Darüber hinaus reicht annähernd. Springen ist okay und auch eine begrenzte Abstandsunterschreitung ist okay. Wichtiger ist der Performance bei sehr großen Dateien. Auch ein Rendering ist dem gegenüber billig. Daher ist der Hauptpunkt das auf Offsetbasis gearbeitet wird und das Dateiänderungen die Performance durch den Ruler nicht drücken. Daher reicht auch passives Rendering. Wichtiger sind die Kosten beim Rendering, ausgelöst durch Edits und das neuberechnungen erst Lazy durch das Rendering geschehen und nciht bei jeder Änderung. Allerdings tut im normalen Verlauf ein Append auch gleichzeitig das Rendering auslösen. 
SystemInit:  id=bc4a495a-01f7-4d14-aa42-27cd23da370b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Dann nehme ich die einfache Variante. Der Stride kommt aus dem sichtbaren Offsetbereich und wird nur in `selectWindow` berechnet, also lazy beim Rendering. Edits kosten damit nichts. Das Label bleibt der echte kumulierte Wert (Tausender), nur die Sichtbarkeit wird ausgedünnt. An den Stat-Offsets bleibt die Zahl dadurch exakt.
ReasoningToken: 6756
Control Request:
```yaml
id: c790-41-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.QhnWjw|yhZqCh
    old_text: |2
        private static final int NO_LINE = Integer.MIN_VALUE;
    new_text: ""
  replace:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.cdgpvh|ohpaTk
    source: |2
        private int cursor;
        // Shows only every n-th cache mark, derived from the marks per line in the viewport.
        private int cacheStride = 1;
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.paintLine
    source: |2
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
          if (characters == 0 && refreshScale(viewer.getDocument())) {
            int from = Math.max(0, start - 1);
            selectWindow(viewer, from, last);
            int low = scale.indexOf(from, scale.offsetAt(cursor) <= from ? cursor : windowLow, windowHigh);
            int high = scale.indexOf(last, low, windowHigh);
            cursor = high;
            tokens = lastCrossedMark(scale.inputOutput(low, from), scale.inputOutput(high, last), 1);
            if (tokens == 0)
              cache = lastCrossedMark(scale.cacheRead(low, from), scale.cacheRead(high, last), cacheStride);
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
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.useScale
    source: |2
        private void useScale(Scale next) {
          scale = next;
          windowFrom = 1;
          windowTo = 0;
          cursor = 0;
          cacheStride = 1;
        }
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.selectWindow
    source: |2
        private void selectWindow(ITextViewer viewer, int from, int to) {
          if (from >= windowFrom && to <= windowTo)
            return;
          int top = viewer.getTopIndexStartOffset();
          windowFrom = top < 0 ? from : Math.min(from, top);
          windowTo = Math.max(to, viewer.getBottomIndexEndOffset());
          windowLow = scale.floorIndex(windowFrom);
          windowHigh = scale.ceilIndex(windowTo);
          cursor = windowLow;
          int lines = viewer.getBottomIndex() - viewer.getTopIndex() + 1;
          double marks = (scale.cacheReadAt(windowTo) - scale.cacheReadAt(windowFrom)) / INTERVAL;
          cacheStride = lines <= 0 ? 1 : (int) Math.max(1, Math.ceil(marks * CACHE_MARK_LINE_DISTANCE / lines));
        }
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.lastCrossedMark
    source: |2
        private static long lastCrossedMark(double before, double after, int stride) {
          long mark = units(after);
          long previous = units(before);
          return mark > 0 && mark > previous && mark / stride * stride > previous ? mark : 0;
        }
  delete:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.isCacheMarkAllowed
  reason: Zustandsbehafteten Zeilenabstandstest durch einen lazy in selectWindow berechneten Stride (jeder n-te Cache-Marker) ersetzen
```
/answer c790-41-0 allow
Text:
 Ich prüfe, ob keine Referenzen auf die entfernten Felder übrig sind, und ob es einen Build-Befehl gibt.
Control Request:
```yaml
id: c790-42-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: NO_LINE|lastCacheLine|lastPaintedLine|isCacheMarkAllowed|lastCrossedMark|cacheStride|CACHE_MARK_LINE_DISTANCE
    file_include_mask:
    - '*.java'
    intent: check_existence
    limit: 30
  reason: Verwaiste Referenzen auf entfernte Felder und Methoden finden
```
/answer c790-42-0 allow
Control Request:
```yaml
id: c790-43-42
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/editor/intern/OffsetRulerColumn.java
          matches:
          - private static final int CACHE_MARK_LINE_DISTANCE = 20;
          - private int cacheStride = 1;
          - "tokens = lastCrossedMark(scale.inputOutput(low, from), scale.inputOutput(high, last), 1);"
          - "cache = lastCrossedMark(scale.cacheRead(low, from), scale.cacheRead(high, last), cacheStride);"
          - cacheStride = 1;
          - "cacheStride = lines <= 0 ? 1 : (int) Math.max(1, Math.ceil(marks * CACHE_MARK_LINE_DISTANCE / lines));"
          - "private static long lastCrossedMark(double before, double after, int stride) {"
```
/answer c790-43-42 allow
ReasoningToken: 118
Control Request:
```yaml
id: c790-44-0
tool: run_command
arguments:
  items:
  - id: build
    cwd: /home/user/xyan/xy.ai.workbench
  reason: Kompilierbarkeit nach der Änderung prüfen
```
/answer c790-44-0 allow
Control Request:
```yaml
id: c790-45-44
result:
  structuredContent:
    errors:
    - index: 0
      error: Unknown command id 'build'.
```
/answer c790-45-44 allow
Result Stats: id=bc4a495a-01f7-4d14-aa42-27cd23da370b, total: 68697, in: 22, out: 24562, read: 247380, write: 44113, start: 1796989279483, end: 1796989288586, time: 9035, total: 192134, control: 68, recv: 179
Ich habe den Stride-Ansatz in `OffsetRulerColumn.java` umgesetzt. Kompiliert habe ich nicht: Es gibt keine Build-Kommando-ID `build`, und die vorhandenen IDs kenne ich nicht. Eine Suche zeigt keine Referenzen mehr auf die entfernten Felder und Methoden.

**Entfernt:** `NO_LINE`, `lastPaintedLine`, `lastCacheLine`, `isCacheMarkAllowed` und der Reset-Test in `paintLine`. Die Anzeige hängt damit nicht mehr von der Zeichenreihenfolge ab.

**Neu:**
- **Stride:** Das Feld `cacheStride` wird nur in `selectWindow` berechnet. Das läuft lazy beim Rendering und nur, wenn das Fenster verlassen wird.
  - Formel: `ceil(Cache-Marker im Fenster × 20 / sichtbare Zeilen)`, mindestens 1.
  - Die Marker im Fenster kommen aus zwei `cacheReadAt`-Aufrufen am Fensterrand. Ein Edit löst keine Berechnung aus.
- **Reset:** `useScale` setzt den Stride auf 1 zurück.
- **`lastCrossedMark(before, after, stride)`:** Die Zeile zeigt einen Marker, wenn in ihr ein Vielfaches des Strides überschritten wird. Das Label bleibt der echte kumulierte Tausenderwert, nur die Sichtbarkeit wird ausgedünnt. An den Stat-Offsets bleibt die Zahl dadurch exakt. Die Token-Marker rufen die Methode mit Stride 1 auf und verhalten sich wie vorher.

**Beschränkungen:**
- **Stride-Aktualität:** Der Stride gilt für das aktuelle Fenster. Nach Resize oder großen Edits wird er erst beim nächsten Verlassen des Fensters neu berechnet. Das passt zu deinem Lazy-Wunsch, kann aber kurz veraltet sein.
- **Marker springen:** Weil der Stride ein beliebiges N ist, springen Marker beim Wechsel. Das hattest du als unkritisch eingestuft.
- **Slopes:** Vorberechnete Segment-Slopes habe ich nicht eingebaut. Der Stride braucht sie nicht, und die Ersparnis bei `value()` ist gegenüber den `StyledText`-Aufrufen gering.

Der Build bleibt zu prüfen. Wenn du mir die Kommando-ID nennst, führe ich ihn aus.
`runTests`
SystemInit:  id=bc4a495a-01f7-4d14-aa42-27cd23da370b, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: c790-46-0
tool: run_command
arguments:
  items:
  - id: runTests
    cwd: /home/user/xyan/xy.ai.workbench
  reason: Tests nach der Stride-Änderung ausführen (Kommando-ID vom Nutzer genannt)
```
/answer c790-46-0 allow
[xy.ai.req:ClaudeCode:bca000c0-afb9-409c-8485-c04304e2b803]