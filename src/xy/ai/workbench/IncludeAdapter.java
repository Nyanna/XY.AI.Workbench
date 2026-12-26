package xy.ai.workbench;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.stream.Collectors;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.Document;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.viewers.ISelection;
import org.eclipse.jface.viewers.TreeSelection;
import org.eclipse.search.ui.ISearchQuery;
import org.eclipse.search.ui.ISearchResult;
import org.eclipse.search.ui.ISearchResultListener;
import org.eclipse.search.ui.NewSearchUI;
import org.eclipse.search.ui.SearchResultEvent;
import org.eclipse.search.ui.text.AbstractTextSearchResult;
import org.eclipse.ui.ISelectionListener;
import org.eclipse.ui.IWorkbenchPage;
import org.eclipse.ui.IWorkbenchPart;
import org.eclipse.ui.IWorkbenchWindow;
import org.eclipse.ui.PlatformUI;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.harness.IIncludeAdapter;
import xy.ai.workbench.eclipse.AbstractQueryListener;
import java.io.EOFException;
import java.nio.charset.Charset;
import org.eclipse.jface.text.ITextSelection;
import org.eclipse.jface.viewers.ISelectionProvider;
import org.eclipse.ui.texteditor.IDocumentProvider;
import org.eclipse.ui.texteditor.ITextEditor;

public class IncludeAdapter implements IIncludeAdapter {
  public static final String CONTEXT_PROMPT_TXT = "context.prompt.txt";
  private ActiveEditorListener editorListener;
  private List<IFile> selectedFiles = List.of();
  private List<IContainer> selectedContainers = List.of();
  private ISelectionListenerImplementation selectionListener = new ISelectionListenerImplementation();
  private SearchResultListener searchListener = new SearchResultListener();
  private ISearchResult result = null;

  public IncludeAdapter(ActiveEditorListener editorListener) {
    this.editorListener = editorListener;
  }

  @Override
  public String contextPrompt(String dir) {
    IContainer container = resolveContainer(dir);
    IResource promptResource = container == null ? null : container.findMember(CONTEXT_PROMPT_TXT);
    if (!(promptResource instanceof IFile))
      return null;
    try (InputStream is = ((IFile) promptResource).getContents()) {
      return new String(is.readAllBytes(), StandardCharsets.UTF_8);
    } catch (IOException | CoreException e) {
      throw new IllegalStateException(e);
    }
  }

  @Override
  public List<Entry> files(String arg) {
    if ("selected".equals(arg))
      return toEntries(selectedFiles);
    IContainer container = resolveContainer(arg);
    if (container == null)
      return List.of();
    return toEntries(containerFiles(container));
  }

  @Override
  public List<Entry> selectedDirectories() {
    List<Entry> entries = new ArrayList<>();
    for (IContainer container : selectedContainers) entries.addAll(toEntries(containerFiles(container)));
    return entries;
  }

  @Override
  public String file(String path) {
    IFile file = resolveFile(path);
    if (file == null)
      return null;
    try {
      return file.readString();
    } catch (CoreException e) {
      LOG.error("Error on reading " + path, e);
      return null;
    }
  }

  @Override
  public String file(String path, long start, int length) {
    IFile file = resolveFile(path);
    if (file == null)
      return null;
    try (InputStream is = file.getContents()) {
      try {
        is.skipNBytes(start);
      } catch (EOFException e) {
        return "";
      }
      return new String(is.readNBytes(length), Charset.forName(file.getCharset()));
    } catch (IOException | CoreException e) {
      LOG.error("Error on reading " + path, e);
      return null;
    }
  }

  @Override
  public List<Entry> searchFiles() {
    return toEntries(searchResultFiles());
  }

  @Override
  public List<Match> searchMatches() {
    List<Match> matches = new ArrayList<>();
    if (!(result instanceof AbstractTextSearchResult))
      return matches;
    AbstractTextSearchResult textRes = (AbstractTextSearchResult) result;
    for (IFile file : searchResultFiles()) for (org.eclipse.search.ui.text.Match m : textRes.getMatches(file)) try {
      matches.add(toSearchMatch(m));
    } catch (BadLocationException | CoreException e) {
      LOG.error("Exception", e);
    }
    return matches;
  }

  @Override
  public EditorState activeEditor() {
    EditorState[] result = new EditorState[1];
    PlatformUI.getWorkbench().getDisplay().syncExec(() -> result[0] = readActiveEditor());
    return result[0];
  }

