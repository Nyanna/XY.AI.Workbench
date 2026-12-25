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

import xy.ai.workbench.editor.actions.MarkdownTables;
import xy.ai.workbench.editor.drag.IncludeDropSupport;
import xy.ai.workbench.editor.intern.OffsetRulerColumn;
import xy.ai.workbench.editor.intern.IdleMeasurement;
import org.eclipse.swt.widgets.Event;
import xy.ai.workbench.Activator;
import xy.ai.conscious.harness.PromptHandler;
import xy.ai.workbench.editor.intern.TokenFactorTracker;
import xy.ai.workbench.editor.mdast.MarkdownDocument;
import org.eclipse.jface.text.IPainter;
import java.util.function.BiFunction;
import org.eclipse.jface.action.Action;
import org.eclipse.jface.action.IMenuManager;
import org.eclipse.jface.action.MenuManager;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.ITextSelection;
import org.eclipse.jface.text.TextUtilities;
import org.eclipse.ui.texteditor.ITextEditorActionConstants;

public class AITextEditor extends TextEditor {
  private static final int RULER_MAX_FILESIZE = 512 * 1024;
  private static final int WHEEL_SCROLL_LINES = 6;
  private boolean overviewRulerVisible = true;
  private final EditorManager manager = new EditorManager();
  private TokenFactorTracker tokenFactor;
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
    // The viewer is now configured and its annotation painter is ready. Don't
    // rely on a later edit to kick off the first viewport check.
    manager.highlighting().astReady();
    if (getSourceViewer().getTextWidget() != null)
      IdleMeasurement.disable(getSourceViewer().getTextWidget());
    IncludeDropSupport.install(getSourceViewer());
    if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
      widget.addCaretListener(evt -> handleCaretMoved(evt.caretOffset));
    if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
      widget.addListener(SWT.MouseWheel, evt -> handleMouseWheel(widget, evt));
    PromptHandler handler = Activator.getDefault().promptHandler;
    if (handler != null)
      handler.addAnswerObs(tokenFactor());
  }

  private void handleMouseWheel(StyledText widget, Event evt) {
    if (evt.count == 0 || (evt.stateMask & (SWT.CTRL | SWT.SHIFT | SWT.ALT)) != 0)
      return;
    int delta = Integer.signum(evt.count) * WHEEL_SCROLL_LINES * widget.getLineHeight();
    widget.setTopPixel(widget.getTopPixel() - delta);
    // Our custom wheel handler scrolls without a scrollbar selection event.
    manager.highlighting().viewportChanged();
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
    // Opening or scrolling a document does not necessarily trigger a text or
    // selection event that activates the painter through the paint manager.
    painter.paint(IPainter.CONFIGURATION);
  }

  @Override
  public void dispose() {
    if (tokenFactor != null) {
      PromptHandler handler = Activator.getDefault().promptHandler;
      if (handler != null)
        handler.removeAnswerObs(tokenFactor);
    }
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

  /**
   * Created on first use: the ruler column and the first document input are set up before createPartControl returns.
   */
  private TokenFactorTracker tokenFactor() {
    if (tokenFactor == null)
      tokenFactor = new TokenFactorTracker(absoluteFilePath());
    return tokenFactor;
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

  @Override
  protected void editorContextMenuAboutToShow(IMenuManager menu) {
    super.editorContextMenuAboutToShow(menu);
    boolean enabled = isEditable() && MarkdownTables.containsTable(selectedText());
    MenuManager markdown = new MenuManager("Markdown", "xy.ai.workbench.editor.markdown");
    markdown.add(tableAction("Format Table", enabled, MarkdownTables::format));
    markdown.add(tableAction("Table to list", enabled, MarkdownTables::toList));
    menu.appendToGroup(ITextEditorActionConstants.GROUP_EDIT, markdown);
  }

  private String selectedText() {
    ISourceViewer viewer = getSourceViewer();
    if (viewer != null && viewer.getSelectionProvider().getSelection() instanceof ITextSelection selection)
      return selection.getText();
    return "";
  }

  private Action tableAction(String label, boolean enabled, BiFunction<String, String, String> transform) {
    Action action = new Action(label) {

      @Override
      public void run() {
        replaceSelection(transform);
      }
    };
    action.setEnabled(enabled);
    return action;
  }

  private void replaceSelection(BiFunction<String, String, String> transform) {
    ISourceViewer viewer = getSourceViewer();
    IDocument document = viewer == null ? null : viewer.getDocument();
    if (document == null || !(viewer.getSelectionProvider().getSelection() instanceof ITextSelection selection))
      return;
    String result = transform.apply(selection.getText(), TextUtilities.getDefaultLineDelimiter(document));
    try {
      document.replace(selection.getOffset(), selection.getLength(), result);
    } catch (BadLocationException e) {
      return;
    }
    viewer.setSelectedRange(selection.getOffset(), result.length());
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

  private class ManagerListener implements IManagerListener {

    @Override
    public void onDocumentChanged(IDocument oldDocument, IDocument newDocument) {
      MarkdownDocument ast = manager.getAst();
      if (ast != null)
        tokenFactor().seed(ast.getRoot(), newDocument);
      if (newDocument == null)
        refreshOutline();
    }

    @Override
    public void onAstUpdated(Node node) {
      IDocument doc = manager.getDocument();
      if (doc == null)
        return;
      updateOverviewRulerVisibility(doc);
      refreshOutline();
    }
  }

  private void updateOverviewRulerVisibility(IDocument document) {
    boolean shouldShow = document != null && document.getLength() <= RULER_MAX_FILESIZE;
    if (shouldShow != overviewRulerVisible) {
      overviewRulerVisible = shouldShow;
      if (getSourceViewer() instanceof SourceViewer sv)
        sv.showAnnotationsOverview(shouldShow);
    }
  }

  @Override
  protected IVerticalRulerColumn createLineNumberRulerColumn() {
    OffsetRulerColumn ruler = new OffsetRulerColumn(tokenFactor());
    fLineNumberRulerColumn = ruler;
    initializeLineNumberRulerColumn(fLineNumberRulerColumn);
    return fLineNumberRulerColumn;
  }
}
