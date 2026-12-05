Mit der Deaktivierung der Scrollbars ist auch das Event-Handling für Scrolling mit dem Mausrad abgeschaltet. Implementiere einen eigenen Handler der Pro Rastung um 3 Zeilen Scrollt.

`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java`
[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=c35fc7bb-b99d-44dc-91bc-4b3ec8e70b88, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: d946-85-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
  reason: Struktur der Editor-Klasse ansehen
```
/answer d946-85-0 allow
Control Request:
```yaml
id: d946-86-85
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: kLhekr|dvfcIZ
          excert: import org.eclipse.jface.text.IDocument;
        - id: hFQ0M6|LwSkno
          excert: import org.eclipse.ui.IEditorInput;
        - id: AITextEditor
          excert: "public class AITextEditor extends TextEditor {"
          children:
          - id: AITextEditor.eiO9HI|LJXcQ0
            excert: private static final int LIMIT = 512 * 1024;
          - id: AITextEditor.AITextEditor
            excert: public AITextEditor()
          - id: AITextEditor.createSourceViewer
            excert: "protected ISourceViewer createSourceViewer(Composite parent, IVerticalRuler rul…"
          - id: AITextEditor.createPartControl
            excert: public void createPartControl(Composite parent)
          - id: AITextEditor.installPainter
            excert: private void installPainter(ISourceViewer sourceViewer)
          - id: AITextEditor.dispose
            excert: public void dispose()
          - id: AITextEditor.handleCaretMoved
            excert: private void handleCaretMoved(int offset)
          - id: AITextEditor.getAdapter
            excert: public T getAdapter(Class<T> adapter)
          - id: AITextEditor.refreshOutline
            excert: private void refreshOutline()
          - id: AITextEditor.selectAndRevealNode
            excert: public void selectAndRevealNode(Node node)
          - id: AITextEditor.getInitialWordWrapStatus
            excert: protected boolean getInitialWordWrapStatus()
          - id: AITextEditor.getUpdateManager
            excert: public EditorManager getUpdateManager()
          - id: AITextEditor.baseDirectory
            excert: private Path baseDirectory()
          - id: AITextEditor.ManagerListener
            excert: "private class ManagerListener implements IManagerListener {"
            children:
            - id: AITextEditor.ManagerListener.onDocumentChanged
              excert: "public void onDocumentChanged(IDocument oldDocument, IDocument newDocument)"
            - id: AITextEditor.ManagerListener.onAstUpdated
              excert: public void onAstUpdated(Node node)
          - id: AITextEditor.updateWordWrap
            excert: private void updateWordWrap(IDocument document)
          - id: AITextEditor.updateRulerVisibility
            excert: private void updateRulerVisibility(IDocument document)
          - id: AITextEditor.createLineNumberRulerColumn
            excert: protected IVerticalRulerColumn createLineNumberRulerColumn()
```
/answer d946-86-85 allow
Control Request:
```yaml
id: d946-87-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
    pattern: ^import |SWT\.|MouseWheel|Scroll
    file_include_mask:
    - AITextEditor.java
    limit: 50
  reason: Imports und Scrollbar-Bezüge finden
```
/answer d946-87-0 allow
Control Request:
```yaml
id: d946-88-87
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
        matches:
        - path: AITextEditor.java
          matches:
          - import org.eclipse.jface.text.IDocument;
          - import org.eclipse.jface.text.ITextViewerExtension2;
          - import org.eclipse.jface.text.source.AnnotationPainter;
          - import org.eclipse.jface.text.source.ISourceViewer;
          - import org.eclipse.jface.text.source.IVerticalRuler;
          - import org.eclipse.jface.text.source.IVerticalRulerColumn;
          - import org.eclipse.jface.text.source.SourceViewer;
          - import org.eclipse.swt.SWT;
          - import org.eclipse.swt.custom.StyledText;
          - import org.eclipse.swt.widgets.Composite;
          - import org.eclipse.swt.widgets.Display;
          - import org.eclipse.ui.editors.text.TextEditor;
          - import org.eclipse.ui.texteditor.DefaultMarkerAnnotationAccess;
          - import org.eclipse.ui.views.contentoutline.IContentOutlinePage;
          - import xy.ai.workbench.editor.mdast.nodes.Node;
          - import xy.ai.workbench.editor.outline.MarkdownOutlinePage;
          - import xy.ai.workbench.editor.spellcheck.SpellCheckReconciler;
          - import xy.ai.workbench.editor.spellcheck.SpellingAnnotation;
          - import java.nio.file.Path;
          - import org.eclipse.core.runtime.IPath;
          - import org.eclipse.ui.IEditorInput;
          - import org.eclipse.ui.IFileEditorInput;
          - import org.eclipse.ui.IURIEditorInput;
          - import xy.ai.workbench.editor.drag.IncludeDropSupport;
          - import xy.ai.workbench.editor.intern.OffsetRulerColumn;
          - import xy.ai.workbench.editor.intern.IdleMeasurement;
          - "ISourceViewer sourceViewer = super.createSourceViewer(parent, ruler, styles & ~(SWT.V_SCROLL | SWT.H_SCROLL));"
          - "painter.addTextStyleStrategy(SpellingAnnotation.TYPE, new AnnotationPainter.UnderlineStrategy(SWT.UNDERLINE_SQUIGGLE));"
          - "painter.setAnnotationTypeColor(SpellingAnnotation.TYPE, display.getSystemColor(SWT.COLOR_RED));"
```
/answer d946-88-87 allow
Control Request:
```yaml
id: d946-89-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    ids:
    - AITextEditor.createSourceViewer
    - AITextEditor.createPartControl
    - AITextEditor.dispose
  reason: Methoden lesen
```
/answer d946-89-0 allow
Control Request:
```yaml
id: d946-8a-89
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: AITextEditor.createSourceViewer
          type: MethodDeclaration
          code: |2
              @Override
              protected ISourceViewer createSourceViewer(Composite parent, IVerticalRuler ruler, int styles) {
                ISourceViewer sourceViewer = super.createSourceViewer(parent, ruler, styles & ~(SWT.V_SCROLL | SWT.H_SCROLL));
                manager.addListener(new ManagerListener());
                manager.install(sourceViewer);
                new SpellCheckReconciler(sourceViewer, manager);
                return sourceViewer;
              }
        - id: AITextEditor.createPartControl
          type: MethodDeclaration
          code: |2
              @Override
              public void createPartControl(Composite parent) {
                super.createPartControl(parent);
                installPainter(getSourceViewer());
                if (getSourceViewer().getTextWidget() != null)
                  IdleMeasurement.disable(getSourceViewer().getTextWidget());
                IncludeDropSupport.install(getSourceViewer());
                if (getSourceViewer().getDocument() != null)
                  updateWordWrap(getSourceViewer().getDocument());
                if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
                  widget.addCaretListener(evt -> handleCaretMoved(evt.caretOffset));
              }
        - id: AITextEditor.dispose
          type: MethodDeclaration
          code: |2
              @Override
              public void dispose() {
                manager.uninstall();
                super.dispose();
              }
```
/answer d946-8a-89 allow
ReasoningToken: 1351
Control Request:
```yaml
id: d946-8b-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: TopPixel|TopIndex|ViewportListener|addListener\(SWT\.|getVerticalBar|MouseWheel
    file_include_mask:
    - '*.java'
    limit: 30
  reason: "Prüfen, wie Scrollen/Viewport im Projekt behandelt wird"
```
/answer d946-8b-0 allow
Control Request:
```yaml
id: d946-8c-8b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/view/ClaudeCodeSessionView.java
          matches:
          - "table.addListener(SWT.EraseItem, this::paintSelection);"
        - path: xy/ai/workbench/view/MultiSelectTable.java
          matches:
          - "table.addListener(SWT.Resize, e -> layoutColumns());"
          - "table.addListener(SWT.MouseDown, this::onMouseDown);"
          - "table.addListener(SWT.KeyDown, this::onKeyDown);"
          - "table.addListener(SWT.Selection, this::onNativeSelection);"
          - "table.addListener(SWT.MouseUp, e -> dropNativeSelectionLater());"
        - path: xy/ai/workbench/view/approver/AutoApprovePanel.java
          matches:
          - "menu.addListener(SWT.Hide, e -> display.asyncExec(menu::dispose));"
          - "item.addListener(SWT.Selection, e -> {"
        - path: xy/ai/workbench/view/explorer/FilteredFilesEditDialog.java
          matches:
          - "rootList.addListener(SWT.Selection, event -> validate());"
          - "nameText.addListener(SWT.Modify, event -> validate());"
          - "patternText.addListener(SWT.Modify, event -> validate());"
          - "button.addListener(SWT.Selection, event -> action.run());"
        - path: xy/ai/workbench/view/explorer/MarkdownHistorySettingsTab.java
          matches:
          - "spinner.addListener(SWT.Modify, event -> setter.accept(spinner.getSelection()));"
        - path: xy/ai/workbench/view/explorer/ProvidersTab.java
          matches:
          - "button.addListener(SWT.Selection, event -> action.run());"
        - path: xy/ai/workbench/view/session/EditTab.java
          matches:
          - int top = instructionEdit.getTopIndex();
          - instructionEdit.setTopIndex(top);
        - path: xy/ai/workbench/view/session/InputsTable.java
          matches:
          - "table.addListener(SWT.Selection, e -> {"
```
/answer d946-8c-8b allow
ReasoningToken: 771
Control Request:
```yaml
id: d946-8d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
    pattern: class OffsetRulerColumn|extends|redraw|Viewport
    file_include_mask:
    - OffsetRulerColumn.java
    limit: 20
  reason: Ruler-Synchronisation beim Scrollen prüfen
```
/answer d946-8d-0 allow
Control Request:
```yaml
id: d946-8e-8d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
        matches:
        - path: intern/OffsetRulerColumn.java
          matches:
          - "public class OffsetRulerColumn extends LineNumberRulerColumn {"
```
/answer d946-8e-8d allow
Control Request:
```yaml
id: d946-8f-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    id: AITextEditor.createPartControl
    old_text: |2-
            widget.addCaretListener(evt -> handleCaretMoved(evt.caretOffset));
        }
    new_text: |2-
            widget.addCaretListener(evt -> handleCaretMoved(evt.caretOffset));
          if (getSourceViewer() != null && getSourceViewer().getTextWidget() instanceof StyledText widget)
            widget.addListener(SWT.MouseWheel, evt -> handleMouseWheel(widget, evt));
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
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    id: AITextEditor.eiO9HI|LJXcQ0
    old_text: private static final int LIMIT = 512 * 1024;
    new_text: |-
      private static final int LIMIT = 512 * 1024;
        private static final int WHEEL_SCROLL_LINES = 3;
    addImport:
    - import org.eclipse.swt.widgets.Event;
  reason: Mausrad-Handler (3 Zeilen pro Rastung) im Editor registrieren
```
/answer d946-8f-0 allow
ReasoningToken: 565
Control Request:
```yaml
id: d946-90-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: build
  reason: Kompilierung prüfen
```
/answer d946-90-0 allow
Control Request:
```yaml
id: d946-91-90
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (440 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261205-211119.log)
```
/answer d946-91-90 allow
Result Stats: id=c35fc7bb-b99d-44dc-91bc-4b3ec8e70b88, total: 21215, in: 14, out: 5480, reason: 0, read: 60925, write: 15721, start: 1796501479417, end: 1796501485389, time: 5923, total: 55202, io: 0, control: 49, sent: 0, recv: 150
Ich habe in `AITextEditor.java` einen eigenen Mausrad-Handler ergänzt. Der Build läuft durch. Gescrollt oder getestet habe ich im Editor noch nicht, das musst du einmal selbst ausprobieren.

- **Handler:** In `createPartControl` hängt ein `SWT.MouseWheel`-Listener am `StyledText`. Pro Rastung scrollt er 3 Zeilen nach oben oder unten. Die Konstante dafür heißt `WHEEL_SCROLL_LINES`.
- **Scroll-Methode:** Er scrollt pixelgenau mit `setTopPixel` und der Zeilenhöhe. Dadurch zählen bei aktivem Word-Wrap die sichtbaren Zeilen, nicht die logischen. `setTopPixel` begrenzt den Wert selbst auf Anfang und Ende des Textes.
- **Schrittweite:** Es zählt nur die Richtung (`signum`), nicht `event.count`. Jede Rastung scrollt also gleich weit. Bei Touchpads oder hochauflösenden Mäusen mit kleinen Werten scrollt dadurch jedes Event 3 Zeilen.
- **Modifier:** Mit Strg, Umschalt oder Alt greift der Handler nicht ein. Diese Kombinationen bleiben für Zoom oder andere Funktionen frei.

Es kann sein, dass sich die Zeilennummern-Spalte (`OffsetRulerColumn`) beim Mausrad-Scrollen nicht mitbewegt. Ich konnte nicht prüfen, ob `TextViewer` den Viewport-Wechsel ohne Scrollbar meldet. Falls die Spalte hinterherhinkt, kann ich den Handler umbauen. Er würde dann zusätzlich `viewer.setTopIndex(...)` aufrufen, um die Viewport-Listener auszulösen.
