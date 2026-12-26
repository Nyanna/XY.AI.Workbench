package xy.ai.workbench;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import org.eclipse.core.filesystem.EFS;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.NullProgressMonitor;
import org.eclipse.core.runtime.Path;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextSelection;
import org.eclipse.jface.viewers.ISelection;
import org.eclipse.ui.IWorkbenchPage;
import org.eclipse.ui.PartInitException;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.ide.IDE;
import org.eclipse.ui.texteditor.ITextEditor;
import org.osgi.framework.BundleContext;
import xy.ai.conscious.api.IExecutor;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.AdaptingConnector;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.core.OutputMode;
import xy.ai.conscious.harness.PromptArguments;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.IModelRequest;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.workbench.marker.MarkerRessourceScanner;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.IPath;
import org.eclipse.core.filebuffers.FileBuffers;
import org.eclipse.core.filebuffers.ITextFileBuffer;
import org.eclipse.core.filebuffers.ITextFileBufferManager;
import org.eclipse.core.filebuffers.LocationKind;

public class EditorInterface implements IEditorInterface {
  public static final String USER = IEditorInterface.USER;
  public static final String AGENT = IEditorInterface.AGENT;
  public static final String TEXT = IEditorInterface.TEXT;
  public static final String THINKING = IEditorInterface.THINKING;
  public static final String THINKING_META = IEditorInterface.THINKING_META;
  public static final String TOOLUSE = IEditorInterface.TOOLUSE;
  public static final String TOOLRESULT = IEditorInterface.TOOLRESULT;
  public static final String CONTROL_REQUEST = IEditorInterface.CONTROL_REQUEST;
  private final ConfigManager cfg;
  private final ActiveEditorListener editorListener;
  private final AdaptingConnector connector;
  private MarkerRessourceScanner markerScanner;

  public EditorInterface(ConfigManager cfg, ActiveEditorListener editorListener, AdaptingConnector connector) {
    this.cfg = cfg;
    this.editorListener = editorListener;
    this.connector = connector;
  }

  public void register(BundleContext context) throws Exception {
    if (markerScanner != null)
      dispose(context);
    markerScanner = new MarkerRessourceScanner(cfg, context);
  }

  public void dispose(BundleContext context) {
    if (markerScanner != null)
      markerScanner.dispose(context);
    markerScanner = null;
  }

