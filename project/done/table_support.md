Ich benötige im `/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java` ein kaskadiertes Untermenü "Markdown" mit zwei Einträgen; "Format Table" und "Table to list".

Der User soll im Editor eine Selektion treffen die eine Markdown Tabelle enthält.

- Die Aktion "Format Table" soll die Tabelle einlesen und neu Formatieren; hauptsächlich dafür bestimmt das sich Spaltenbreiten ändern.
- Die Aktion  "Table to list" soll die Tabelle parsen und ein Listenformat umwandeln; hauptsächlich dafür bestimmt Tabellen ganz zu ersetzen mit einem alternativen Format das besser umbricht.
- Die Selektion wird ersetzt

[include](/home/user/xyan/xy.ai.workbench/project/index.md)

`/home/user/xyan/xy.ai.workbench/plugin.xml`
SystemInit:  id=23437dc5-474b-4598-9ecd-c4b8418ee036, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 3d21-35-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
  reason: Outline the editor class to find where context menu actions are defined
```
/answer 3d21-35-0 allow
Control Request:
```yaml
id: 3d21-36-35
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: kLhekr|dvfcIZ
          excert: import org.eclipse.jface.text.IDocument;
        - id: TcmSzB|hhUCt1
          excert: import org.eclipse.ui.IEditorInput;
        - id: AITextEditor
          excert: "public class AITextEditor extends TextEditor {"
          children:
          - id: AITextEditor.eiO9HI|7vL7DE
            excert: private static final int RULER_MAX_FILESIZE = 512 * 1024;
          - id: AITextEditor.AITextEditor
            excert: public AITextEditor()
          - id: AITextEditor.createSourceViewer
            excert: "protected ISourceViewer createSourceViewer(Composite parent, IVerticalRuler rul…"
          - id: AITextEditor.createPartControl
            excert: public void createPartControl(Composite parent)
          - id: AITextEditor.handleMouseWheel
            excert: "private void handleMouseWheel(StyledText widget, Event evt)"
          - id: AITextEditor.installPainter
            excert: private void installPainter(ISourceViewer sourceViewer)
          - id: AITextEditor.dispose
            excert: public void dispose()
          - id: AITextEditor.handleCaretMoved
            excert: private void handleCaretMoved(int offset)
          - id: AITextEditor.getAdapter
            excert: public T getAdapter(Class<T> adapter)
          - id: AITextEditor.tokenFactor
            excert: private TokenFactorTracker tokenFactor()
            docstring: "Created on first use: the ruler column and the first document input are set up …"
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
          - id: AITextEditor.absoluteFilePath
            excert: private String absoluteFilePath()
          - id: AITextEditor.ManagerListener
            excert: "private class ManagerListener implements IManagerListener {"
            children:
            - id: AITextEditor.ManagerListener.onDocumentChanged
              excert: "public void onDocumentChanged(IDocument oldDocument, IDocument newDocument)"
            - id: AITextEditor.ManagerListener.onAstUpdated
              excert: public void onAstUpdated(Node node)
          - id: AITextEditor.updateOverviewRulerVisibility
            excert: private void updateOverviewRulerVisibility(IDocument document)
          - id: AITextEditor.createLineNumberRulerColumn
            excert: protected IVerticalRulerColumn createLineNumberRulerColumn()
