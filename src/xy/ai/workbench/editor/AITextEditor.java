package xy.ai.workbench.editor;

import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextViewerExtension2;
import org.eclipse.jface.text.source.AnnotationPainter;
import org.eclipse.jface.text.source.ISourceViewer;
import org.eclipse.jface.text.source.IVerticalRuler;
import org.eclipse.jface.text.source.IVerticalRulerColumn;
import org.eclipse.jface.text.source.SourceViewer;
import org.eclipse.swt.SWT;
import org.eclipse.swt.custom.StyledText;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Display;
import org.eclipse.ui.editors.text.TextEditor;
import org.eclipse.ui.texteditor.DefaultMarkerAnnotationAccess;
import org.eclipse.ui.views.contentoutline.IContentOutlinePage;
import xy.ai.workbench.editor.mdast.nodes.Node;
import xy.ai.workbench.editor.outline.MarkdownOutlinePage;
import xy.ai.workbench.editor.spellcheck.SpellCheckReconciler;
import xy.ai.workbench.editor.spellcheck.SpellingAnnotation;
import java.nio.file.Path;
import org.eclipse.core.runtime.IPath;
import org.eclipse.ui.IEditorInput;
import org.eclipse.ui.IFileEditorInput;
import org.eclipse.ui.IURIEditorInput;
import xy.ai.workbench.editor.drag.IncludeDropSupport;
import xy.ai.workbench.editor.intern.OffsetRulerColumn;
import xy.ai.workbench.editor.intern.IdleMeasurement;
import org.eclipse.swt.widgets.Event;
import xy.ai.workbench.Activator;
import xy.ai.conscious.harness.PromptHandler;
import xy.ai.workbench.editor.intern.TokenFactorTracker;
import xy.ai.workbench.editor.mdast.MarkdownDocument;

public class AITextEditor extends TextEditor {
  private static final int LIMIT = 512 * 1024;
  private static final int WHEEL_SCROLL_LINES = 6;
  private boolean rulerVisible = true;
  private final EditorManager manager = new EditorManager();
  private final TokenFactorTracker tokenFactor = new TokenFactorTracker(this::absoluteFilePath, this::documentLength);
  private MarkdownOutlinePage outlinePage;

  public AITextEditor() {
    super();
    setSourceViewerConfiguration(new AISourceViewerConfiguration(manager, this::baseDirectory));
  }

  @Override
  protected ISourceViewer createSourceViewer(Composite parent, IVerticalRuler ruler, int styles) {
    ISourceViewer sourceViewer = super.createSourceViewer(parent, ruler, styles & ~(SWT.V_SCROLL | SWT.H_SCROLL));
    manager.addListener(new ManagerListener());
    manager.install(sourceViewer);
    new SpellCheckReconciler(sourceViewer, manager);
    return sourceViewer;
  }

  @Override
  public void createPartControl(Composite parent) {
    super.createPartControl(parent);
    installPainter(getSourceViewer());
    if (getSourceViewer().getTextWidget() != null)
      IdleMeasurement.disable(getSourceViewer().getTextWidget());
    IncludeDropSupport.install(getSourceViewer());
    if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
      widget.addCaretListener(evt -> handleCaretMoved(evt.caretOffset));
    if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
      widget.addListener(SWT.MouseWheel, evt -> handleMouseWheel(widget, evt));
    PromptHandler handler = Activator.getDefault().promptHandler;
    if (handler != null)
      handler.addAnswerObs(tokenFactor);
  }

  /**
   * Eigenes Mausrad-Scrolling, da ohne Scrollbars kein Standard-Handling erfolgt.
   * Pro Rastung werden {@link #WHEEL_SCROLL_LINES} Zeilen gescrollt.
   */
  private void handleMouseWheel(StyledText widget, Event evt) {
    if (evt.count == 0 || (evt.stateMask & (SWT.CTRL | SWT.SHIFT | SWT.ALT)) != 0)
      return;
    int delta = Integer.signum(evt.count) * WHEEL_SCROLL_LINES * widget.getLineHeight();
    widget.setTopPixel(widget.getTopPixel() - delta);
    evt.doit = false;
  }

