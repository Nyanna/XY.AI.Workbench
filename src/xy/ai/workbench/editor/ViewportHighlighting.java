package xy.ai.workbench.editor;

import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.logging.Level;
import java.util.logging.Logger;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextViewer;
import org.eclipse.jface.text.IViewportListener;
import org.eclipse.jface.text.rules.IToken;
import org.eclipse.jface.text.rules.ITokenScanner;
import org.eclipse.jface.text.rules.Token;
import org.eclipse.swt.SWT;
import org.eclipse.swt.SWTException;
import org.eclipse.swt.custom.StyledText;
import org.eclipse.swt.widgets.Display;
import org.eclipse.swt.widgets.Listener;
import xy.ai.workbench.editor.AIRuleScanner.ScanPlan;
import xy.ai.workbench.editor.AIRuleScanner.TokenRun;
import java.util.Objects;
import org.eclipse.jface.text.ITextViewerExtension5;

final class ViewportHighlighting {
  private static final Logger LOG = Logger.getLogger(ViewportHighlighting.class.getName());
  private static final int SCROLL_DEBOUNCE_MS = 150;
  private static final int CACHE_PADDING = 2 * 1024;
  private static final int MAX_SCAN_CHARS = 256 * 1024;
  private static final IToken DEFAULT_TOKEN = new Token(null);
  private final EditorManager manager;
  private final ExecutorService worker = Executors.newSingleThreadExecutor(task -> {
    Thread thread = new Thread(task, "ViewportHighlighting");
    thread.setDaemon(true);
    return thread;
  });
  private final Runnable afterScroll = this::scrollSettled;
  private final IViewportListener viewportListener = offset -> viewportChanged();
  private final Listener widgetViewportListener = event -> viewportChanged();
  private ITextViewer viewer;
  private StyledText widget;
  private Display display;
  private AIRuleScanner tokenizer;
  private SourceEditorPresentation presentation;
  private Window observedWindow;
  private long revision;
  private boolean scrollWaiting;
  private boolean running;
  private Cache cache;

  ViewportHighlighting(EditorManager manager) {
    this.manager = manager;
  }

  void install(ITextViewer viewer) {
    this.viewer = viewer;
    widget = viewer.getTextWidget();
    if (widget != null) {
      display = widget.getDisplay();
      widget.addListener(SWT.Resize, widgetViewportListener);
      // A programmatic or custom scroll can repaint without a viewport notification.
      widget.addListener(SWT.Paint, widgetViewportListener);
    }
    viewer.addViewportListener(viewportListener);
  }

  void uninstall() {
    reset();
    if (viewer != null)
      viewer.removeViewportListener(viewportListener);
    if (widget != null && !widget.isDisposed()) {
      widget.removeListener(SWT.Resize, widgetViewportListener);
      widget.removeListener(SWT.Paint, widgetViewportListener);
    }
    viewer = null;
    widget = null;
    worker.shutdownNow();
  }

  void setTokenizer(AIRuleScanner tokenizer, SourceEditorPresentation presentation) {
    this.tokenizer = tokenizer;
    this.presentation = presentation;
    reset();
    viewportChanged();
  }

  boolean isCurrentDocument(IDocument document, long version) {
    return !worker.isShutdown() && manager.getDocument() == document && revision == version;
  }

  void reset() {
    revision++;
    cache = null;
    observedWindow = null;
    scrollWaiting = false;
    if (display != null && !display.isDisposed())
      display.timerExec(-1, afterScroll);
  }

  void documentChanged() {
    // Retain the old window until its replacement arrives. JFace clips it on read.
    revision++;
  }

  void astReady() {
    if (!scrollWaiting)
      request();
  }

  void viewportChanged() {
    if (display == null || display.isDisposed() || worker.isShutdown())
      return;
    Window visible = visibleWindow();
    if (Objects.equals(observedWindow, visible))
      // Repaints of the same view must not keep restarting the timer.
      return;
    observedWindow = visible;
    manager.deferSpelling();
    if (visible == null)
      return;
    scrollWaiting = true;
    display.timerExec(SCROLL_DEBOUNCE_MS, afterScroll);
  }

  private void scrollSettled() {
    scrollWaiting = false;
    request();
  }