```
/answer 3d21-36-35 allow
Control Request:
```yaml
id: 3d21-37-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
    pattern: MenuManager|IMenuListener|Action\(|addMenuListener|editorContextMenuAboutToShow
    file_include_mask:
    - '*.java'
    intent: survey
  reason: Look for existing menu/action contributions
```
/answer 3d21-37-0 allow
Control Request:
```yaml
id: 3d21-38-37
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor
        matches:
        - path: AISessionEditorContributor.java
          notice: 2 additional matches hidden
          matches:
          - import org.eclipse.jface.action.IMenuManager;
          - "protected IAction getAction(ITextEditor editor, String actionID) {"
          - "return (editor == null ? null : editor.getAction(actionID));"
          - "getAction(editor, ITextEditorActionConstants.DELETE));"
          - "getAction(editor, ITextEditorActionConstants.UNDO));"
          - "getAction(editor, ITextEditorActionConstants.REDO));"
          - "getAction(editor, ITextEditorActionConstants.CUT));"
          - "getAction(editor, ITextEditorActionConstants.COPY));"
          - "getAction(editor, ITextEditorActionConstants.PASTE));"
          - "getAction(editor, ITextEditorActionConstants.SELECT_ALL));"
          - "getAction(editor, ITextEditorActionConstants.FIND));"
          - "getAction(editor, IDEActionFactory.BOOKMARK.getId()));"
          - "sampleAction = new Action() {"
        - path: outline/MarkdownOutlinePage.java
          notice: 3 additional matches hidden
          matches:
          - createFilterAction();
          - "private void createFilterAction() {"
        warnings:
        - "Limit of 15 matches reached (total 20); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
```
/answer 3d21-38-37 allow
Control Request:
```yaml
id: 3d21-39-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
  reason: Read the full editor class source
```
/answer 3d21-39-0 allow
Control Request:
```yaml
id: 3d21-3a-39
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: kLhekr|dvfcIZ
          excert: import org.eclipse.jface.text.IDocument;
        - id: TcmSzB|hhUCt1
          excert: import org.eclipse.ui.IEditorInput;
        - id: AITextEditor
          excert: "public class AITextEditor extends TextEditor {"
          children:
          - id: AITextEditor.eiO9HI|7vL7DE
            excert: private static final int RULER_MAX_FILESIZE = 512 * 1024;
          - id: AITextEditor.AITextEditor
            excert: public AITextEditor()
          - id: AITextEditor.createSourceViewer
            excert: "protected ISourceViewer createSourceViewer(Composite parent, IVerticalRuler rul…"
          - id: AITextEditor.createPartControl
            excert: public void createPartControl(Composite parent)
          - id: AITextEditor.handleMouseWheel
            excert: "private void handleMouseWheel(StyledText widget, Event evt)"
          - id: AITextEditor.installPainter
            excert: private void installPainter(ISourceViewer sourceViewer)
          - id: AITextEditor.dispose
            excert: public void dispose()
          - id: AITextEditor.handleCaretMoved
            excert: private void handleCaretMoved(int offset)
          - id: AITextEditor.getAdapter
            excert: public T getAdapter(Class<T> adapter)
          - id: AITextEditor.tokenFactor
            excert: private TokenFactorTracker tokenFactor()
            docstring: "Created on first use: the ruler column and the first document input are set up …"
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
          - id: AITextEditor.absoluteFilePath
            excert: private String absoluteFilePath()
          - id: AITextEditor.ManagerListener
            excert: "private class ManagerListener implements IManagerListener {"
            children:
            - id: AITextEditor.ManagerListener.onDocumentChanged
              excert: "public void onDocumentChanged(IDocument oldDocument, IDocument newDocument)"
            - id: AITextEditor.ManagerListener.onAstUpdated
              excert: public void onAstUpdated(Node node)
          - id: AITextEditor.updateOverviewRulerVisibility
            excert: private void updateOverviewRulerVisibility(IDocument document)
          - id: AITextEditor.createLineNumberRulerColumn
            excert: protected IVerticalRulerColumn createLineNumberRulerColumn()
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java instead."
```
/answer 3d21-3a-39 allow
Control Request:
```yaml
id: 3d21-3b-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: "AITextEditor|[Tt]able"
    file_include_mask:
    - plugin.xml
    - MANIFEST.MF
    intent: survey
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: class \w*Table\w*
    file_include_mask:
    - '*.java'
    intent: survey
  reason: Check for existing markdown table utilities and plugin.xml editor definition
```
/answer 3d21-3b-0 allow
Control Request:
```yaml
id: 3d21-3c-3b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/view/MultiSelectTable.java
          matches:
          - "public class MultiSelectTable implements Clearable {"
        - path: xy/ai/workbench/view/session/InputsTable.java
          matches:
          - "public class InputsTable implements InputSelection {"
```
/answer 3d21-3c-3b allow
ReasoningToken: 27
Control Request:
```yaml
id: 3d21-3d-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    node_type: import|ImportDeclaration
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    name: AITextEditor.createPartControl
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    name: AITextEditor.AITextEditor
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    name: AITextEditor.getInitialWordWrapStatus
  reason: "Read imports, constructor, createPartControl, and the class header of the editor"
```
/answer 3d21-3d-0 allow
Control Request:
```yaml
id: 3d21-3e-3d
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: kLhekr|dvfcIZ
          type: ImportGroup
          code: |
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
        - id: TcmSzB|hhUCt1
          type: ImportGroup
          code: |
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
            import org.eclipse.jface.text.IPainter;
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes: no match
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes: no match
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes: no match
```
/answer 3d21-3e-3d allow
Control Request:
```yaml
id: 3d21-3f-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    ids:
    - AITextEditor.createPartControl
    - AITextEditor.getInitialWordWrapStatus
    - AITextEditor.dispose
  reason: Read method bodies needed to decide insertion points
```
/answer 3d21-3f-0 allow
Control Request:
```yaml
id: 3d21-40-3f
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
        nodes:
        - id: AITextEditor.createPartControl
          type: MethodDeclaration
          code: |2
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
        - id: AITextEditor.getInitialWordWrapStatus
          type: MethodDeclaration
          code: |2
              @Override
              protected boolean getInitialWordWrapStatus() {
                return true;
              }
        - id: AITextEditor.dispose
          type: MethodDeclaration
          code: |2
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
```
/answer 3d21-40-3f allow
ReasoningToken: 5544
Control Request:
```yaml
id: 3d21-41-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/MarkdownTables.java
    source: |
      package xy.ai.workbench.editor;

      import java.util.ArrayList;
      import java.util.List;
      import java.util.function.Function;
      import java.util.regex.Pattern;

      /**
       * Text based handling of GitHub flavoured Markdown tables inside arbitrary
       * text, e.g. an editor selection. Everything outside of tables is kept as is.
       */
      public final class MarkdownTables {

        private enum Align { NONE, LEFT, RIGHT, CENTER }

        private record Table(String indent, List<String> header, List<Align> aligns, List<List<String>> rows) {
          int columns() {
            int columns = Math.max(header.size(), aligns.size());
            for (List<String> row : rows)
              columns = Math.max(columns, row.size());
            return columns;
          }

          String cell(List<String> row, int column) {
            return column < row.size() ? row.get(column) : "";
          }

          Align align(int column) {
            return column < aligns.size() ? aligns.get(column) : Align.NONE;
          }
        }

        private static final Pattern DELIMITER_CELL = Pattern.compile(":?-+:?");
        private static final int MIN_WIDTH = 3;

        private MarkdownTables() {
        }

        public static boolean containsTable(String text) {
          if (text == null || text.isEmpty())
            return false;
          boolean[] found = { false };
          rewrite(text, "\n", table -> {
            found[0] = true;
            return List.of();
          });
          return found[0];
        }

        /** Reformats all tables in the text so that the columns are aligned. */
        public static String format(String text, String eol) {
          return rewrite(text, eol, MarkdownTables::formatTable);
        }

        /** Replaces all tables in the text with a nested bullet list. */
        public static String toList(String text, String eol) {
          return rewrite(text, eol, MarkdownTables::listTable);
        }

        private static String rewrite(String text, String eol, Function<Table, List<String>> renderer) {
          String[] lines = text.split("\\R", -1);
          List<String> out = new ArrayList<>();
          int i = 0;
          while (i < lines.length) {
            Table table = parseTable(lines, i);
            if (table == null) {
              out.add(lines[i++]);
              continue;
            }
            out.addAll(renderer.apply(table));
            i += 2 + table.rows().size();
          }
          return String.join(eol, out);
        }

        private static Table parseTable(String[] lines, int start) {
          if (start + 1 >= lines.length)
            return null;
          List<Align> aligns = parseDelimiter(lines[start + 1]);
          List<String> header = aligns == null ? null : splitRow(lines[start]);
          if (header == null || header.size() != aligns.size())
            return null;
          List<List<String>> rows = new ArrayList<>();
          for (int i = start + 2; i < lines.length && !lines[i].isBlank(); i++) {
            List<String> row = splitRow(lines[i]);
            if (row == null)
              break;
            rows.add(row);
          }
          String line = lines[start];
          String indent = line.substring(0, line.length() - line.stripLeading().length());
          return new Table(indent, header, aligns, rows);
        }

        private static List<Align> parseDelimiter(String line) {
          List<String> cells = splitRow(line);
          if (cells == null || cells.isEmpty())
            return null;
          List<Align> aligns = new ArrayList<>();
          for (String cell : cells) {
            if (!DELIMITER_CELL.matcher(cell).matches())
              return null;
            boolean left = cell.startsWith(":");
            boolean right = cell.endsWith(":");
            aligns.add(left && right ? Align.CENTER : left ? Align.LEFT : right ? Align.RIGHT : Align.NONE);
          }
          return aligns;
        }

        /** Returns the trimmed cells, or null if the line has no unescaped pipe. */
        private static List<String> splitRow(String line) {
          String s = line.strip();
          List<String> cells = new ArrayList<>();
          StringBuilder cell = new StringBuilder();
          boolean separated = false;
          boolean endsWithSeparator = false;
          for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c == '\\' && i + 1 < s.length() && s.charAt(i + 1) == '|') {
              cell.append("\\|");
              i++;
            } else if (c == '|') {
              separated = true;
              endsWithSeparator = i == s.length() - 1;
              cells.add(cell.toString().strip());
              cell.setLength(0);
            } else {
              cell.append(c);
            }
          }
          if (!separated)
            return null;
          if (!endsWithSeparator)
            cells.add(cell.toString().strip());
          if (s.startsWith("|"))
            cells.remove(0);
          return cells;
        }

        private static List<String> formatTable(Table table) {
          int columns = table.columns();
          int[] widths = new int[columns];
          for (int c = 0; c < columns; c++) {
            int width = Math.max(MIN_WIDTH, width(table.cell(table.header(), c)));
            for (List<String> row : table.rows())
              width = Math.max(width, width(table.cell(row, c)));
            widths[c] = width;
          }

          List<String> out = new ArrayList<>();
          out.add(formatRow(table, table.header(), widths));
          StringBuilder delimiter = new StringBuilder(table.indent()).append('|');
          for (int c = 0; c < columns; c++)
            delimiter.append(' ').append(delimiterCell(table.align(c), widths[c])).append(" |");
          out.add(delimiter.toString());
          for (List<String> row : table.rows())
            out.add(formatRow(table, row, widths));
          return out;
        }

        private static String formatRow(Table table, List<String> row, int[] widths) {
          StringBuilder sb = new StringBuilder(table.indent()).append('|');
          for (int c = 0; c < widths.length; c++)
            sb.append(' ').append(pad(table.cell(row, c), widths[c], table.align(c))).append(" |");
          return sb.toString();
        }

        private static String delimiterCell(Align align, int width) {
          return switch (align) {
            case LEFT -> ":" + "-".repeat(width - 1);
            case RIGHT -> "-".repeat(width - 1) + ":";
            case CENTER -> ":" + "-".repeat(width - 2) + ":";
            case NONE -> "-".repeat(width);
          };
        }

        private static String pad(String cell, int width, Align align) {
          int extra = width - width(cell);
          return switch (align) {
            case RIGHT -> " ".repeat(extra) + cell;
            case CENTER -> " ".repeat(extra / 2) + cell + " ".repeat(extra - extra / 2);
            default -> cell + " ".repeat(extra);
          };
        }

        private static int width(String s) {
          return s.codePointCount(0, s.length());
        }

        private static List<String> listTable(Table table) {
          int columns = table.columns();
          List<String> out = new ArrayList<>();
          for (List<String> row : table.rows()) {
            List<String> details = new ArrayList<>();
            for (int c = 1; c < columns; c++) {
              String value = unescape(table.cell(row, c));
              if (!value.isEmpty())
                details.add(label(table, c) + ": " + value);
            }
            String first = unescape(table.cell(row, 0));
            String title;
            if (first.isEmpty())
              title = details.isEmpty() ? null : details.remove(0);
            else
              title = details.isEmpty() ? first : "**" + first + "**";
            if (title == null)
              continue;
            out.add(table.indent() + "- " + title);
            for (String detail : details)
              out.add(table.indent() + "  - " + detail);
          }
          return out;
        }

        private static String label(Table table, int column) {
          String label = unescape(table.cell(table.header(), column));
          return label.isEmpty() ? "Column " + (column + 1) : label;
        }

        private static String unescape(String cell) {
          return cell.replace("\\|", "|");
        }
      }
  reason: "Create the Markdown table helper (parse, format, convert to list)"
