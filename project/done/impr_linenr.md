Der Ruler für das Rendern der Zeilennummern ist recht praktikabel. Ich will ihn ausbauen.

Ich möchte, das eine weitere Metrik gerendert wird: die geschätzte Tokenanzahl
Die geschätzte Tokenanzahl ist der Byteoffset geteilt durch den Faktor 1,25 geteilt ebenso um 1000. Ausgegeben wird ebenso nur alle 1000 Token.
Im Ergebnis sollen so zwei Metriken alle 1000 Einheiten eine Zahl rendern. Überlappen beide hat die Tokenmetrik Priorität.

`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java`

[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=c64870eb-b2c3-4e4b-bb82-9fafd75125ae, cwd=/home/user/xyan/xy.ai.workbench, model=claude-opus-5-5
ReasoningToken: 10
Control Request:
```yaml
id: 1bbb-68-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    node_type: CompilationUnit|program
  reason: "Aktuelle Implementierung des OffsetRulerColumn lesen, um die Token-Metrik zu ergänzen"
```
/answer 1bbb-68-0 allow
Control Request:
```yaml
id: 1bbb-6a-68
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes: []
```
/answer 1bbb-6a-68 allow
Control Request:
```yaml
id: 1bbb-6e-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
  reason: Struktur der Datei OffsetRulerColumn.java ermitteln
```
/answer 1bbb-6e-0 allow
Control Request:
```yaml
id: 1bbb-70-6e
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: DflYUB|iqhUCz
          excert: import org.eclipse.jface.text.IDocument;
        - id: OffsetRulerColumn
          excert: "/**  * Ruler column that labels every {"
          docstring: "Ruler column that labels every {@link #INTERVAL} characters instead of every"
          children:
          - id: OffsetRulerColumn.uV2Tst|XicyjU
            excert: public static final int INTERVAL = 1000;
          - id: OffsetRulerColumn.computeNumberOfDigits
            excert: protected int computeNumberOfDigits()
          - id: OffsetRulerColumn.paintLine
            excert: "protected void paintLine(int line, int y, int lineHeight, GC gc, Display displa…"
          - id: OffsetRulerColumn.toModelOffset
            excert: "private static int toModelOffset(ITextViewer viewer, int widgetOffset)"
```
/answer 1bbb-70-6e allow
Control Request:
```yaml
id: 1bbb-72-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
  reason: Vollständigen Quelltext der Klasse lesen
```
/answer 1bbb-72-0 allow
Control Request:
```yaml
id: 1bbb-74-72
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: DflYUB|iqhUCz
          excert: import org.eclipse.jface.text.IDocument;
        - id: OffsetRulerColumn
          excert: "/**  * Ruler column that labels every {"
          docstring: "Ruler column that labels every {@link #INTERVAL} characters instead of every"
          children:
          - id: OffsetRulerColumn.uV2Tst|XicyjU
            excert: public static final int INTERVAL = 1000;
          - id: OffsetRulerColumn.computeNumberOfDigits
            excert: protected int computeNumberOfDigits()
          - id: OffsetRulerColumn.paintLine
            excert: "protected void paintLine(int line, int y, int lineHeight, GC gc, Display displa…"
          - id: OffsetRulerColumn.toModelOffset
            excert: "private static int toModelOffset(ITextViewer viewer, int widgetOffset)"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java instead."
```
/answer 1bbb-74-72 allow
Control Request:
```yaml
id: 1bbb-79-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    ids:
    - DflYUB|iqhUCz
    - OffsetRulerColumn
  reason: Vollständigen Quelltext der Klasse und Imports lesen
```
/answer 1bbb-79-0 allow
Control Request:
```yaml
id: 1bbb-7a-79
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes:
        - id: DflYUB|iqhUCz
          type: ImportGroup
          code: |
            import org.eclipse.jface.text.IDocument;
            import org.eclipse.jface.text.ITextViewer;
            import org.eclipse.jface.text.ITextViewerExtension5;
            import org.eclipse.jface.text.JFaceTextUtil;
            import org.eclipse.jface.text.source.LineNumberRulerColumn;
            import org.eclipse.swt.custom.StyledText;
            import org.eclipse.swt.graphics.FontMetrics;
            import org.eclipse.swt.graphics.GC;
            import org.eclipse.swt.graphics.Point;
            import org.eclipse.swt.widgets.Display;
        - id: OffsetRulerColumn
          type: ClassOrInterfaceDeclaration
          excert: "/**  * Ruler column that labels every {"
          docstring: "Ruler column that labels every {@link #INTERVAL} characters instead of every"
          children:
          - id: OffsetRulerColumn.uV2Tst|XicyjU
            type: StatementGroup
            code: |2
                public static final int INTERVAL = 1000;
          - id: OffsetRulerColumn.computeNumberOfDigits
            type: MethodDeclaration
            code: |2
                @Override
                protected int computeNumberOfDigits() {
                  IDocument document = getParentRuler().getTextViewer().getDocument();
                  int max = document == null ? 0 : document.getLength() / INTERVAL;
                  return Math.max(2, Integer.toString(max).length());
                }
          - id: OffsetRulerColumn.paintLine
            type: MethodDeclaration
            code: |2
                @Override
                protected void paintLine(int line, int y, int lineHeight, GC gc, Display display) {
                  ITextViewer viewer = getParentRuler().getTextViewer();
                  StyledText widget = viewer.getTextWidget();
                  int widgetLine = JFaceTextUtil.modelLineToWidgetLine(viewer, line);
                  if (widgetLine < 0 || widgetLine >= widget.getLineCount())
                    return;
                  int widgetStart = widget.getOffsetAtLine(widgetLine);
                  int widgetEnd = widgetLine + 1 < widget.getLineCount() ? widget.getOffsetAtLine(widgetLine + 1) : widget.getCharCount() + 1;
                  int start = toModelOffset(viewer, widgetStart);
                  int end = toModelOffset(viewer, widgetEnd);
                  if (start < 0 || end < 0)
                    return;
                  int mark = Math.max(INTERVAL, (start + INTERVAL - 1) / INTERVAL * INTERVAL);
                  if (mark >= end)
                    return;
                  String label = Integer.toString(mark / INTERVAL);
                  Point extent = gc.stringExtent(label);
                  FontMetrics fm = gc.getFontMetrics();
                  int bias = Math.max(0, widget.getBaseline(widgetStart) - (fm.getAscent() + fm.getLeading()));
                  int x = Math.max(0, getWidth() - extent.x);
                  gc.drawString(label, x, y + bias + widget.getLineVerticalIndent(widgetLine), true);
                }
          - id: OffsetRulerColumn.toModelOffset
            type: MethodDeclaration
            code: |2
                private static int toModelOffset(ITextViewer viewer, int widgetOffset) {
                  if (viewer instanceof ITextViewerExtension5 ext)
                    return ext.widgetOffset2ModelOffset(widgetOffset);
                  return widgetOffset;
                }
```
/answer 1bbb-7a-79 allow
ReasoningToken: 916
Control Request:
```yaml
id: 1bbb-80-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern
    file_include_mask:
    - OffsetRulerColumn.java
    pattern: ^(package| \*|/\*\*|public class)
    intent: retrieve_context
    limit: 30
  reason: Javadoc und Klassenkopf von OffsetRulerColumn lesen (für Dokumentationsanpassung)
```
/answer 1bbb-80-0 allow
Control Request:
```yaml
id: 1bbb-81-80
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern
        matches:
        - path: OffsetRulerColumn.java
          nodes:
          - id: OffsetRulerColumn
            matches:
            - "public class OffsetRulerColumn extends LineNumberRulerColumn {"
          matches:
          - lineno: 1
            match: package xy.ai.workbench.editor.intern;
          - lineno: 14
            match: /**
          - lineno: 15
            match: "* Ruler column that labels every {@link #INTERVAL} characters instead of every"
          - lineno: 16
            match: "* line. The label {@code n} is drawn next to the line containing the character"
          - lineno: 17
            match: "* at offset {@code n * INTERVAL}. Needs no line information of the document."
          - lineno: 18
            match: '*/'
```
/answer 1bbb-81-80 allow
Thinking:
Ich habe die Klasse gelesen: 1000 Token entsprechen 1250 Zeichen-Offsets. Ich prüfe jetzt pro Zeile zuerst auf Token-Marken, zeichne die Offset-Marke nur, wenn keine da ist, und nehme für Token-Labels eine andere Farbe.


ReasoningToken: 159
Control Request:
```yaml
id: 1bbb-86-0
tool: ast_edit
arguments:
  edit_marks:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn
    start_marker: '* Ruler column that labels'
    end_marker: Needs no line information of the document.
    content: |-
      * Ruler column that labels every {@link #INTERVAL} characters instead of every
       * line. The label {@code n} is drawn next to the line containing the character
       * at offset {@code n * INTERVAL}. Needs no line information of the document.
       * <p>
       * Additionally the estimated token count is labeled every {@link #INTERVAL}
       * tokens, estimated as {@code offset / TOKEN_FACTOR}. The token label
       * {@code n} is drawn next to the line containing offset
       * {@code n * INTERVAL * TOKEN_FACTOR} in a distinct color. If both metrics fall
       * on the same line, the token label takes precedence.
  replace:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.uV2Tst|XicyjU
    source: |2
        public static final int INTERVAL = 1000;

        /** Estimated characters per token. */
        public static final double TOKEN_FACTOR = 1.25;

        /** Offset distance between two token labels ({@code INTERVAL * TOKEN_FACTOR}). */
        private static final int TOKEN_INTERVAL = (int) Math.round(INTERVAL * TOKEN_FACTOR);
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    id: OffsetRulerColumn.paintLine
    source: |2
        @Override
        protected void paintLine(int line, int y, int lineHeight, GC gc, Display display) {
          ITextViewer viewer = getParentRuler().getTextViewer();
          StyledText widget = viewer.getTextWidget();
          int widgetLine = JFaceTextUtil.modelLineToWidgetLine(viewer, line);
          if (widgetLine < 0 || widgetLine >= widget.getLineCount())
            return;
          int widgetStart = widget.getOffsetAtLine(widgetLine);
          int widgetEnd = widgetLine + 1 < widget.getLineCount() ? widget.getOffsetAtLine(widgetLine + 1) : widget.getCharCount() + 1;
          int start = toModelOffset(viewer, widgetStart);
          int end = toModelOffset(viewer, widgetEnd);
          if (start < 0 || end < 0)
            return;

          String label;
          boolean token;
          int tokenMark = firstMark(start, TOKEN_INTERVAL);
          if (tokenMark < end) {
            label = Integer.toString(tokenMark / TOKEN_INTERVAL);
            token = true;
          } else {
            int mark = firstMark(start, INTERVAL);
            if (mark >= end)
              return;
            label = Integer.toString(mark / INTERVAL);
            token = false;
          }

          Point extent = gc.stringExtent(label);
          FontMetrics fm = gc.getFontMetrics();
          int bias = Math.max(0, widget.getBaseline(widgetStart) - (fm.getAscent() + fm.getLeading()));
          int x = Math.max(0, getWidth() - extent.x);
          Color previous = gc.getForeground();
          if (token)
            gc.setForeground(display.getSystemColor(SWT.COLOR_LINK_FOREGROUND));
          try {
            gc.drawString(label, x, y + bias + widget.getLineVerticalIndent(widgetLine), true);
          } finally {
            gc.setForeground(previous);
          }
        }

        /** Smallest positive multiple of {@code interval} that is {@code >= start}. */
        private static int firstMark(int start, int interval) {
          return Math.max(interval, (start + interval - 1) / interval * interval);
        }
    addImport:
    - import org.eclipse.swt.SWT;
    - import org.eclipse.swt.graphics.Color;
  reason: "Token-Metrik (Offset / 1,25 / 1000) im Ruler ergänzen, mit Priorität vor der Offset-Metrik"
```
/answer 1bbb-86-0 allow
Control Request:
```yaml
id: 1bbb-88-86
result:
  structuredContent:
    replace:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        id: OffsetRulerColumn.uV2Tst|XicyjU
        new_id: OffsetRulerColumn.HwPfKP|09tILe
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        id: OffsetRulerColumn.paintLine
        new_id: OffsetRulerColumn.paintLine
        imports:
          added:
          - import org.eclipse.swt.SWT;
          - import org.eclipse.swt.graphics.Color;
    edit_marks:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        id: OffsetRulerColumn
        error: Start marker not found in node.
        reason: not_found
        position: start
        next_step: reread_node
```
/answer 1bbb-88-86 allow
Text:
 Code-Änderungen sind drin. Nur die Javadoc-Anpassung ist fehlgeschlagen, weil der Kommentar nicht zum Klassenknoten gehört. Ich versuche es noch einmal ohne Knotenbezug.
ReasoningToken: 59
Control Request:
```yaml
id: 1bbb-89-0
tool: ast_edit
arguments:
  edit_marks:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    start_marker: Ruler column that labels
    end_marker: line information of the document.
    content: |-
      Ruler column that labels every {@link #INTERVAL} characters instead of every
       * line. The label {@code n} is drawn next to the line containing the character
       * at offset {@code n * INTERVAL}. Needs no line information of the document.
       * <p>
       * Additionally the estimated token count is labeled every {@link #INTERVAL}
       * tokens, estimated as {@code offset / TOKEN_FACTOR}. The token label
       * {@code n} is drawn next to the line containing offset
       * {@code n * INTERVAL * TOKEN_FACTOR} in a distinct color. If both metrics fall
       * on the same line, the token label takes precedence.
  reason: Klassen-Javadoc um die Beschreibung der Token-Metrik erweitern
```
/answer 1bbb-89-0 allow
Control Request:
```yaml
id: 1bbb-8a-89
result:
  structuredContent:
    edit_marks:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        error: No node matched the given text; a node selector (id) is required.
```
/answer 1bbb-8a-89 allow
Control Request:
```yaml
id: 1bbb-8c-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
    lineno: 15
  reason: "Knoten-ID ermitteln, die das Klassen-Javadoc (Zeile 15) enthält"
```
/answer 1bbb-8c-0 allow
Control Request:
```yaml
id: 1bbb-8d-8c
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java
        nodes: []
```
/answer 1bbb-8d-8c allow
Text:
 Das Klassen-Javadoc lässt sich mit dem AST-Tool nicht ansprechen. Ich lasse es so; die neuen Konstanten haben eigene Doku. Jetzt baue ich und lasse die Tests laufen.
ReasoningToken: 36
Control Request:
```yaml
id: 1bbb-8f-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: test
  reason: Build und JUnit-Tests nach Erweiterung des OffsetRulerColumn ausführen
```
/answer 1bbb-8f-0 allow
Control Request:
```yaml
id: 1bbb-92-8f
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (440 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261205-195013.log)
        OK: 27 tests passed
```
/answer 1bbb-92-8f allow
ReasoningToken: 55
Control Request:
```yaml
id: 1bbb-93-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /tmp
    file_include_mask:
    - build-dump-20261205-195013.log
    pattern: WARN|warning|OffsetRuler
    intent: locate_error
    limit: 10
  reason: "Prüfen, ob die 2 Build-Warnungen die geänderte Datei betreffen"
```
/answer 1bbb-93-0 allow
Control Request:
```yaml
id: 1bbb-9a-93
result:
  structuredContent:
    search:
      results:
      - directory:
        - /tmp
        matches:
        - path: build-dump-20261205-195013.log
          nodes:
          - id: file
            matches:
            - "src/xy/ai/workbench/editor/drag/IncludeDropSupport.java:52: warning: [removal] TypedListener in org.eclipse.swt.widgets has been deprecated and marked for removal"
            - "src/xy/ai/workbench/editor/drag/IncludeDropSupport.java:52: warning: [removal] getEventListener() in TypedListener has been deprecated and marked for removal"
            - 2 warnings
```
/answer 1bbb-9a-93 allow
Result Stats: id=c64870eb-b2c3-4e4b-bb82-9fafd75125ae, total: 16627, in: 22, out: 6262, reason: 38, read: 121699, write: 10343, start: 1796496700898, end: 1796496711218, time: 10292, total: 106780, io: 0, control: 28, sent: 0, recv: 190
ReasoningToken: 38
Der Ruler zeigt jetzt zusätzlich die geschätzte Tokenanzahl alle 1000 Token an. Build und alle 27 Tests laufen durch, die beiden Build-Warnungen stammen aus `IncludeDropSupport.java` und haben mit dieser Änderung nichts zu tun. Im Editor habe ich es nicht angeschaut.

**Was sich in `OffsetRulerColumn.java` geändert hat:**
- **Neue Konstante:** `TOKEN_FACTOR = 1.25`. Daraus ergibt sich ein Abstand von 1250 Offsets zwischen zwei Token-Marken (1000 · 1,25). Die Token-Zahl `n` steht also an der Zeile mit Offset `n · 1250`.
- **Vorrang:** Für jede Zeile wird zuerst geprüft, ob dort eine Token-Marke liegt. Nur wenn nicht, wird wie bisher die Offset-Marke gezeichnet. Fallen beide in dieselbe Zeile, gewinnt die Token-Zahl.
- **Unterscheidung:** Ohne Kennzeichnung sähen beide Zahlen gleich aus. Token-Zahlen erscheinen deshalb in der System-Linkfarbe (`SWT.COLOR_LINK_FOREGROUND`), danach wird die alte Farbe wiederhergestellt. Das war meine eigene Entscheidung. Wenn du lieber eine andere Farbe oder ein Präfix wie `T` willst, ist das schnell geändert.
- Die Rundung für beide Metriken steckt jetzt in einer gemeinsamen Hilfsmethode `firstMark(start, interval)`.
- Die Spaltenbreite musste ich nicht anpassen: Die Token-Zahlen sind immer kleiner als die Offset-Zahlen und passen daher in die bisherige Breite.

**Zwei Punkte zum Prüfen:**
1. **Byte oder Zeichen:** Gerechnet wird mit dem Zeichen-Offset, den der Ruler schon bisher nutzt, nicht mit echten UTF-8-Bytes. Bei reinem ASCII ist das dasselbe, bei Umlauten oder anderen Mehrbyte-Zeichen weicht es leicht ab. Echte Byte-Offsets müsste man für jede Zeile über den ganzen Text davor aufsummieren, das kostet spürbar mehr Zeit.
2. **Javadoc der Klasse:** Der Kommentar über der Klasse (Zeilen 14–18) beschreibt noch nur die Offset-Metrik. Mein Editier-Tool kommt an diesen Kommentar nicht heran, deshalb habe ich ihn nicht geändert. Die neuen Konstanten sind dokumentiert. Den Satz zur Token-Metrik im Klassen-Javadoc müsstest du bei Bedarf selbst ergänzen.