  private Window visibleWindow() {
    IDocument document = manager.getDocument();
    if (document == null || viewer == null || viewer.getDocument() != document || widget == null || widget.isDisposed())
      return null;
    int height = widget.getClientArea().height;
    if (height <= 0)
      return null;
    int topLine = widget.getLineIndex(0);
    int afterBottomLine = widget.getLineIndex(height - 1) + 1;
    int start = modelOffset(widget.getOffsetAtLine(topLine));
    int widgetEnd = afterBottomLine < widget.getLineCount() ? widget.getOffsetAtLine(afterBottomLine) : widget.getCharCount();
    int end = modelOffset(widgetEnd);
    if (end < 0 && widgetEnd > 0) {
      // Some widget/model mappings reject an exclusive endpoint at the document end.
      int last = modelOffset(widgetEnd - 1);
      if (last >= 0)
        end = last + 1;
    }
    if (start < 0 || end <= start || end > document.getLength())
      return null;
    return new Window(start, end);
  }

  private int modelOffset(int widgetOffset) {
    if (viewer instanceof ITextViewerExtension5 extension)
      return extension.widgetOffset2ModelOffset(widgetOffset);
    return viewer.getVisibleRegion().getOffset() + widgetOffset;
  }

  private boolean covers(Window visible) {
    return cache != null && cache.revision() == revision && cache.covers(visible);
  }

  private void request() {
    if (tokenizer == null || worker.isShutdown() || manager.hasPendingDocumentChanges() || manager.getAst() == null)
      return;
    Window visible = visibleWindow();
    if (visible == null)
      return;
    IDocument document = manager.getDocument();
    long version = revision;
    manager.reconcileSpelling(visible.start(), visible.end(), version, presentation);
    if (running || covers(visible))
      return;
    int start = Math.max(0, visible.start() - CACHE_PADDING);
    int end = visible.end() + Math.min(CACHE_PADDING, document.getLength() - visible.end());
    ScanPlan plan;
    try {
      plan = tokenizer.snapshot(document, manager.getAst().getRoot(), start, end, MAX_SCAN_CHARS);
    } catch (BadLocationException e) {
      LOG.log(Level.WARNING, "Could not capture the highlighting window", e);
      return;
    }
    // At most one scan can be in flight. Its completion considers only the latest window.
    AIRuleScanner scanner = tokenizer;
    Display ui = display;
    running = true;
    worker.execute(() -> {
      Cache result = null;
      try {
        result = new Cache(version, plan.start(), plan.end(), scanner.scan(plan));
      } catch (RuntimeException e) {
        LOG.log(Level.WARNING, "Could not tokenize the highlighting window", e);
      } finally {
        Cache completed = result;
        if (!ui.isDisposed())
          try {
            ui.asyncExec(() -> complete(document, version, visible, completed));
          } catch (SWTException e) {
            if (e.code != SWT.ERROR_DEVICE_DISPOSED)
              throw e;
          }
      }
    });
  }

  private void complete(IDocument document, long version, Window requested, Cache result) {
    running = false;
    if (worker.isShutdown())
      return;
    Window visible = visibleWindow();
    boolean current = isCurrentDocument(document, version);
    if (current && result != null && visible != null && result.covers(visible)) {
      cache = result;
      presentation.refresh(result.start(), result.end() - result.start());
    }
    // Don't immediately retry a failed scan of the same view. An edit or scroll can retry it.
    if (!scrollWaiting && (result != null || !current || !requested.equals(visible)))
      request();
  }

  ITokenScanner newCacheReader() {
    return new CacheReader();
  }

  private record Window(int start, int end) {
  }

  private record Cache(long revision, int start, int end, List<TokenRun> runs) {

    boolean covers(Window window) {
      return start <= window.start() && end >= window.end();
    }
  }

  private final class CacheReader implements ITokenScanner {
    private List<TokenRun> runs = List.of();
    private int index;
    private int cursor;
    private int end;
    private int offset;
    private int length;

    @Override
    public void setRange(IDocument document, int offset, int length) {
      runs = cache == null || document != manager.getDocument() ? List.of() : cache.runs();
      cursor = this.offset = offset;
      end = offset + length;
      this.length = 0;
      int lo = 0, hi = runs.size();
      while (lo < hi) {
        int mid = (lo + hi) >>> 1;
        if (runs.get(mid).end() <= offset)
          lo = mid + 1;
        else
          hi = mid;
      }
      index = lo;
    }

    @Override
    public IToken nextToken() {
      if (cursor >= end)
        return Token.EOF;
      offset = cursor;
      IToken token = DEFAULT_TOKEN;
      TokenRun run = index < runs.size() ? runs.get(index) : null;
      if (run == null || run.start() >= end)
        cursor = end;
      else if (cursor < run.start())
        cursor = run.start();
      else {
        cursor = Math.min(end, run.end());
        token = run.token();
        index++;
      }
      length = cursor - offset;
      return token;
    }

    @Override
    public int getTokenOffset() {
      return offset;
    }

    @Override
    public int getTokenLength() {
      return length;
    }
  }
}
