package xy.ai.workbench.editor.spellcheck;

import java.util.ArrayDeque;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.WeakHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.logging.Level;
import java.util.logging.Logger;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.source.ISourceViewer;
import org.eclipse.swt.SWT;
import org.eclipse.swt.SWTException;
import org.eclipse.swt.widgets.Display;
import xy.ai.workbench.editor.EditorManager;
import xy.ai.workbench.editor.ISpellChecker;
import xy.ai.workbench.editor.mdast.nodes.Node;
import xy.ai.workbench.editor.SourceEditorPresentation;

public class SpellCheckReconciler implements ISpellChecker {
  private static final Logger LOG = Logger.getLogger(SpellCheckReconciler.class.getName());
  private static final int RECENT_LEAVES = 128;
  private static final int RECENT_CHARS = 512 * 1024;
  private final EditorManager manager;
  private final SpellingStrategy strategy;
  private final Display display;
  private final ExecutorService worker = Executors.newSingleThreadExecutor(task -> {
    Thread thread = new Thread(task, "ViewportSpellcheck");
    thread.setDaemon(true);
    return thread;
  });
  // The AST preserves untouched leaf instances and reuses a changed leaf on its fast path.
  private final Set<Node> checked = Collections.newSetFromMap(new WeakHashMap<>());
  // Structural edits can recreate untouched leaves. Relative results for exact text can be reused.
  private final Map<String, List<SpellingProblem>> recent = new LinkedHashMap<>(16, 0.75f, true);
  private final ArrayDeque<Span> pending = new ArrayDeque<>();
  private int recentChars;
  private long inputEpoch;
  private View view;
  private Job active;

  public SpellCheckReconciler(ISourceViewer sourceViewer, EditorManager manager) {
    this.manager = manager;
    strategy = new SpellingStrategy(sourceViewer);
    display = sourceViewer.getTextWidget().getDisplay();
    manager.setSpellChecker(this);
  }

  @Override
  public void reconcileViewport(IDocument document, Node root, int start, int end, long revision, SourceEditorPresentation presentation) {
    if (worker.isShutdown() || !manager.isCurrentDocument(document, revision))
      return;
    pending.clear();
    view = new View(document, revision, presentation);
    collect(root, root.getOffset(), start, end);
    startNext();
  }

  @Override
  public void defer() {
    pending.clear();
    view = null;
  }

  @Override
  public void astUpdated(Node node) {
    checked.remove(node);
  }

  @Override
  public void reset() {
    defer();
    checked.clear();
    recent.clear();
    recentChars = 0;
    inputEpoch++;
  }

  @Override
  public void dispose() {
    reset();
    worker.shutdownNow();
  }

  private void collect(Node node, int offset, int from, int to) {
    int nodeEnd = offset + node.length();
    int start = Math.max(from, offset);
    int end = Math.min(to, nodeEnd);
    if (start >= end)
      return;
    var children = node.children;
    if (!node.enableSpellcheck || (children.isEmpty() && node.length() > LanguageToolClient.MAX_TEXT_LENGTH)) {
      pending.addLast(new Span(null, start, end));
      return;
    }
    if (children.isEmpty()) {
      if (!checked.contains(node) && (active == null || active.span().node() != node || active.view().revision() != view.revision() || active.inputEpoch() != inputEpoch))
        pending.addLast(new Span(node, offset, nodeEnd));
      return;
    }
    // Skip offscreen siblings; AST offsets are relative to the parent.
    int lo = 0, hi = children.size();
    while (lo < hi) {
      int mid = (lo + hi) >>> 1;
      if (offset + children.get(mid).end <= start)
        lo = mid + 1;
      else
        hi = mid;
    }
    for (int i = lo; i < children.size(); i++) {
      Node child = children.get(i);
      int childStart = offset + child.start;
      if (childStart >= end)
        break;
      collect(child, childStart, start, end);
    }
  }

  private boolean isCurrent(View view) {
    return manager.isCurrentDocument(view.document(), view.revision());
  }

  private void startNext() {
    while (active == null && view != null && !pending.isEmpty() && !worker.isShutdown() && isCurrent(view)) {
      Span span = pending.removeFirst();
      View target = view;
      if (span.node() == null) {
        apply(target, span, List.of());
        continue;
      }
      if (checked.contains(span.node()))
        continue;
      String text;
      try {
        text = target.document().get(span.start(), span.length());
      } catch (BadLocationException e) {
        LOG.log(Level.WARNING, "Could not capture the spelling leaf", e);
        continue;
      }
      List<SpellingProblem> cached = recent.get(text);
      if (cached != null)
        apply(target, span, cached);
      else {
        Job job = new Job(target, span, text, inputEpoch);
        active = job;
        worker.execute(() -> check(job));
      }
    }
  }

  private void check(Job job) {
    List<SpellingProblem> results = null;
    try {
      results = strategy.check(job.text()).orElse(null);
    } catch (RuntimeException e) {
      LOG.log(Level.WARNING, "Could not check the spelling leaf", e);
    } finally {
      var completed = results;
      if (!display.isDisposed())
        try {
          display.asyncExec(() -> complete(job, completed));
        } catch (SWTException e) {
          if (e.code != SWT.ERROR_DEVICE_DISPOSED)
            throw e;
        }
    }
  }

  private void complete(Job job, List<SpellingProblem> results) {
    active = null;
    if (worker.isShutdown())
      return;
    if (job.inputEpoch() == inputEpoch) {
      if (results == null) {
        // A failed check is not a clean leaf. Retry on the next debounced trigger.
        defer();
        return;
      }
      remember(job.text(), results);
      if (isCurrent(job.view()))
        apply(job.view(), job.span(), results);
    }
    startNext();
  }

  private void remember(String text, List<SpellingProblem> results) {
    if (recent.put(text, results) == null)
      recentChars += text.length();
    var entries = recent.keySet().iterator();
    while (recent.size() > RECENT_LEAVES || recentChars > RECENT_CHARS) {
      recentChars -= entries.next().length();
      entries.remove();
    }
  }

  private void apply(View target, Span span, List<SpellingProblem> results) {
    var update = strategy.applyAnnotations(target.document(), results, span.start(), span.length());
    if (update == SpellingStrategy.AnnotationUpdate.NO_MODEL)
      return;
    if (span.node() != null)
      checked.add(span.node());
    if (update == SpellingStrategy.AnnotationUpdate.CHANGED)
      // Let the AnnotationPainter process the model event before rebuilding the presentation.
      display.asyncExec(() -> {
        if (isCurrent(target))
          target.presentation().refresh(span.start(), span.length());
      });
  }

  private record Span(Node node, int start, int end) {

    int length() {
      return end - start;
    }
  }

  private record View(IDocument document, long revision, SourceEditorPresentation presentation) {
  }

  private record Job(View view, Span span, String text, long inputEpoch) {
  }
}
