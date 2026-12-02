Der Auto-Follow Modus scheint aktuell zu greifen, auch wenn der Cursor nicht in der letzten Zeile steht. Prüfe und korrigiere das.
`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java`
SystemInit:  id=59595f96-dd36-4dd6-b468-5137f66a363d, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 0923-1-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
  reason: Outline the file to locate auto-follow logic
```
/answer 0923-1-0 allow
Control Request:
```yaml
id: 0923-2-1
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
            excert: "private boolean shouldAutoFollow(ITextEditor editor, IDocument doc)"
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
```
/answer 0923-2-1 allow
Control Request:
```yaml
id: 0923-3-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: (?i)auto.?follow
    intent: survey
  reason: Find auto-follow usages
```
/answer 0923-3-0 allow
Control Request:
```yaml
id: 0923-4-3
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
```
/answer 0923-4-3 allow
Control Request:
```yaml
id: 0923-5-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    ids:
    - MarkerRessourceScanner.shouldAutoFollow
    - MarkerRessourceScanner.moveCursorToLastLineStart
    - MarkerRessourceScanner.ensureAutoFollowListener
    - MarkerRessourceScanner.tryMoveCursorToLastLineStart
    - MarkerRessourceScanner.isAutoFollowModeEnabled
    - MarkerRessourceScanner.replaceInDocument
  reason: Read auto-follow related methods