  private void installPainter(ISourceViewer sourceViewer) {
    Display display = sourceViewer.getTextWidget().getDisplay();
    AnnotationPainter painter = new AnnotationPainter(sourceViewer, new DefaultMarkerAnnotationAccess());
    painter.addTextStyleStrategy(SpellingAnnotation.TYPE, new AnnotationPainter.UnderlineStrategy(SWT.UNDERLINE_SQUIGGLE));
    painter.addAnnotationType(SpellingAnnotation.TYPE, SpellingAnnotation.TYPE);
    painter.setAnnotationTypeColor(SpellingAnnotation.TYPE, display.getSystemColor(SWT.COLOR_RED));
    // addTextStyleStrategy works through ITextPresentationListener – register
    // explicitly,
    // because addPainter() alone does NOT do this registration.
    // addTextPresentationListener is only on the concrete SourceViewer class, not
    // on ISourceViewer.
    if (sourceViewer instanceof SourceViewer)
      ((SourceViewer) sourceViewer).addTextPresentationListener(painter);
    ((ITextViewerExtension2) sourceViewer).addPainter(painter);
  }

  @Override
  public void dispose() {
    PromptHandler handler = Activator.getDefault().promptHandler;
    if (handler != null)
      handler.removeAnswerObs(tokenFactor);
    manager.uninstall();
    super.dispose();
  }

  private void handleCaretMoved(int offset) {
    if (outlinePage != null) {
      var selection = getSourceViewer().getSelectedRange();
      if (selection.y == 0)
        Display.getDefault().asyncExec(() -> outlinePage.selectNodeForOffset(offset));
    }
  }

  @Override
  public <T> T getAdapter(Class<T> adapter) {
    if (IContentOutlinePage.class.equals(adapter)) {
      if (outlinePage == null)
        outlinePage = new MarkdownOutlinePage(this);
      return adapter.cast(outlinePage);
    }
    return super.getAdapter(adapter);
  }

  private void refreshOutline() {
    if (outlinePage != null)
      outlinePage.refresh();
  }

  public void selectAndRevealNode(Node node) {
    if (node == null)
      return;
    selectAndReveal(node.getOffset(), node.length());
  }

  @Override
  protected boolean getInitialWordWrapStatus() {
    return true;
  }

  public EditorManager getUpdateManager() {
    return manager;
  }

  private Path baseDirectory() {
    IEditorInput input = getEditorInput();
    if (input instanceof IFileEditorInput fileInput) {
      IPath location = fileInput.getFile().getLocation();
      return location == null ? null : location.removeLastSegments(1).toFile().toPath();
    }
    if (input instanceof IURIEditorInput uriInput && "file".equals(uriInput.getURI().getScheme()))
      return Path.of(uriInput.getURI()).getParent();
    return null;
  }

  private String absoluteFilePath() {
    IEditorInput input = getEditorInput();
    if (input instanceof IFileEditorInput fileInput) {
      IPath location = fileInput.getFile().getLocation();
      return location == null ? null : location.toFile().getAbsolutePath();
    }
    if (input instanceof IURIEditorInput uriInput && "file".equals(uriInput.getURI().getScheme()))
      return Path.of(uriInput.getURI()).toFile().getAbsolutePath();
    return null;
  }

  private int documentLength() {
    IDocument doc = manager.getDocument();
    return doc == null ? 0 : doc.getLength();
  }

  private class ManagerListener implements IManagerListener {
    private boolean tokenFactorSeeded;

    private void seedTokenFactor(IDocument doc) {
      if (tokenFactorSeeded || doc.getLength() == 0)
        return;
      MarkdownDocument ast = manager.getAst();
      if (ast == null)
    	  return;
      tokenFactorSeeded = true;
      tokenFactor.seed(ast.getRoot(), doc);
    }

    @Override
    public void onDocumentChanged(IDocument oldDocument, IDocument newDocument) {
      tokenFactorSeeded = false;
      if (newDocument == null)
        // clears the outline; onAstUpdated covers the non-null case
        refreshOutline();
    }

    @Override
    public void onAstUpdated(Node node) {
      IDocument doc = manager.getDocument();
      if (doc == null)
        return;
      seedTokenFactor(doc);
      updateRulerVisibility(doc);
      refreshOutline();
    }
  }

  private void updateRulerVisibility(IDocument document) {
    boolean shouldShow = document.getLength() <= LIMIT;
    if (shouldShow != rulerVisible) {
      rulerVisible = shouldShow;
      if (getSourceViewer() instanceof SourceViewer sv) {
        sv.showAnnotations(shouldShow);
        sv.showAnnotationsOverview(shouldShow);
      }
    }
  }

  @Override
  protected IVerticalRulerColumn createLineNumberRulerColumn() {
    OffsetRulerColumn ruler = new OffsetRulerColumn();
    ruler.setTokenFactor(tokenFactor::factor);
    fLineNumberRulerColumn = ruler;
    initializeLineNumberRulerColumn(fLineNumberRulerColumn);
    return fLineNumberRulerColumn;
  }
}
