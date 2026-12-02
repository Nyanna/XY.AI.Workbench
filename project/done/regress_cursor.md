In den beiden Klassen hat sich mit den letzten Änderungen ein Fehler eingeschlichen. Wenn ich nun in der letzten Zeile tippe, wird der Cursor nach jedem Zeichen ans Ende gesetzt.
`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java`
`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java`

Zusätzlich soll für den Follow Modus reichen, wenn eine Selektion in der letzten Zeile endet. Das ist aktuell nicht der Fall.

[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=34a55c87-7752-459f-b495-f11e80e67834, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 330d-1-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
  reason: Struktur beider Klassen verschaffen
```
/answer 330d-1-0 allow
Control Request:
```yaml
id: 330d-2-1
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: EnIoex|zidzZW
          excert: import java.io.BufferedReader;
        - id: RgSv9x|9C3gUk
          excert: import org.eclipse.jface.text.BadLocationException;
        - id: wRD3M9|xFNZQY
          excert: import xy.ai.conscious.model.AIAnswer;
        - id: MarkerRessourceScanner
          excert: "public class MarkerRessourceScanner implements IResourceChangeListener, IResour…"
          children:
          - id: MarkerRessourceScanner.1KGB34|BKcKaJ
            excert: private static final String MARKER_ID = "xy.ai.workbench.promptmarker";
          - id: MarkerRessourceScanner.MarkerRessourceScanner
            excert: "public MarkerRessourceScanner(ConfigManager cfg, BundleContext context)"
          - id: MarkerRessourceScanner.dispose
            excert: public void dispose(BundleContext context)
          - id: MarkerRessourceScanner.visit
            excert: public boolean visit(IResourceDelta delta) throws CoreException
          - id: MarkerRessourceScanner.rescannFile
            excert: private void rescannFile(IFile file)
          - id: MarkerRessourceScanner.resourceChanged
            excert: public void resourceChanged(IResourceChangeEvent event)
          - id: MarkerRessourceScanner.findAndReplaceMarkers
            excert: public boolean findAndReplaceMarkers(AIAnswer ans)
            docstring: '@param ans'
          - id: MarkerRessourceScanner.replaceMarker
            excert: "private boolean replaceMarker(AIAnswer ans, IMarker marker)"
          - id: MarkerRessourceScanner.resolveTagRange
            excert: "private int[] resolveTagRange(IDocument doc, String requestId, int off, int len)"
            docstring: Verifies that the given offset/length still points at the tag belonging to
          - id: MarkerRessourceScanner.findTagInDocument
            excert: "private int[] findTagInDocument(IDocument doc, String requestId)"
            docstring: Scans the full doc content for the tag belonging to the given request id.
          - id: MarkerRessourceScanner.tryReplaceInEditor
            excert: "private boolean tryReplaceInEditor(AIAnswer ans, ITextEditor editor)"
            docstring: "Fallback used when the marker based replacement failed, e.g. because the"
          - id: MarkerRessourceScanner.replaceInDocument
            excert: "private boolean replaceInDocument(AIAnswer ans, ITextEditor editor, IDocument d…"
          - id: MarkerRessourceScanner.findAndReplaceInOpenEditors
            excert: private boolean findAndReplaceInOpenEditors(AIAnswer ans)
          - id: MarkerRessourceScanner.findOpenEditorFor
            excert: private ITextEditor findOpenEditorFor(IFile file)
          - id: MarkerRessourceScanner.isAutoFollowModeEnabled
            excert: private boolean isAutoFollowModeEnabled()
          - id: MarkerRessourceScanner.shouldAutoFollow
            excert: "public boolean shouldAutoFollow(ITextEditor editor, IDocument doc)"
          - id: MarkerRessourceScanner.AutoFollowState
            excert: "/**  * Holds, per doc, the auto-follow {"
            docstring: "Holds, per doc, the auto-follow {@link IDocumentListener} together with the"
            children:
            - id: MarkerRessourceScanner.AutoFollowState.hrG5hD|T7P2Br
              excert: final ITextEditor editor;
            - id: MarkerRessourceScanner.AutoFollowState.AutoFollowState
              excert: "AutoFollowState(ITextEditor editor, IDocumentListener listener)"
          - id: MarkerRessourceScanner.QY71kA|WDmgDC
            excert: "private final Map<IDocument, AutoFollowState> autoFollowListeners = new HashMap…"
          - id: MarkerRessourceScanner.moveCursorToLastLineStart
            excert: "private void moveCursorToLastLineStart(ITextEditor editor, IDocument doc)"
            docstring: "Moves the cursor to the end of the doc (start of the last line, i.e. an empty"
          - id: MarkerRessourceScanner.ensureAutoFollowListener
            excert: "private void ensureAutoFollowListener(ITextEditor editor, IDocument doc)"
          - id: MarkerRessourceScanner.ensurePartCloseCleanupRegistered
            excert: private void ensurePartCloseCleanupRegistered()
          - id: MarkerRessourceScanner.unwrapTextEditor
            excert: private ITextEditor unwrapTextEditor(IWorkbenchPart part)
          - id: MarkerRessourceScanner.removeAutoFollowListenerFor
            excert: private void removeAutoFollowListenerFor(ITextEditor editor)
          - id: MarkerRessourceScanner.tryMoveCursorToLastLineStart
            excert: "private boolean tryMoveCursorToLastLineStart(ITextEditor editor, IDocument doc)"
            docstring: Attempts to place the cursor at the end of the doc and verifies that the
          - id: MarkerRessourceScanner.getOpenTextEditors
            excert: private java.util.List<ITextEditor> getOpenTextEditors()
          - id: MarkerRessourceScanner.findOpenEditor
            excert: "public ITextEditor findOpenEditor(Object hint, String absoluteFilePath)"
            docstring: "Resolves the editor a prompt was started in: the hint if it is still open,"
          - id: MarkerRessourceScanner.locationOf
            excert: private static java.nio.file.Path locationOf(IEditorInput input)
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
        nodes:
        - id: 1beUBs|3Q9CR6
          excert: import java.io.ByteArrayInputStream;
        - id: Tj0IwM|Bbl3aa
          excert: import xy.ai.conscious.core.ConfigManager;
        - id: EditorInterface
          excert: "public class EditorInterface implements IEditorInterface {"
          children:
          - id: EditorInterface.fZITGq|vDMTwT
            excert: public static final String USER = IEditorInterface.USER;
          - id: EditorInterface.EditorInterface
            excert: "public EditorInterface(ConfigManager cfg, ActiveEditorListener editorListener, …"
          - id: EditorInterface.register
            excert: public void register(BundleContext context) throws Exception
          - id: EditorInterface.dispose
            excert: public void dispose(BundleContext context)
          - id: EditorInterface.insertTag
            excert: "public void insertTag(IExecutor exec, IModelRequest req, IProgress mon)"
          - id: EditorInterface.resolveContainer
            excert: private IContainer resolveContainer(PromptArguments arg)
          - id: EditorInterface.insertTagIntoFile
            excert: "private void insertTagIntoFile(String absoluteFilePath, OutputMode mode, String…"
          - id: EditorInterface.generateTag
            excert: private String generateTag(IModelRequest req)
          - id: EditorInterface.replaceTag
            excert: "public void replaceTag(AIAnswer ans, IProgress mon)"
```
/answer 330d-2-1 allow
Control Request:
```yaml
id: 330d-3-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    ids:
    - MarkerRessourceScanner.isAutoFollowModeEnabled
    - MarkerRessourceScanner.shouldAutoFollow
    - MarkerRessourceScanner.AutoFollowState
    - MarkerRessourceScanner.moveCursorToLastLineStart
    - MarkerRessourceScanner.ensureAutoFollowListener
    - MarkerRessourceScanner.removeAutoFollowListenerFor
    - MarkerRessourceScanner.tryMoveCursorToLastLineStart
    - MarkerRessourceScanner.replaceInDocument
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    ids:
    - EditorInterface.insertTagIntoFile
    - EditorInterface.replaceTag
  reason: Relevante Methoden lesen
```
/answer 330d-3-0 allow
Control Request:
```yaml
id: 330d-4-3
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: MarkerRessourceScanner.isAutoFollowModeEnabled
          type: MethodDeclaration
          code: |2
              private boolean isAutoFollowModeEnabled() {
                OutputMode mode = cfg.getOuputMode();
                return mode == OutputMode.Append || mode == OutputMode.Chat;
              }
        - id: MarkerRessourceScanner.shouldAutoFollow
          type: MethodDeclaration
          code: |2
              public boolean shouldAutoFollow(ITextEditor editor, IDocument doc) {
                if (editor == null)
                  return false;
                ISelection selection = editor.getSelectionProvider().getSelection();
                if (!(selection instanceof ITextSelection))
                  return false;
                ITextSelection tsel = (ITextSelection) selection;
                try {
                  int lastLine = doc.getLineOfOffset(doc.getLength());
                  return doc.getLineOfOffset(tsel.getOffset()) == lastLine && doc.getLineOfOffset(tsel.getOffset() + tsel.getLength()) == lastLine;
                } catch (BadLocationException e) {
                  return false;
                }
              }
        - id: MarkerRessourceScanner.AutoFollowState
          type: ClassOrInterfaceDeclaration
          excert: "/**  * Holds, per doc, the auto-follow {"
          docstring: "Holds, per doc, the auto-follow {@link IDocumentListener} together with the"
          children:
          - id: MarkerRessourceScanner.AutoFollowState.hrG5hD|T7P2Br
            type: StatementGroup
            code: |2
                  final ITextEditor editor;
                  final IDocumentListener listener;
          - id: MarkerRessourceScanner.AutoFollowState.AutoFollowState
            type: ConstructorDeclaration
            code: |2
                  AutoFollowState(ITextEditor editor, IDocumentListener listener) {
                    this.editor = editor;
                    this.listener = listener;
                  }
        - id: MarkerRessourceScanner.moveCursorToLastLineStart
          type: MethodDeclaration
          code: |2
              private void moveCursorToLastLineStart(ITextEditor editor, IDocument doc) {
                tryMoveCursorToLastLineStart(editor, doc);
                ensureAutoFollowListener(editor, doc);
              }
        - id: MarkerRessourceScanner.ensureAutoFollowListener
          type: MethodDeclaration
          code: |2
              private void ensureAutoFollowListener(ITextEditor editor, IDocument doc) {
                if (autoFollowListeners.containsKey(doc))
                  return;
                IDocumentListener listener = new IDocumentListener() {

                  @Override
                  public void documentAboutToBeChanged(DocumentEvent event) {
                    // nothing to do
                  }

                  @Override
                  public void documentChanged(DocumentEvent event) {
                    // Self-gating: only follow while the condition still holds.
                    if (isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc))
                      tryMoveCursorToLastLineStart(editor, doc);
                  }
                };
                doc.addDocumentListener(listener);
                autoFollowListeners.put(doc, new AutoFollowState(editor, listener));
                ensurePartCloseCleanupRegistered();
              }
        - id: MarkerRessourceScanner.removeAutoFollowListenerFor
          type: MethodDeclaration
          code: |2
              private void removeAutoFollowListenerFor(ITextEditor editor) {
                autoFollowListeners.entrySet().removeIf(e -> {
                  if (e.getValue().editor != editor)
                    return false;
                  e.getKey().removeDocumentListener(e.getValue().listener);
                  return true;
                });
              }
        - id: MarkerRessourceScanner.tryMoveCursorToLastLineStart
          type: MethodDeclaration
          code: |2
              private boolean tryMoveCursorToLastLineStart(ITextEditor editor, IDocument doc) {
                try {
                  int targetOffset = doc.getLength();
                  editor.selectAndReveal(0, 0);
                  editor.selectAndReveal(targetOffset, 0);
                  ISelection selection = editor.getSelectionProvider().getSelection();
                  if (!(selection instanceof ITextSelection))
                    return false;
                  ITextSelection tsel = (ITextSelection) selection;
                  return tsel.getOffset() == targetOffset && tsel.getLength() == 0;
                } catch (Exception e) {
                  LOG.error(e.getMessage(), e);
                  return false;
                }
              }
        - id: MarkerRessourceScanner.replaceInDocument
          type: MethodDeclaration
          code: |2
              private boolean replaceInDocument(AIAnswer ans, ITextEditor editor, IDocument doc) {
                int[] range = findTagInDocument(doc, ans.id);
                if (range == null)
                  return false;
                try {
                  boolean autoFollow = isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc);
                  doc.replace(range[0], range[1], ans.answer);
                  if (autoFollow)
                    moveCursorToLastLineStart(editor, doc);
                  return true;
                } catch (BadLocationException e) {
                  LOG.error(e.getMessage(), e);
                  return false;
                }
              }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
        nodes:
        - id: EditorInterface.insertTagIntoFile
          type: MethodDeclaration
          code: |2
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
        - id: EditorInterface.replaceTag
          type: MethodDeclaration
          code: |2
              @Override
              public void replaceTag(AIAnswer ans, IProgress mon) {
                OutputMode mode = ans.prompt != null ? ans.prompt.config.outputMode : null;
                if (ans.showStats && (OutputMode.Chat.equals(mode) || OutputMode.Append.equals(mode)))
                  ans.answer = ans.print() + "\n" + ans.answer;
                if (!markerScanner.findAndReplaceMarkers(ans))
                  LOG.info("Error: wasn't able to replace prompt marker with answer:\n" + ans.answer);
              }