```
/answer 3d21-41-0 allow
ReasoningToken: 93
ReasoningToken: 115
Control Request:
```yaml
id: 3d21-42-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/AITextEditor.java
    id: AITextEditor.getInitialWordWrapStatus
    position: after
    source: |2+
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

    addImport:
    - import java.util.function.BiFunction;
    - import org.eclipse.jface.action.Action;
    - import org.eclipse.jface.action.IMenuManager;
    - import org.eclipse.jface.action.MenuManager;
    - import org.eclipse.jface.text.BadLocationException;
    - import org.eclipse.jface.text.ITextSelection;
    - import org.eclipse.jface.text.TextUtilities;
    - import org.eclipse.ui.texteditor.ITextEditorActionConstants;
  reason: Add the Markdown submenu with the two table actions to the editor context menu
```
/answer 3d21-42-0 allow
Control Request:
```yaml
id: 3d21-43-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: runBuild
  reason: Verify that the new code compiles
```
/answer 3d21-43-0 allow
Control Request:
```yaml
id: 3d21-44-43
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (464 classes in /home/user/xyan/xy.ai.workbench/.bin)
```
/answer 3d21-44-43 allow
Result Stats: id=23437dc5-474b-4598-9ecd-c4b8418ee036, total: 39413, in: 18, out: 13815, read: 124750, write: 25580, start: 1798193446251, end: 1798193453802, time: 7485, total: 103086, control: 66, recv: 204
Der Editor hat jetzt im Kontextmenü ein Untermenü „Markdown“ mit „Format Table“ und „Table to list“. Der Build läuft durch. Ich habe die Aktionen im laufenden Editor nicht ausprobiert und keine Tests angelegt.

**Verhalten**
- Beide Einträge sind nur aktiv, wenn der Editor beschreibbar ist und die Selektion mindestens eine Markdown-Tabelle enthält. Eine Tabelle besteht aus einer Kopfzeile, einer Trennzeile wie `|---|:--:|` und den folgenden Zeilen mit `|`.
- Die Selektion wird in einem Schritt ersetzt, also ein Undo. Danach bleibt der neue Text markiert. Text außerhalb der Tabellen bleibt unverändert, und mehrere Tabellen in einer Selektion werden alle umgewandelt.
- **Format Table** richtet die Spaltenbreiten an der jeweils breitesten Zelle aus (mindestens 3 Zeichen). Die Ausrichtung (`:---`, `:-:`, `---:`) bleibt erhalten, ebenso die Einrückung. Fehlende Zellen werden mit leeren Zellen aufgefüllt.
- **Table to list** macht aus jeder Datenzeile einen Listeneintrag. Die erste Spalte ist der Titel, die übrigen Spalten stehen als Unterpunkte `Spaltenname: Wert`. Das sieht so aus:

  ```
  - **Zelle 1**
    - Spalte 2: Wert
    - Spalte 3: Wert
  ```

  Leere Zellen werden ausgelassen. Ist die erste Zelle leer, rückt der erste Unterpunkt an die Titelstelle. Hat eine Zeile nur den Titel, steht er ohne Fettdruck da. Bei leerem Spaltennamen heißt die Spalte „Column N“. Maskierte Pipes (`\|`) werden dabei zu `|`.

**Geändert**
- `AITextEditor.java`: neue Methoden `editorContextMenuAboutToShow`, `selectedText`, `tableAction` und `replaceSelection`. Das Untermenü hängt in der Gruppe `group.edit`.
- Neu: `src/xy/ai/workbench/editor/MarkdownTables.java` mit der Logik zum Erkennen, Formatieren und Umwandeln. Sie arbeitet rein auf dem Text und lässt sich ohne Editor testen.

**Einschränkungen**
- Die Spaltenbreite zählt Codepoints, breite Zeichen (z. B. CJK oder Emoji) werden also nicht doppelt gerechnet.
- Tabellen in Blockquotes (`> | a | b |`) werden nicht erkannt.

`plugin.xml` musste ich nicht ändern, weil das Menü im Code aufgebaut wird.
