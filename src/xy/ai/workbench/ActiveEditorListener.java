package xy.ai.workbench;

import java.io.File;
import java.net.URI;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.function.Consumer;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.NullProgressMonitor;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.IRegion;
import org.eclipse.jface.text.ITextSelection;
import org.eclipse.jface.viewers.ISelection;
import org.eclipse.jface.viewers.ISelectionProvider;
import org.eclipse.ui.IEditorInput;
import org.eclipse.ui.IEditorPart;
import org.eclipse.ui.IFileEditorInput;
import org.eclipse.ui.IPartListener2;
import org.eclipse.ui.IURIEditorInput;
import org.eclipse.ui.IWorkbenchPage;
import org.eclipse.ui.IWorkbenchPart;
import org.eclipse.ui.IWorkbenchPartReference;
import org.eclipse.ui.IWorkbenchWindow;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.texteditor.IDocumentProvider;
import org.eclipse.ui.texteditor.ITextEditor;
import xy.ai.conscious.api.IActiveEditor;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.core.LOG;
import xy.ai.workbench.editor.AISessionEditor;
import xy.ai.workbench.editor.EditorChangeListener;
import xy.ai.workbench.view.PartListener2Adapter;
import java.io.IOException;
import java.nio.file.Files;
import org.eclipse.ui.IEditorReference;
import xy.ai.workbench.editor.intern.LineBounds;

public class ActiveEditorListener extends PartListener2Adapter implements IPartListener2, IActiveEditor {
  private final EditorChangeListener editorListener = new EditorChangeListener();
  private boolean initialized;

  public void addInputObserver(Consumer<InputMode> obs) {
    checkInitBindings();
    editorListener.addInputObserver(obs);
  }

  public void addTextEditorObserver(Consumer<ITextEditor> obs) {
    checkInitBindings();
    editorListener.addTextEditorObserver(obs);
  }

  public void removeTextEditorObserver(Consumer<ITextEditor> obs) {
    editorListener.removeTextEditorObserver(obs);
  }

  private void checkInitBindings() {
    if (initialized)
      return;
    try {
      IWorkbenchWindow window = PlatformUI.getWorkbench().getActiveWorkbenchWindow();
      IWorkbenchPage activePage = window != null ? window.getActivePage() : null;
      if (activePage != null)
        activePage.addPartListener(this);
      initialized = true;
    } catch (Exception e) {
      // ignore when workbench not ready yet
    }
  }

  @Override
  public ITextEditor getLastTextEditor() {
    checkInitBindings();
    return editorListener.getLastTextEditor();
  }

  private IEditorInput getLastEditorInput() {
    ITextEditor edit = getLastTextEditor();
    return edit != null ? edit.getEditorInput() : null;
  }

  private ITextSelection getLastEditorSelection() {
    ITextEditor edit = getLastTextEditor();
    ISelectionProvider selPrv = edit != null ? edit.getSelectionProvider() : null;
    ISelection sel = selPrv != null ? selPrv.getSelection() : null;
    return sel instanceof ITextSelection ? (ITextSelection) sel : null;
  }

  public IFile getLastEditorFile() {
    IEditorInput input = getLastEditorInput();
    if (input == null)
      return null;
    if (input instanceof IFileEditorInput)
      return ((IFileEditorInput) input).getFile();
    else if (input instanceof IURIEditorInput) {
      URI uri = ((IURIEditorInput) input).getURI();
      String fileName = new org.eclipse.core.runtime.Path(uri.getPath()).lastSegment();
      IFile file = ResourcesPlugin.getWorkspace().getRoot().getProject("ExternalFiles").getFile(fileName);
      if (!file.exists())
        try {
          file.createLink(uri, IResource.ALLOW_MISSING_LOCAL, new NullProgressMonitor());
        } catch (CoreException e) {
          //throw new IllegalStateException("Could not link external file", e);
          LOG.info("Could not link external file: " + e.getMessage());
          return null;
        }
      return file;
    }
    return null;
  }

  public IContainer getLastContainer() {
    IFile file = getLastEditorFile();
    return file != null ? file.getParent() : ResourcesPlugin.getWorkspace().getRoot();
  }