```
/answer 330d-4-3 allow
ReasoningToken: 1459
Control Request:
```yaml
id: 330d-5-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/test
    - /home/user/xyan/xy.ai.workbench/src
    pattern: shouldAutoFollow|moveCursorToLastLineStart|ensureAutoFollowListener
    file_include_mask:
    - '*.java'
  reason: Verwendungen und Tests prüfen
```
/answer 330d-5-0 allow
Control Request:
```yaml
id: 330d-6-5
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/test
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/EditorInterface.java
          matches:
          - "boolean follow = markerScanner.shouldAutoFollow(textEditor, doc);"
        - path: xy/ai/workbench/marker/MarkerRessourceScanner.java
          matches:
          - "boolean autoFollow = shouldAutoFollow(editor, doc);"
          - "moveCursorToLastLineStart(editor, doc);"
          - "boolean autoFollow = isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc);"
          - "public boolean shouldAutoFollow(ITextEditor editor, IDocument doc) {"
          - "private void moveCursorToLastLineStart(ITextEditor editor, IDocument doc) {"
          - "ensureAutoFollowListener(editor, doc);"
          - "private void ensureAutoFollowListener(ITextEditor editor, IDocument doc) {"
          - "if (isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc))"
```
/answer 330d-6-5 allow
ReasoningToken: 33
Control Request:
```yaml
id: 330d-7-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    text: shouldAutoFollow
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    text: boolean autoFollow = shouldAutoFollow
  reason: Aufrufstellen lesen