```
/answer 0923-5-0 allow
Control Request:
```yaml
id: 0923-6-5
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: MarkerRessourceScanner.shouldAutoFollow
          type: MethodDeclaration
          code: |2
              private boolean shouldAutoFollow(ITextEditor editor, IDocument doc) {
                if (editor == null)
                  return false;
                ISelection selection = editor.getSelectionProvider().getSelection();
                if (!(selection instanceof ITextSelection))
                  return false;
                ITextSelection tsel = (ITextSelection) selection;
                return tsel.getOffset() >= doc.getLength() - 1;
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
        - id: MarkerRessourceScanner.isAutoFollowModeEnabled
          type: MethodDeclaration
          code: |2
              private boolean isAutoFollowModeEnabled() {
                OutputMode mode = cfg.getOuputMode();
                return mode == OutputMode.Append || mode == OutputMode.Chat;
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
```
/answer 0923-6-5 allow
ReasoningToken: 517
Control Request:
```yaml
id: 0923-7-0
toolName: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    id: MarkerRessourceScanner.shouldAutoFollow
    source: |2
        private boolean shouldAutoFollow(ITextEditor editor, IDocument doc) {
          if (editor == null)
            return false;
          ISelection selection = editor.getSelectionProvider().getSelection();
          if (!(selection instanceof ITextSelection))
            return false;
          ITextSelection tsel = (ITextSelection) selection;
          try {
            int lastLine = doc.getLineOfOffset(doc.getLength());
            return doc.getLineOfOffset(tsel.getOffset()) == lastLine
                && doc.getLineOfOffset(tsel.getOffset() + tsel.getLength()) == lastLine;
          } catch (BadLocationException e) {
            return false;
          }
        }
  reason: Restrict auto-follow to cursor/selection located in the last line
```
/answer 0923-7-0 allow
Result Stats: id=59595f96-dd36-4dd6-b468-5137f66a363d, total: 14289, in: 8, out: 2197, reason: 0, read: 26631, write: 12084, start: 1796240012951, end: 1796240018060, time: 5042, total: 19543, io: 0, control: 67, sent: 0, recv: 128
Ich habe in `shouldAutoFollow` in `MarkerRessourceScanner.java` die Ursache gefunden und behoben. Kompiliert oder getestet habe ich die Änderung nicht.

**Ursache:** Die Prüfung war `tsel.getOffset() >= doc.getLength() - 1`. Sie verglich also nur den Offset mit dem Dokumentende und nicht die Zeile. Auto-Follow griff deshalb auch dann, wenn der Cursor auf dem letzten Zeichen der vorletzten Zeile stand. Das ist der Fall, wenn die letzte Zeile leer ist, und dann liegt das Zeichen vor dem Zeilenumbruch bei `length - 1`. Außerdem prüfte sie nur den Start einer Selektion, nicht deren Ende.

**Fix:** Auto-Follow greift jetzt nur noch, wenn Selektionsbeginn und Selektionsende in der letzten Zeile des Dokuments liegen. Die letzte Zeile bestimmt `doc.getLineOfOffset(doc.getLength())`. Bei einer `BadLocationException` folgt es nicht.

Die Methode wird an zwei Stellen aufgerufen: in `replaceInDocument` vor dem Ersetzen und im `IDocumentListener` aus `ensureAutoFollowListener`. Beide Stellen nutzen jetzt die neue Prüfung.

Beim Listener bin ich unsicher. Er prüft nach jeder Dokumentänderung erneut. Falls der Cursor nach einem Einfügen am Dokumentende nicht mit nach hinten wandert, bleibt er in der alten Zeile. Dann würde der Follow ab dem nächsten Chunk aussetzen. Das habe ich nicht geprüft und nicht geändert.
Hm das war zu einfach. Selbst wenn ich den Cursor mitten in das Dokument setze wurde der Cursor beim Replace tag auf die letzte Zeile gesetzt. Kann es sein das der Replace indirekt den Cursor setzt?
SystemInit:  id=59595f96-dd36-4dd6-b468-5137f66a363d, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 48
Control Request:
```yaml
id: 0923-8-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    ids:
    - MarkerRessourceScanner.findAndReplaceMarkers
    - MarkerRessourceScanner.replaceMarker
    - MarkerRessourceScanner.tryReplaceInEditor
    - MarkerRessourceScanner.findAndReplaceInOpenEditors
    - MarkerRessourceScanner.AutoFollowState
    - MarkerRessourceScanner.ensurePartCloseCleanupRegistered
    - MarkerRessourceScanner.removeAutoFollowListenerFor
  reason: Inspect other replace paths and listener lifecycle that may move the cursor
```
/answer 0923-8-0 allow
Control Request:
```yaml
id: 0923-9-8
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: MarkerRessourceScanner.findAndReplaceMarkers
          type: MethodDeclaration
          code: |2
              public boolean findAndReplaceMarkers(AIAnswer ans) {
                ITextEditor hint = ans.prompt != null ? (ITextEditor) ans.prompt.arg.getEditor() : null;
                if (hint != null && tryReplaceInEditor(ans, hint))
                  return true;
                IWorkspaceRoot root = ResourcesPlugin.getWorkspace().getRoot();
                boolean res = false;
                try {
                  IMarker[] markers = root.findMarkers(MARKER_ID, true, IResource.DEPTH_INFINITE);
                  for (IMarker marker : markers) if (ans.id.equals(marker.getAttribute(MARKER_REQ_ID_ATTR)))
                    res |= replaceMarker(ans, marker);
                } catch (CoreException e) {
                  LOG.error(e.getMessage(), e);
                }
                // Fallback: the marker's stored position is outdated
                if (!res)
                  res = findAndReplaceInOpenEditors(ans);
                return res;
              }
        - id: MarkerRessourceScanner.replaceMarker
          type: MethodDeclaration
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
        - id: MarkerRessourceScanner.tryReplaceInEditor
          type: MethodDeclaration
          code: |2
              private boolean tryReplaceInEditor(AIAnswer ans, ITextEditor editor) {
                boolean[] res = { false };
                Display.getDefault().syncExec(() -> {
                  try {
                    IDocument doc = editor.getDocumentProvider() != null ? editor.getDocumentProvider().getDocument(editor.getEditorInput()) : null;
                    if (doc != null)
                      res[0] = replaceInDocument(ans, editor, doc);
                  } catch (RuntimeException e) {
                    // hint editor may have been closed/disposed in the meantime
                  }
                });
                return res[0];
              }
        - id: MarkerRessourceScanner.findAndReplaceInOpenEditors
          type: MethodDeclaration
          code: |2
              private boolean findAndReplaceInOpenEditors(AIAnswer ans) {
                boolean[] res = { false };
                Display.getDefault().syncExec(() -> {
                  for (ITextEditor editor : getOpenTextEditors()) {
                    IDocument doc = editor.getDocumentProvider().getDocument(editor.getEditorInput());
                    if (doc == null)
                      continue;
                    if (replaceInDocument(ans, editor, doc)) {
                      res[0] = true;
                      break;
                    }
                  }
                });
                return res[0];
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
        - id: MarkerRessourceScanner.ensurePartCloseCleanupRegistered
          type: MethodDeclaration
          code: |2
              private void ensurePartCloseCleanupRegistered() {
                if (partCloseCleanupRegistered)
                  return;
                partCloseCleanupRegistered = true;
                IPartListener2 cleanupListener = new IPartListener2() {

                  @Override
                  public void partClosed(IWorkbenchPartReference partRef) {
                    ITextEditor editor = unwrapTextEditor(partRef.getPart(false));
                    if (editor != null)
                      removeAutoFollowListenerFor(editor);
                  }
                };
                for (IWorkbenchWindow window : PlatformUI.getWorkbench().getWorkbenchWindows()) window.getPartService().addPartListener(cleanupListener);
                PlatformUI.getWorkbench().addWindowListener(new IWindowListener() {

                  @Override
                  public void windowOpened(IWorkbenchWindow window) {
                    window.getPartService().addPartListener(cleanupListener);
                  }

                  @Override
                  public void windowClosed(IWorkbenchWindow window) {
                    // nothing to do
                  }

                  @Override
                  public void windowActivated(IWorkbenchWindow window) {
                    // nothing to do
                  }

                  @Override
                  public void windowDeactivated(IWorkbenchWindow window) {
                    // nothing to do
                  }
                });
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
```
/answer 0923-9-8 allow
ReasoningToken: 833
Control Request:
```yaml
id: 0923-a-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: selectAndReveal|setSelectedRange|setSelection\(|revealRange|setCaretOffset|moveCursorToLastLineStart|shouldAutoFollow|findAndReplaceMarkers|OutputMode\.(Append|Chat)
    file_include_mask:
    - '*.java'
    dir_exclude_mask:
    - bin
    - target
    - .git
    intent: survey
    limit: 50
  reason: "Find every place that sets the cursor/selection or triggers replacement, beyond the scanner's shouldAutoFollow"
```
/answer 0923-a-0 allow
Control Request:
```yaml
id: 0923-b-a
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/core/SessionConfig.java
          matches:
          - public OutputMode ouputMode = OutputMode.Append;
        - path: src/xy/ai/workbench/EditorInterface.java
          matches:
          - "exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));"
          - if (ans.showStats && (OutputMode.Chat.equals(mode) || OutputMode.Append.equals(mode)))
          - if (!markerScanner.findAndReplaceMarkers(ans))
        - path: src/xy/ai/workbench/editor/AITextEditor.java
          matches:
          - "public void selectAndRevealNode(Node node) {"
          - "selectAndReveal(node.getOffset(), node.length());"
        - path: src/xy/ai/workbench/editor/drag/IncludeDropSupport.java
          matches:
          - "viewer.setSelectedRange(caret, 0);"
          - "viewer.revealRange(caret, 0);"
        - path: src/xy/ai/workbench/editor/navigate/ToolCallHyperlink.java
          matches:
          - "viewer.setSelectedRange(match.start(1), callId.length());"
          - "viewer.revealRange(match.start(1), callId.length());"
        - path: src/xy/ai/workbench/editor/outline/MarkdownOutlinePage.java
          matches:
          - item.setSelection(filterService.isActive(descriptor.getId()));
          - editor.selectAndRevealNode(ne.node());
          - "viewer.setSelection(new StructuredSelection(child), true);"
          - "public void setSelection(ISelection selection) {"
          - viewer.setSelection(selection);
        - path: src/xy/ai/workbench/marker/MarkerRessourceScanner.java
          matches:
          - "public boolean findAndReplaceMarkers(AIAnswer ans) {"
          - "boolean autoFollow = shouldAutoFollow(editor, doc);"
          - "moveCursorToLastLineStart(editor, doc);"
          - "boolean autoFollow = isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc);"
          - return mode == OutputMode.Append || mode == OutputMode.Chat;
          - "private boolean shouldAutoFollow(ITextEditor editor, IDocument doc) {"
          - "private void moveCursorToLastLineStart(ITextEditor editor, IDocument doc) {"
          - "if (isAutoFollowModeEnabled() && shouldAutoFollow(editor, doc))"
          - "editor.selectAndReveal(0, 0);"
          - "editor.selectAndReveal(targetOffset, 0);"
        - path: src/xy/ai/workbench/view/ClaudeCodeSessionView.java
          matches:
          - "viewer.setSelection(new StructuredSelection(toSelect), true);"
        - path: src/xy/ai/workbench/view/MultiSelectTable.java
          matches:
          - "* {@link #setSelection(String[])}) never influence the next click."
          - "public void setSelection(String[] items) {"
        - path: src/xy/ai/workbench/view/approver/AutoApprovePanel.java
          matches:
          - item.setSelection(shown.contains(filter));
          - "console.setCaretOffset(last < 0 ? 0 : console.getOffsetAtLine(last));"
        - path: src/xy/ai/workbench/view/explorer/ExplorerCustomizationDialog.java
          matches:
          - "providersItem.setControl(new ProvidersTab(tabs, workingCopy, () -> tabs.setSelection(settingsItem)));"
        - path: src/xy/ai/workbench/view/explorer/MarkdownExplorerView.java
          matches:
          - "getCommonViewer().setSelection(new org.eclipse.jface.viewers.StructuredSelection(file), true);"
        - path: src/xy/ai/workbench/view/explorer/ProvidersTab.java
          matches:
          - "viewer.setSelection(new StructuredSelection(selection), true);"
        - path: src/xy/ai/workbench/view/session/EditTab.java
          matches:
          - "instructionEdit.setSelection(Math.min(caret, instructionEdit.getCharCount()));"
        - path: src/xy/ai/workbench/view/session/InputSelection.java
          matches:
          - "public void setSelection(String[] items);"
        - path: src/xy/ai/workbench/view/session/InputsTable.java
          matches:
          - "public void setSelection(String[] items) {"
        - path: src/xy/ai/workbench/view/session/PresetsTab.java
          matches:
          - tools.setSelection(preset.tools);
          - inputs.setSelection(preset.inputs);
          - rules.setSelection(preset.rules);
        - path: src/xy/ai/workbench/view/session/RuleSelection.java
          matches:
          - "public void setSelection(Map<String, Map<String, Object>> rules);"
        - path: src/xy/ai/workbench/view/session/RulesTab.java
          matches:
          - "public void setSelection(Map<String, Map<String, Object>> selection) {"
          - toggle.setSelection(flag.get());
          - "spinner.setSelection((int) Math.max(0, Math.min(number.get(), Integer.MAX_VALUE)));"
        - path: src/xy/ai/workbench/view/session/ToolSelection.java
          matches:
          - "public void setSelection(String[] items);"
        - path: src/xy/ai/workbench/view/session/ToolsTab.java
          matches:
          - toolsTable.setSelection(t);
          - "public void setSelection(String[] items) {"
          - toolsTable.setSelection(items);
```
/answer 0923-b-a allow
Text:
 EditorInterface setzt den Cursor ebenfalls auf das Dokumentende. Ich sehe mir die Stelle an.
Control Request:
```yaml
id: 0923-c-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    text: selectAndReveal(doc.getLength()
  reason: Read the method in EditorInterface that moves the cursor to document end
```
/answer 0923-c-0 allow
Control Request:
```yaml
id: 0923-d-c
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
                    try {
                      String tag = generateTag(req);
                      switch(outputMode) {
                        case Chat:
                          String replace = String.format("\n%s\n%s\n%s\n", AGENT, tag, USER);
                          doc.replace(doc.getLength(), 0, replace);
                          exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));
                          break;
                        case Append:
                          doc.replace(doc.getLength(), 0, "\n" + tag);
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
```
/answer 0923-d-c allow
ReasoningToken: 1666
Control Request:
```yaml
id: 0923-e-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: implements .*IExecutor|void asyncExec|void syncExec|insertTag\(
    file_include_mask:
    - '*.java'
    dir_exclude_mask:
    - bin
    - target
    - .git
    intent: survey
    limit: 30
  reason: Check how IExecutor.asyncExec schedules and who calls insertTag
```
/answer 0923-e-0 allow
Control Request:
```yaml
id: 0923-f-e
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/api/IExecutor.java
          matches:
          - void asyncExec(Runnable run);
          - void syncExec(Runnable run);
        - path: connector/src/xy/ai/conscious/core/IEditorInterface.java
          matches:
          - "public void insertTag(IExecutor exec, IModelRequest req, IProgress mon);"
        - path: connector/src/xy/ai/conscious/harness/PromptHandler.java
          matches:
          - "editIfc.insertTag(exec, req, sub);"
          - "editIfc.insertTag(exec, req, sub.subProgress());"
        - path: src/xy/ai/workbench/EditorInterface.java
          matches:
          - "public void insertTag(IExecutor exec, IModelRequest req, IProgress mon) {"
        - path: src/xy/ai/workbench/eclipse/EclipseExecutor.java
          matches:
          - "public class EclipseExecutor implements IExecutor {"
          - "public void asyncExec(Runnable run) {"
          - "public void syncExec(Runnable run) {"
```
/answer 0923-f-e allow
ReasoningToken: 54
Control Request:
```yaml
id: 0923-10-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    text: findAndReplaceMarkers
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/EclipseExecutor.java
    node_type: MethodDeclaration
  reason: See how the answer is applied and how the executor schedules
```
/answer 0923-10-0 allow
Control Request:
```yaml
id: 0923-11-10
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
        nodes:
        - id: EditorInterface.replaceTag
          code: |2
              @Override
              public void replaceTag(AIAnswer ans, IProgress mon) {
                OutputMode mode = ans.prompt != null ? ans.prompt.config.outputMode : null;
                if (ans.showStats && (OutputMode.Chat.equals(mode) || OutputMode.Append.equals(mode)))
                  ans.answer = ans.print() + "\n" + ans.answer;
                if (!markerScanner.findAndReplaceMarkers(ans))
                  LOG.info("Error: wasn't able to replace prompt marker with answer:\n" + ans.answer);
              }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/eclipse/EclipseExecutor.java
        nodes:
        - id: EclipseExecutor.asyncExec
          type: MethodDeclaration
          code: "\t@Override\n\tpublic void asyncExec(Runnable run) {\n\t\tDisplay.getDefault().asyncExec(run);\n\t}\n"
        - id: EclipseExecutor.syncExec
          type: MethodDeclaration
          code: "\t@Override\n\tpublic void syncExec(Runnable run) {\n\t\tDisplay.getDefault().syncExec(run);\n\t}\n"
        - id: EclipseExecutor.schedule
          type: MethodDeclaration
          code: "\t@Override\n\tpublic void schedule(String name, IMonitoredRunnable run, long delay) {\n\t\tJob job = new Job(name) {\n\t\t\t@Override\n\t\t\tprotected IStatus run(IProgressMonitor mon) {\n\t\t\t\ttry {\n\t\t\t\t\trun.run(new EclipseProgress(mon));\n\t\t\t\t} catch (Exception e) {\n\t\t\t\t\treturn Status.CANCEL_STATUS;\n\t\t\t\t} finally {\n\t\t\t\t\tmon.done();\n\t\t\t\t}\n\t\t\t\treturn Status.OK_STATUS;\n\t\t\t}\n\t\t};\n\t\tjob.schedule();\n\t}\n"
```
/answer 0923-11-10 allow
ReasoningToken: 662
Control Request:
```yaml
id: 0923-12-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness
    pattern: insertTag|replaceTag
    file_include_mask:
    - '*.java'
    intent: retrieve_context
    limit: 20
  reason: Check call context of insertTag/replaceTag in PromptHandler
```
/answer 0923-12-0 allow
Control Request:
```yaml
id: 0923-13-12
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness
        matches:
        - path: PromptHandler.java
          nodes:
          - id: PromptHandler.PromptRun.run
            matches:
            - "editIfc.insertTag(exec, req, sub);"
            - "editIfc.replaceTag(ans, sub);"
            - "editIfc.replaceTag(error, sub);"
          - id: PromptHandler.queueSync
            matches:
            - "editIfc.insertTag(exec, req, sub.subProgress());"
          matches:
          - lineno: 30
            match: "* the prepare/insertTag/execute/replaceTag job pipeline, delegating input"
```
/answer 0923-13-12 allow
Control Request:
```yaml
id: 0923-14-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    ids:
    - MarkerRessourceScanner.rescannFile
    - MarkerRessourceScanner.visit
    - MarkerRessourceScanner.resolveTagRange
    - MarkerRessourceScanner.findOpenEditorFor
    - MarkerRessourceScanner.dispose
  reason: Check remaining methods for side effects on cursor
```
/answer 0923-14-0 allow
Control Request:
```yaml
id: 0923-15-14
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
        nodes:
        - id: MarkerRessourceScanner.rescannFile
          type: MethodDeclaration
          code: |2
              private void rescannFile(IFile file) {
                int lineNumber = 1;
                int totaloff = 0;
                try (BufferedReader reader = new BufferedReader(new InputStreamReader(file.getContents()))) {
                  file.deleteMarkers(MARKER_ID, false, IResource.DEPTH_ZERO);
                  String line;
                  while ((line = reader.readLine()) != null) {
                    Matcher m = pattern.matcher(line);
                    while (m.find()) {
                      IMarker marker = file.createMarker(MARKER_ID);
                      marker.setAttribute(IMarker.MESSAGE, m.group(1) + ": " + m.group(2));
                      marker.setAttribute(IMarker.LINE_NUMBER, lineNumber);
                      marker.setAttribute(MARKER_OFF_ID_ATTR, totaloff + m.start());
                      marker.setAttribute(MARKER_LEN_ID_ATTR, m.end() - m.start());
                      marker.setAttribute(IMarker.PRIORITY, IMarker.PRIORITY_NORMAL);
                      marker.setAttribute(MARKER_REQ_ID_ATTR, m.group(2));
                    }
                    lineNumber++;
                    totaloff += line.length() + 1;
                  }
                } catch (IOException | CoreException e) {
                  LOG.error(e.getMessage(), e);
                }
              }
        - id: MarkerRessourceScanner.visit
          type: MethodDeclaration
          code: |2
              @Override
              public boolean visit(IResourceDelta delta) throws CoreException {
                IResource rsc = delta.getResource();
                if (rsc.getType() == IResource.FILE && rsc.getName().endsWith(".md") && delta.getKind() == IResourceDelta.CHANGED && rsc instanceof IFile && (delta.getFlags() & IResourceDelta.CONTENT) != 0)
                  Job.create("Scanning file for markers", mon -> {
                    rescannFile((IFile) rsc);
                    return Status.OK_STATUS;
                  }).schedule();
                return true;
              }
        - id: MarkerRessourceScanner.resolveTagRange
          type: MethodDeclaration
          code: |2
              private int[] resolveTagRange(IDocument doc, String requestId, int off, int len) {
                if (off >= 0 && len >= 0 && off + len <= doc.getLength())
                  try {
                    String candidate = doc.get(off, len);
                    Matcher m = pattern.matcher(candidate);
                    if (m.matches() && requestId.equals(m.group(2)))
                      return new int[] { off, len };
                  } catch (BadLocationException e) {
                    // fall through to full-doc search
                  }
                return findTagInDocument(doc, requestId);
              }
        - id: MarkerRessourceScanner.findOpenEditorFor
          type: MethodDeclaration
          code: |2
              private ITextEditor findOpenEditorFor(IFile file) {
                for (ITextEditor editor : getOpenTextEditors()) {
                  IEditorInput input = editor.getEditorInput();
                  if (input instanceof IFileEditorInput && file.equals(((IFileEditorInput) input).getFile()))
                    return editor;
                }
                return null;
              }
        - id: MarkerRessourceScanner.dispose
          type: MethodDeclaration
          code: |2
              public void dispose(BundleContext context) {
                ResourcesPlugin.getWorkspace().removeResourceChangeListener(this);
              }
```
/answer 0923-15-14 allow
ReasoningToken: 1844
Control Request:
```yaml
id: 0923-16-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: IDocumentListener|addDocumentListener|ITextListener|addTextListener|ISelectionChangedListener
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: Find other listeners that react to document changes and could move the cursor
```
/answer 0923-16-0 allow
Control Request:
```yaml
id: 0923-17-16
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/editor/EditorChangeListener.java
          matches:
          - import org.eclipse.jface.text.IDocumentListener;
          - import org.eclipse.jface.text.ITextListener;
          - import org.eclipse.jface.viewers.ISelectionChangedListener;
          - doc.addDocumentListener(documentListener);
          - textViewer.addTextListener(textListener);
          - "public class DocumentListener implements IDocumentListener {"
          - "public class SelectionListener implements ISelectionChangedListener {"
          - "public class TextChangeListener implements ITextListener {"
        - path: xy/ai/workbench/editor/EditorManager.java
          matches:
          - import org.eclipse.jface.text.IDocumentListener;
          - private final IDocumentListener documentLst = new Document();
          - "private class Document implements IDocumentListener {"
          - newInput.addDocumentListener(documentLst);
        - path: xy/ai/workbench/marker/MarkerRessourceScanner.java
          matches:
          - import org.eclipse.jface.text.IDocumentListener;
          - "* Holds, per doc, the auto-follow {@link IDocumentListener} together with the"
          - final IDocumentListener listener;
          - "AutoFollowState(ITextEditor editor, IDocumentListener listener) {"
          - "IDocumentListener listener = new IDocumentListener() {"
          - doc.addDocumentListener(listener);
```
/answer 0923-17-16 allow
ReasoningToken: 1841
Control Request:
```yaml
id: 0923-18-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
    pattern: reveal|Selection|caret|Caret
    file_include_mask:
    - EditorChangeListener.java
    - EditorManager.java
    intent: survey
    limit: 30
  reason: Check whether editor listeners react to doc changes by moving the cursor
```
/answer 0923-18-0 allow
Control Request:
```yaml
id: 0923-19-18
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
        matches:
        - path: EditorChangeListener.java
          matches:
          - import org.eclipse.jface.viewers.ISelectionChangedListener;
          - import org.eclipse.jface.viewers.ISelectionProvider;
          - import org.eclipse.jface.viewers.SelectionChangedEvent;
          - import org.eclipse.swt.custom.CaretEvent;
          - import org.eclipse.swt.custom.CaretListener;
          - private SelectionListener selectionListener = new SelectionListener();
          - private CaretListener caretListener = new EditorCaretListener();
          - inputStatObs.forEach(c -> c.accept(InputMode.Selection));
          - editor.getSelectionProvider().addSelectionChangedListener(selectionListener);
          - textWidget.addCaretListener(caretListener);
          - ISelectionProvider selectionProvider = editor.getSelectionProvider();
          - selectionProvider.removeSelectionChangedListener(selectionListener);
          - textWidget.removeCaretListener(caretListener);
          - "public class EditorCaretListener implements CaretListener {"
          - "public void caretMoved(CaretEvent event) {"
          - "public class SelectionListener implements ISelectionChangedListener {"
          - "public void selectionChanged(SelectionChangedEvent event) {"
          - Display.getDefault().asyncExec(() -> inputStatObs.forEach(c -> c.accept(InputMode.Selection)));
```
/answer 0923-19-18 allow
ReasoningToken: 554
Control Request:
```yaml
id: 0923-1a-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    id: EditorInterface.insertTag
    old_text: |2-
              try {
                String tag = generateTag(req);
    new_text: |2-
              boolean follow = markerScanner.shouldAutoFollow(textEditor, doc);
              try {
                String tag = generateTag(req);
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/EditorInterface.java
    id: EditorInterface.insertTag
    old_text: "exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));"
    new_text: |-
      if (follow)
                      exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));
    replaceAll: true
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/marker/MarkerRessourceScanner.java
    id: MarkerRessourceScanner.shouldAutoFollow
    old_text: private boolean shouldAutoFollow(
    new_text: public boolean shouldAutoFollow(
  reason: Make insertTag move the cursor to the end only if it was in the last line before the insert
```
/answer 0923-1a-0 allow
Result Stats: id=59595f96-dd36-4dd6-b468-5137f66a363d, total: 47418, in: 28, out: 13396, reason: 49, read: 243881, write: 33994, start: 1796240245532, end: 1796240253098, time: 7497, total: 126308, io: 0, control: 69, sent: 0, recv: 190
ReasoningToken: 49
Ja. Der Cursor wurde indirekt gesetzt, aber nicht beim Replace selbst, sondern beim Einfügen des Tags. Das ist jetzt behoben, kompiliert und getestet habe ich es nicht.

**Ursache:** `EditorInterface.insertTag` setzte im Chat- und Append-Modus nach dem Anhängen des Tags immer den Cursor ans Dokumentende:

```java
exec.asyncExec(() -> textEditor.selectAndReveal(doc.getLength(), 0));
```

Diese Anweisung lief ohne jede Auto-Follow-Prüfung. Sie hängt auch nicht an `MarkerRessourceScanner`. Deshalb war mein erster Fix wirkungslos für dein Szenario. Wenn du den Cursor nach dem Absenden mitten ins Dokument setzt, springt er bei jedem später eingefügten Tag trotzdem ans Ende. Das gilt etwa bei Prompts aus der Queue. Es sieht dann so aus, als käme der Sprung vom Replace.

**Änderung:**
- In `insertTag` wird vor dem Einfügen geprüft, ob der Cursor in der letzten Zeile steht (`markerScanner.shouldAutoFollow(textEditor, doc)`). Nur dann wird der Cursor danach ans Ende gesetzt.
- Dafür habe ich `shouldAutoFollow` in `MarkerRessourceScanner` von `private` auf `public` gestellt.

**Weitere Pfade:** Auch beim Replace selbst wird der Cursor nur bewegt, wenn `shouldAutoFollow` zutrifft. Das gilt für `replaceInDocument` und `replaceMarker` und für den dauerhaft registrierten `IDocumentListener`. Die Caret- und Selection-Listener in `EditorChangeListener` beobachten nur und setzen den Cursor nicht.

**Verhaltensänderung:** Im Append- und Chat-Modus springt der Cursor beim ersten Prompt nicht mehr ans Ende, wenn er vorher mitten im Dokument stand. Der neue Tag wird dann trotzdem am Ende angehängt, du siehst ihn aber nicht automatisch. Wenn du den Sprung beim ersten Prompt behalten willst, kann ich die Bedingung auf die Folge-Prompts beschränken.

Falls der Cursor trotzdem noch springt, schreib mir bitte Output-Modus und Cursor-Position (vor oder nach dem Tag) und ob mehrere Prompts parallel liefen.