  @Override
  public void insertTag(IExecutor exec, IModelRequest req, IProgress mon) {
    OutputMode outputMode = req.getPrompt().config.outputMode;
    exec.syncExec(() -> {
      PromptArguments arg = req.getPrompt().arg;
      ITextEditor resolved = markerScanner.findOpenEditor(arg != null ? arg.getEditor() : null, arg != null ? arg.absoluteFilePath : null);
      if (resolved == null && (arg == null || arg.absoluteFilePath == null))
        resolved = editorListener.getLastTextEditor();
      final ITextEditor textEditor = resolved;
      if (textEditor == null) {
        insertTagIntoFile(arg != null ? arg.absoluteFilePath : null, outputMode, generateTag(req));
        return;
      }
      IDocument doc = textEditor.getDocumentProvider().getDocument(textEditor.getEditorInput());
      ISelection selection = textEditor.getSelectionProvider().getSelection();
      ITextSelection tsel = selection instanceof ITextSelection ? (ITextSelection) selection : null;
      boolean follow = markerScanner.shouldAutoFollow(textEditor, doc);
      try {
        String tag = generateTag(req);
        switch(outputMode) {
          case Chat:
            String replace = String.format("\n%s\n%s\n%s\n", AGENT, tag, USER);
            doc.replace(doc.getLength(), 0, replace);
            if (follow)
              exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));
            break;
          case Append:
            doc.replace(doc.getLength(), 0, "\n" + tag);
            if (follow)
              exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));
            break;
          case Replace:
            if (tsel != null)
              doc.replace(tsel.getOffset(), tsel.getLength(), tag);
            break;
          case Cursor:
            if (tsel != null)
              doc.replace(tsel.getOffset(), 0, tag);
            break;
        }
        textEditor.doSave(new NullProgressMonitor());
      } catch (BadLocationException e) {
        LOG.info("Error adding text", e);
      }
    });
  }

  @Override
  public String createTargetFile(IExecutor exec, String originPath) {
    String[] created = new String[1];
    Exception[] failure = new Exception[1];
    exec.syncExec(() -> {
      try {
        created[0] = createTimestampedFile(originPath);
      } catch (CoreException | IOException | RuntimeException e) {
        failure[0] = e;
        return;
      }
      openFile(created[0]);
    });
    if (created[0] == null)
      throw new IllegalStateException("Unable to create the target file" + (originPath != null ? " next to " + originPath : ""), failure[0]);
    return created[0];
  }

  private void openFile(String path) {
    try {
      IWorkbenchPage page = PlatformUI.getWorkbench().getActiveWorkbenchWindow().getActivePage();
      IFile file = ResourcesPlugin.getWorkspace().getRoot().getFileForLocation(Path.fromOSString(path));
      if (file != null && file.isAccessible())
        IDE.openEditor(page, file);
      else
        IDE.openEditorOnFileStore(page, EFS.getLocalFileSystem().getStore(Paths.get(path).toUri()));
    } catch (PartInitException | RuntimeException e) {
      LOG.info("Error opening new editor file", e);
    }
  }

  private String createTimestampedFile(String originPath) throws CoreException, IOException {
    IContainer parent = resolveContainer(originPath);
    java.nio.file.Path dir = directoryOf(parent, originPath);
    if (dir == null)
      throw new IOException("No directory available for the new file");
    String stamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd.HHmmss"));
    java.nio.file.Path target = dir.resolve(stamp + ".md");
    for (int i = 1; Files.exists(target); i++) target = dir.resolve(stamp + "-" + i + ".md");
    if (parent != null && parent.isAccessible()) {
      IFile file = parent.getFile(new Path(target.getFileName().toString()));
      file.create(new ByteArrayInputStream(new byte[0]), true, null);
    } else {
      Files.createDirectories(dir);
      Files.createFile(target);
    }
    return target.toString();
  }

  private static java.nio.file.Path directoryOf(IContainer parent, String originPath) {
    if (parent != null && parent.getLocation() != null)
      return parent.getLocation().toFile().toPath();
    if (originPath != null)
      return Paths.get(originPath).toAbsolutePath().getParent();
    return null;
  }

  private IContainer resolveContainer(String originPath) {
    if (originPath == null)
      return editorListener.getLastContainer();
    IFile file = ResourcesPlugin.getWorkspace().getRoot().getFileForLocation(Path.fromOSString(originPath));
    return file != null ? file.getParent() : null;
  }

  private void insertTagIntoFile(String absoluteFilePath, OutputMode mode, String tag) {
    if (absoluteFilePath == null) {
      LOG.info("Error: no editor or file to insert prompt tag into");
      return;
    }
    String text;
    switch(mode) {
      case Chat:
        text = String.format("\n%s\n%s\n%s\n", AGENT, tag, USER);
        break;
      case Append:
        text = "\n" + tag;
        break;
      default:
        LOG.info("Error: output mode " + mode + " needs an open editor to insert the prompt tag");
        return;
    }
    IPath path = Path.fromOSString(absoluteFilePath);
    ITextFileBufferManager bm = FileBuffers.getTextFileBufferManager();
    try {
      bm.connect(path, LocationKind.LOCATION, null);
      try {
        ITextFileBuffer buffer = bm.getTextFileBuffer(path, LocationKind.LOCATION);
        IDocument doc = buffer.getDocument();
        doc.replace(doc.getLength(), 0, text);
        buffer.commit(null, true);
      } finally {
        bm.disconnect(path, LocationKind.LOCATION, null);
      }
    } catch (CoreException | BadLocationException e) {
      LOG.info("Error writing prompt tag to file", e);
    }
  }

  private String generateTag(IModelRequest req) {
    KeyPattern pattern = connector.getConnector(req).getSupportedKeyPattern();
    return IEditorInterface.getPromptTag(pattern.name(), req.getID());
  }

  @Override
  public void replaceTag(AIAnswer ans, IProgress mon) {
    OutputMode mode = ans.prompt != null ? ans.prompt.config.outputMode : null;
    if (ans.showStats && (OutputMode.Chat.equals(mode) || OutputMode.Append.equals(mode)))
      ans.answer = ans.print() + "\n" + ans.answer;
    if (!markerScanner.findAndReplaceMarkers(ans))
      LOG.info("Error: wasn't able to replace prompt marker with answer:\n" + ans.answer);
  }
}