```
/answer 330d-7-0 allow
Control Request:
```yaml
id: 330d-8-7
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
        nodes:
        - id: EditorInterface.insertTag
          code: |2
              @Override
              public void insertTag(IExecutor exec, IModelRequest req, IProgress mon) {
                exec.syncExec(() -> {
                  OutputMode outputMode = req.getPrompt().config.outputMode;
                  if (OutputMode.New_File.equals(outputMode)) {
                    IContainer parent = resolveContainer(req.getPrompt().arg);
                    String timestamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd.HHmmss"));
                    IFile newFile = parent.getFile(new Path(timestamp + ".md"));
                    String tag = generateTag(req);
                    try {
                      InputStream source = new ByteArrayInputStream(tag.getBytes("UTF-8"));
                      if (!newFile.exists())
                        newFile.create(source, true, null);
                      else
                        newFile.setContents(source, true, true, null);
                      newFile.touch(null);
                      IWorkbenchPage page = PlatformUI.getWorkbench().getActiveWorkbenchWindow().getActivePage();
                      IDE.openEditor(page, newFile);
                    } catch (PartInitException e) {
                      LOG.info("Error opening new editor file", e);
                    } catch (CoreException e) {
                      LOG.info("Error writting file", e);
                    } catch (UnsupportedEncodingException e) {
                      LOG.info("Error unsupported encoding", e);
                    }
                  } else {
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
                        case New_File:
                          throw new UnsupportedOperationException();
                      }
                      textEditor.doSave(new NullProgressMonitor());
                    } catch (BadLocationException e) {
                      LOG.info("Error adding text", e);
                    }
                  }
                });
              }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: MarkerRessourceScanner.replaceMarker
          code: |2
              private boolean replaceMarker(AIAnswer ans, IMarker marker) {
                IResource resource = marker.getResource();
                if (!(resource instanceof IFile))
                  return false;
                IFile file = (IFile) resource;
                int line = marker.getAttribute(IMarker.LINE_NUMBER, -1);
                if (line <= 0)
                  return false;
                ITextFileBufferManager bm = FileBuffers.getTextFileBufferManager();
                boolean[] replaced = { false };
                try {
                  bm.connect(file.getFullPath(), LocationKind.IFILE, null);
                  ITextFileBuffer tb = bm.getTextFileBuffer(file.getFullPath(), LocationKind.IFILE);
                  Display.getDefault().syncExec(() -> {
                    try {
                      IDocument doc = tb.getDocument();
                      int off = marker.getAttribute(MARKER_OFF_ID_ATTR, -1);
                      int len = marker.getAttribute(MARKER_LEN_ID_ATTR, -1);
                      int[] range = resolveTagRange(doc, ans.id, off, len);
                      if (range == null)
                        // stored position no longer matches the live doc
                        return;
                      ITextEditor editor = null;
                      if (isAutoFollowModeEnabled())
                        editor = findOpenEditorFor(file);
                      boolean autoFollow = shouldAutoFollow(editor, doc);
                      doc.replace(range[0], range[1], ans.answer);
                      replaced[0] = true;
                      if (autoFollow)
                        moveCursorToLastLineStart(editor, doc);
                    } catch (BadLocationException e) {
                      LOG.error(e.getMessage(), e);
                    }
                  });
                  if (replaced[0])
                    try {
                      tb.commit(null, false);
                      marker.delete();
                      return true;
                    } catch (IllegalStateException e) {
                      // ignore when not found and fall back
                      return false;
                    }
                } catch (CoreException e) {
                  LOG.error(e.getMessage(), e);
                } finally {
                  try {
                    bm.disconnect(file.getFullPath(), LocationKind.IFILE, null);
                  } catch (CoreException e) {
                    LOG.error(e.getMessage(), e);
                  }
                }
                return false;
              }