  private EditorState readActiveEditor() {
    ITextEditor editor = editorListener.getLastTextEditor();
    IDocumentProvider provider = editor != null ? editor.getDocumentProvider() : null;
    IDocument doc = provider != null ? provider.getDocument(editor.getEditorInput()) : null;
    if (doc == null)
      return null;
    ISelectionProvider selectionProvider = editor.getSelectionProvider();
    ISelection selection = selectionProvider != null ? selectionProvider.getSelection() : null;
    int offset = 0;
    int length = 0;
    if (selection instanceof ITextSelection textSelection) {
      offset = textSelection.getOffset();
      length = textSelection.getLength();
    }
    return new EditorState(editorListener.resolveAbsoluteFilePath(), doc.get(), offset, length);
  }

  public void initializeBindings() {
    NewSearchUI.addQueryListener(searchListener);
    IWorkbenchWindow window = PlatformUI.getWorkbench().getActiveWorkbenchWindow();
    IWorkbenchPage activePage = window != null ? window.getActivePage() : null;
    if (activePage != null)
      activePage.addSelectionListener("org.eclipse.ui.navigator.ProjectExplorer", selectionListener);
  }

  private class ISelectionListenerImplementation implements ISelectionListener {

    @Override
    public void selectionChanged(IWorkbenchPart part, ISelection selection) {
      if (selection instanceof TreeSelection) {
        TreeSelection tree = (TreeSelection) selection;
        selectedFiles = tree.stream().filter(o -> o instanceof IFile).map(obj -> (IFile) obj).collect(Collectors.toList());
        selectedContainers = tree.stream().filter(o -> o instanceof IContainer).map(obj -> (IContainer) obj).collect(Collectors.toList());
      }
    }
  }

  private class SearchResultListener extends AbstractQueryListener implements ISearchResultListener {

    @Override
    public void searchResultChanged(SearchResultEvent e) {
      result = e.getSearchResult();
      // LOG.info("Searchresult changed: " + result.getLabel());
    }

    @Override
    public void queryAdded(ISearchQuery query) {
      query.getSearchResult().addListener(this);
    }
  }

  private List<IFile> searchResultFiles() {
    if (!(result instanceof AbstractTextSearchResult))
      return List.of();
    AbstractTextSearchResult textRes = (AbstractTextSearchResult) result;
    return Arrays.stream(textRes.getElements()).filter(e -> e instanceof IFile).map(e -> (IFile) e).collect(Collectors.toList());
  }

  private List<IFile> containerFiles(IContainer container) {
    try {
      return Arrays.stream(container.members()).filter(m -> m instanceof IFile).map(m -> (IFile) m).collect(Collectors.toList());
    } catch (CoreException e) {
      LOG.error(e.getMessage(), e);
      return List.of();
    }
  }

  private List<Entry> toEntries(List<IFile> files) {
    List<Entry> entries = new ArrayList<>();
    for (IFile file : files) try {
      entries.add(new Entry(file.getFullPath().toString(), file.readString()));
    } catch (CoreException e) {
      LOG.error("Error on reading " + file.getName(), e);
    }
    return entries;
  }

  /**
   * Resolves {@code pathText} - absolute filesystem path or path relative to the
   * active editor's folder.
   */
  private IContainer resolveContainer(String pathText) {
    if (pathText == null || pathText.isBlank())
      return editorListener.getLastContainer();
    Path p = Paths.get(pathText);
    if (p.isAbsolute()) {
      IContainer[] found = ResourcesPlugin.getWorkspace().getRoot().findContainersForLocationURI(p.toUri());
      return found.length > 0 ? found[0] : null;
    }
    IContainer base = editorListener.getLastContainer();
    IResource member = base == null ? null : base.findMember(pathText);
    return member instanceof IContainer ? (IContainer) member : null;
  }

  private IFile resolveFile(String pathText) {
    Path p = Paths.get(pathText);
    if (p.isAbsolute()) {
      IFile[] found = ResourcesPlugin.getWorkspace().getRoot().findFilesForLocationURI(p.toUri());
      return found.length > 0 ? found[0] : null;
    }
    IContainer base = editorListener.getLastContainer();
    IResource member = base == null ? null : base.findMember(pathText);
    return member instanceof IFile ? (IFile) member : null;
  }

  private Match toSearchMatch(org.eclipse.search.ui.text.Match match) throws BadLocationException, CoreException {
    IFile file = (IFile) match.getElement();
    String fileContent = file.readString();
    IDocument doc = new Document(fileContent);
    int lineNumber = doc.getLineOfOffset(match.getOffset());
    int lineOffset = doc.getLineOffset(lineNumber);
    int lineLength = doc.getLineLength(lineNumber);
    return new IncludeAdapter.Match(file.getFullPath().toString(), lineNumber + 1, doc.get(lineOffset, lineLength));
  }
}