  @Override
  public Selection getSelection() {
    ITextSelection tsel = getLastEditorSelection();
    if (tsel != null && !tsel.isEmpty() && tsel.getLength() > 1)
      return new Selection(tsel.getText().split("\n"), null);
    if (tsel != null) {
      IDocument doc = getLastTextEditor().getDocumentProvider().getDocument(getLastTextEditor().getEditorInput());
      try {
        IRegion lineInfo = LineBounds.of(doc, tsel.getOffset() + tsel.getLength());
        return new Selection(doc.get(lineInfo.getOffset(), lineInfo.getLength()).split("\n"), null);
      } catch (BadLocationException e1) {
        // ignored
      }
    }
    return null;
  }

  @Override
  public String resolveAbsoluteFilePath() {
    IFile file = getLastEditorFile();
    if (file != null)
      return file.getLocation().toFile().getAbsolutePath();
    IEditorInput input = getLastEditorInput();
    if (input instanceof IURIEditorInput)
      return new File(((IURIEditorInput) input).getURI()).getAbsolutePath();
    return null;
  }

  @Override
  public Path resolveProjectPath() {
    IFile file = getLastEditorFile();
    return file != null ? Paths.get(file.getProject().getLocation().toOSString()) : null;
  }

  @Override
  public Selection getFileContent() {
    ITextEditor textEditor = getLastTextEditor();
    IDocumentProvider provider;
    IDocument doc;
    String content;
    if (textEditor != null && (provider = textEditor.getDocumentProvider()) != null && (doc = provider.getDocument(textEditor.getEditorInput())) != null && (content = doc.get()) != null) {
      ISelectionProvider prv = textEditor.getSelectionProvider();
      ISelection sel = prv != null ? prv.getSelection() : null;
      ITextSelection tsel = sel instanceof ITextSelection ? (ITextSelection) sel : null;
      return new Selection(content.split("\n"), tsel != null ? tsel.getEndLine() : null);
    }
    return null;
  }

  @Override
  public Selection getFileContent(String absoluteFilePath) {
    if (absoluteFilePath == null)
      return null;
    String[] open = new String[1];
    PlatformUI.getWorkbench().getDisplay().syncExec(() -> open[0] = openEditorContent(absoluteFilePath));
    String content = open[0];
    if (content == null)
      try {
        content = Files.readString(Paths.get(absoluteFilePath));
      } catch (IOException | RuntimeException e) {
        LOG.info("Could not read file: " + e.getMessage());
        return null;
      }
    return new Selection(content.split("\n"), null);
  }

  private String openEditorContent(String absoluteFilePath) {
    Path target = Paths.get(absoluteFilePath).toAbsolutePath().normalize();
    for (IWorkbenchWindow window : PlatformUI.getWorkbench().getWorkbenchWindows()) for (IWorkbenchPage page : window.getPages()) for (IEditorReference ref : page.getEditorReferences()) {
      IEditorPart part = ref.getEditor(false);
      if (!(part instanceof ITextEditor editor) || !target.equals(pathOf(editor.getEditorInput())))
        continue;
      IDocumentProvider provider = editor.getDocumentProvider();
      IDocument doc = provider != null ? provider.getDocument(editor.getEditorInput()) : null;
      if (doc != null)
        return doc.get();
    }
    return null;
  }

  private static Path pathOf(IEditorInput input) {
    try {
      if (input instanceof IFileEditorInput fileInput && fileInput.getFile().getLocation() != null)
        return fileInput.getFile().getLocation().toFile().toPath().toAbsolutePath().normalize();
      if (input instanceof IURIEditorInput uriInput)
        return new File(uriInput.getURI()).toPath().toAbsolutePath().normalize();
    } catch (IllegalArgumentException e) {
      // non-file URI
    }
    return null;
  }

  @Override
  public void partActivated(IWorkbenchPartReference partRef) {
    IEditorPart editor = null;
    IWorkbenchPart part = partRef.getPart(false);
    if (part instanceof AISessionEditor)
      editor = ((AISessionEditor) part).getEditor();
    else if (part instanceof IEditorPart)
      editor = (IEditorPart) part;
    editorListener.editorChanged(editor instanceof ITextEditor ? (ITextEditor) editor : null);
  }
}