```
/answer 330d-8-7 allow
ReasoningToken: 257
Control Request:
```yaml
id: 330d-9-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    id: MarkerRessourceScanner.shouldAutoFollow
    old_text: '      return doc.getLineOfOffset(tsel.getOffset()) == lastLine && doc.getLineOfOffset(tsel.getOffset() + tsel.getLength()) == lastLine;'
    new_text: '      return doc.getLineOfOffset(tsel.getOffset() + tsel.getLength()) == lastLine;'
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    id: MarkerRessourceScanner.ensureAutoFollowListener
    old_text: |2-
            @Override
            public void documentAboutToBeChanged(DocumentEvent event) {
              // nothing to do
            }

            @Override
            public void documentChanged(DocumentEvent event) {
              // Self-gating: only follow while the condition still holds.
              if (isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc))
                tryMoveCursorToLastLineStart(editor, doc);
            }
    new_text: |2-
            private boolean follow;

            @Override
            public void documentAboutToBeChanged(DocumentEvent event) {
              // Edits inside the last line (e.g. user typing) must not move the cursor.
              follow = event.getOffset() + event.getLength() >= doc.getLength() && isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc);
            }

            @Override
            public void documentChanged(DocumentEvent event) {
              if (follow) {
                follow = false;
                tryMoveCursorToLastLineStart(editor, doc);
              }
            }
  reason: Listener nur bei Änderungen am Dokumentende folgen lassen; Follow-Bedingung auf Selektionsende in letzter Zeile lockern
```
/answer 330d-9-0 allow
Control Request:
```yaml
id: 330d-a-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: test
  reason: Build und Tests ausführen
```
/answer 330d-a-0 allow
Control Request:
```yaml
id: 330d-b-a
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (427 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261202-211538.log)
        OK: 18 tests passed
```
/answer 330d-b-a allow
Result Stats: id=34a55c87-7752-459f-b495-f11e80e67834, total: 24057, in: 14, out: 4310, reason: 0, read: 83220, write: 19733, start: 1796242556992, end: 1796242561533, time: 4481, total: 59641, io: 0, control: 60, sent: 0, recv: 114
Ich habe beide Punkte in `MarkerRessourceScanner.java` geändert. Build und Tests laufen durch (18 Tests grün). Ob der Cursor beim Tippen in der letzten Zeile jetzt stehen bleibt, habe ich nicht im Editor ausprobiert.

**Ursache des Cursor-Sprungs:** Der Document-Listener (`ensureAutoFollowListener`) hat bei jeder Dokumentänderung den Cursor ans Ende gesetzt, solange er in der letzten Zeile stand. Das galt auch für deine eigenen Tastatureingaben mitten in der letzten Zeile.

**Änderungen:**
- **Listener:** Er folgt jetzt nur noch, wenn die Änderung das Dokumentende berührt (`offset + length >= doc.getLength()`). Die Bedingung prüft er vor der Änderung, in `documentAboutToBeChanged`. Tippen mitten in der letzten Zeile verschiebt den Cursor nicht mehr. Anhängen am Ende (Chat, Append, Antwort-Streaming) folgt weiterhin.
- **Follow-Modus (`shouldAutoFollow`):** Es genügt jetzt, dass die Selektion in der letzten Zeile endet. Vorher mussten Anfang und Ende der Selektion beide dort liegen.

In `EditorInterface.java` habe ich nichts geändert. Die Klasse registriert keinen Listener und ruft `shouldAutoFollow` nur einmal vor dem Einfügen des Tags auf. Sie nutzt also automatisch die neue Follow-Bedingung.
