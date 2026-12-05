Text und Thinking Einträge sollen im Log keine Spalten "Action", "Tools" oder "Zeichenanzahl" mehr haben. Dasgibt ihnen mehr Raum.
Das Scrollverhalten soll geändert werden. Das Autoscroll soll bei neuen Events nur noch nachlaufen, wenn der Cursor auf dem letzten Eintrag oder danach steht.
Die gibt dem User die Möglichkeit Dinge mit Ruhe im Detail zu betrachten. Möchte er das Autoscroll wieder aktivieren, setzt er den Cursor wieder an das Ende.

`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java`

[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=3a0396fa-f090-4eb6-a29f-711083666c4d, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 1bbb-6c-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
  reason: "Outline the panel file to find log table, columns and autoscroll logic"
```
/answer 1bbb-6c-0 allow
Control Request:
```yaml
id: 1bbb-6d-6c
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
        nodes:
        - id: qDNxeg|s7bn1H
          excert: import java.util.ArrayDeque;
        - id: BMSkm9|9F85gm
          excert: import org.eclipse.jface.action.ToolBarManager;
        - id: AutoApprovePanel
          excert: /**  * Console like log of the decisions of the auto approver for all sessions.…
          docstring: Console like log of the decisions of the auto approver for all sessions.
          children:
          - id: AutoApprovePanel.uxnwF9|nsLboS
            excert: public static final String ID = "xy.ai.workbench.view.approver.AutoApprovePanel…
          - id: AutoApprovePanel.Filter
            excert: "private enum Filter {"
            children:
            - id: AutoApprovePanel.Filter.tYvtiY|QgVHF0
              excert: "Allow(\"Allow\"), Denied(\"Denied\"), NoAction(\"No Action\"), Message(\"Model Message…"
            - id: AutoApprovePanel.Filter.VLRnLu|dnJOEd
              excert: private final String label;
            - id: AutoApprovePanel.Filter.Filter
              excert: Filter(String label)
          - id: AutoApprovePanel.Entry
            excert: "private record Entry(Filter filter, String sessionId, String line, String detai…"
          - id: AutoApprovePanel.wd4WDB|6f8O5R
            excert: private final Deque<Entry> buffer = new ArrayDeque<>();
          - id: AutoApprovePanel.createPartControl
            excert: public void createPartControl(Composite parent)
          - id: AutoApprovePanel.createDetailsAction
            excert: private Action createDetailsAction()
          - id: AutoApprovePanel.showDetails
            excert: private void showDetails(int line)
          - id: AutoApprovePanel.createDisableAction
            excert: private Action createDisableAction()
          - id: AutoApprovePanel.createAutoShowAction
            excert: private Action createAutoShowAction()
          - id: AutoApprovePanel.createFilterAction
            excert: private Action createFilterAction()
          - id: AutoApprovePanel.showFilterMenu
            excert: private void showFilterMenu()
          - id: AutoApprovePanel.fillMenu
            excert: private void fillMenu(Menu menu)
          - id: AutoApprovePanel.createFollowAction
            excert: private Action createFollowAction()
          - id: AutoApprovePanel.setFollowEditor
            excert: private void setFollowEditor(boolean follow)
          - id: AutoApprovePanel.refreshFollow
            excert: private void refreshFollow()
          - id: AutoApprovePanel.isVisible
            excert: private boolean isVisible(Entry entry)
          - id: AutoApprovePanel.registerSession
            excert: private void registerSession(AIAnswer answer)
          - id: AutoApprovePanel.pathOf
            excert: private static String pathOf(IWorkbenchPart part)
          - id: AutoApprovePanel.onAnswer
            excert: private void onAnswer(AIAnswer answer)
          - id: AutoApprovePanel.toEntry
            excert: "private static Entry toEntry(String sessionId, ModelMessage message)"
          - id: AutoApprovePanel.onDecision
            excert: private void onDecision(Decision decision)
          - id: AutoApprovePanel.append
            excert: private void append(Entry entry)
          - id: AutoApprovePanel.rebuild
            excert: private void rebuild()
          - id: AutoApprovePanel.scrollToEnd
            excert: private void scrollToEnd()
          - id: AutoApprovePanel.toEntry_2
            excert: private static Entry toEntry(Decision d)
          - id: AutoApprovePanel.details
            excert: "private static String details(Decision d, boolean isResult)"
          - id: AutoApprovePanel.join
            excert: "private static String join(String reason, String body)"
          - id: AutoApprovePanel.pretty
            excert: private static String pretty(JsonNode node)
          - id: AutoApprovePanel.text
            excert: private static String text(JsonNode node)
          - id: AutoApprovePanel.oneLine
            excert: private static String oneLine(String s)
          - id: AutoApprovePanel.shorten
            excert: "private static String shorten(String s, int max)"
          - id: AutoApprovePanel.fit
            excert: "private static String fit(String s, int width)"
          - id: AutoApprovePanel.pad
            excert: "private static String pad(String s, int width)"
          - id: AutoApprovePanel.dispose
            excert: public void dispose()
          - id: AutoApprovePanel.setFocus
            excert: public void setFocus()
```
/answer 1bbb-6d-6c allow
Control Request:
```yaml
id: 1bbb-73-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    ids:
    - AutoApprovePanel.Entry
    - AutoApprovePanel.createPartControl
    - AutoApprovePanel.showDetails
    - AutoApprovePanel.onAnswer
    - AutoApprovePanel.toEntry
    - AutoApprovePanel.onDecision
    - AutoApprovePanel.append
    - AutoApprovePanel.rebuild
    - AutoApprovePanel.scrollToEnd
    - AutoApprovePanel.toEntry_2
    - AutoApprovePanel.details
    - AutoApprovePanel.fit
    - AutoApprovePanel.pad
    - AutoApprovePanel.wd4WDB|6f8O5R
  reason: Read relevant methods
```
/answer 1bbb-73-0 allow
Control Request:
```yaml
id: 1bbb-75-73
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
        nodes:
        - id: AutoApprovePanel.Entry
          type: RecordDeclaration
          code: |2
              private record Entry(Filter filter, String sessionId, String line, String detail) {
              }
        - id: AutoApprovePanel.createPartControl
          type: MethodDeclaration
          code: |2
              @Override
              public void createPartControl(Composite parent) {
                display = parent.getDisplay();
                sash = new SashForm(parent, SWT.HORIZONTAL);
                console = new StyledText(sash, SWT.READ_ONLY | SWT.V_SCROLL | SWT.H_SCROLL);
                console.setFont(JFaceResources.getTextFont());
                console.setWordWrap(false);
                console.addCaretListener(e -> showDetails(console.getLineAtOffset(e.caretOffset)));
                details = new StyledText(sash, SWT.READ_ONLY | SWT.V_SCROLL | SWT.H_SCROLL);
                details.setFont(JFaceResources.getTextFont());
                details.setWordWrap(true);
                sash.setWeights(new int[] { 60, 40 });
                promptHandler = Activator.getDefault().promptHandler;
                approver = promptHandler.approver();
                IActionBars bars = getViewSite().getActionBars();
                bars.getToolBarManager().add(createDisableAction());
                bars.getToolBarManager().add(createAutoShowAction());
                bars.getToolBarManager().add(createDetailsAction());
                bars.getToolBarManager().add(createFollowAction());
                bars.getToolBarManager().add(createFilterAction());
                IEditorPart current = getSite().getPage().getActiveEditor();
                activePath = pathOf(current);
                getSite().getPage().addPartListener(partListener);
                bars.updateActionBars();
                approver.addListener(observer);
                promptHandler.addAnswerObs(answerObserver);
              }
        - id: AutoApprovePanel.showDetails
          type: MethodDeclaration
          code: |2
              private void showDetails(int line) {
                if (details == null || details.isDisposed())
                  return;
                details.setText(line >= 0 && line < visible.size() ? visible.get(line).detail() : "");
              }
        - id: AutoApprovePanel.onAnswer
          type: MethodDeclaration
          code: |2
              private void onAnswer(AIAnswer answer) {
                if (answer == null || answer.messages.isEmpty())
                  return;
                registerSession(answer);
                List<Entry> entries = answer.messages.stream().map(m -> toEntry(answer.sessionId, m)).toList();
                display.asyncExec(() -> {
                  if (!console.isDisposed())
                    entries.forEach(this::append);
                });
              }
        - id: AutoApprovePanel.toEntry
          type: MethodDeclaration
          code: |2
              private static Entry toEntry(String sessionId, ModelMessage message) {
                String line = fit(sessionId, SESSION_WIDTH) + " | " + fit(message.kind().name(), ACTION_WIDTH) + " | " + fit("-", TOOL_WIDTH) + " | " + pad(Integer.toString(message.text().length()), CHARS_WIDTH) + " | " + pad("", 15) + shorten(message.text(), DETAIL_MAX);
                return new Entry(Filter.Message, sessionId, line, message.text());
              }
        - id: AutoApprovePanel.onDecision
          type: MethodDeclaration
          code: |2
              private void onDecision(Decision decision) {
                Entry entry = toEntry(decision);
                display.asyncExec(() -> {
                  if (!console.isDisposed())
                    append(entry);
                });
              }
        - id: AutoApprovePanel.append
          type: MethodDeclaration
          code: |2
              private void append(Entry entry) {
                buffer.addLast(entry);
                if (buffer.size() > MAX_LINES && isVisible(buffer.removeFirst())) {
                  visible.remove(0);
                  console.replaceTextRange(0, console.getOffsetAtLine(1), "");
                }
                if (isVisible(entry)) {
                  visible.add(entry);
                  console.append(entry.line() + "\n");
                  scrollToEnd();
                  if (showOnChange)
                    try {
                      getSite().getPage().showView(ID, null, IWorkbenchPage.VIEW_VISIBLE);
                    } catch (PartInitException e) {
                      // ignore not present
                    }
                }
              }
        - id: AutoApprovePanel.rebuild
          type: MethodDeclaration
          code: |2
              private void rebuild() {
                StringBuilder text = new StringBuilder();
                visible.clear();
                for (Entry entry : buffer) {
                  if (isVisible(entry)) {
                    visible.add(entry);
                    text.append(entry.line()).append('\n');
                  }
                }
                console.setText(text.toString());
                scrollToEnd();
              }
        - id: AutoApprovePanel.scrollToEnd
          type: MethodDeclaration
          code: |2
              private void scrollToEnd() {
                int last = visible.size() - 1;
                console.setCaretOffset(last < 0 ? 0 : console.getOffsetAtLine(last));
                console.showSelection();
                showDetails(last);
              }
        - id: AutoApprovePanel.toEntry_2
          type: MethodDeclaration
          code: |2
              private static Entry toEntry(Decision d) {
                ApprovalItem item = d.item();
                boolean isResult = item != null && (item.kind() == ApprovalItem.Kind.ToolResult || item.kind() == ApprovalItem.Kind.ControlResult);
                Filter filter = switch(d.result()) {
                  case Allow, Call ->
                    Filter.Allow;
                  case Deny ->
                    Filter.Denied;
                  case Pass ->
                    Filter.NoAction;
                };
                String action = switch(filter) {
                  case Allow ->
                    "Approved";
                  case Denied ->
                    "Denied";
                  case NoAction, Message ->
                    "Pass";
                };
                String tool = item == null ? "-" : isResult ? "Result" : item.tool();
                String detail = item == null ? "" : isResult ? text(item.result()).replaceAll("[\\[\\]{}\\r\\n\\t\"]", "") : text(item.arguments());
                String reason = item == null || isResult ? "" : oneLine(item.arguments().path("reason").asText(""));
                String line = fit(d.sessionId(), SESSION_WIDTH) + " | " + fit(action, ACTION_WIDTH) + " | " + fit(tool, TOOL_WIDTH) + " | " + pad(Integer.toString(d.answerLength()), CHARS_WIDTH);
                if (reason.length() > 0)
                  line += " | " + reason + ":   " + shorten(detail, DETAIL_MAX);
                else
                  line += " | " + pad("", 15) + shorten(detail, DETAIL_MAX);
                return new Entry(filter, d.sessionId(), line, details(d, isResult));
              }
        - id: AutoApprovePanel.details
          type: MethodDeclaration
          code: |2
              private static String details(Decision d, boolean isResult) {
                ApprovalItem item = d.item();
                if (item == null)
                  return d.instruction().isBlank() ? d.reason() : d.instruction();
                if (isResult) {
                  JsonNode results = item.result().path("structuredContent").path("results");
                  return join(d.reason(), pretty(results.isMissingNode() ? item.result() : results));
                }
                String reason = item.arguments().path("reason").asText("");
                return join(reason.isBlank() ? d.reason() : reason, pretty(item.arguments()));
              }
        - id: AutoApprovePanel.fit
          type: MethodDeclaration
          code: |2
              private static String fit(String s, int width) {
                return String.format("%-" + width + "s", shorten(s, width));
              }
        - id: AutoApprovePanel.pad
          type: MethodDeclaration
          code: |2
              private static String pad(String s, int width) {
                return String.format("%" + width + "s", s);
              }
        - id: AutoApprovePanel.wd4WDB|6f8O5R
          type: StatementGroup
          code: |2
              private final Deque<Entry> buffer = new ArrayDeque<>();
              private final List<Entry> visible = new ArrayList<>();
              private final Set<Filter> shown = EnumSet.allOf(Filter.class);
              private final Consumer<Decision> observer = this::onDecision;
              private final Consumer<AIAnswer> answerObserver = this::onAnswer;
              private PromptHandler promptHandler;
              private Display display;
              private SashForm sash;
              private StyledText console;
              private StyledText details;
              private AutoApprover approver;
              private boolean showOnChange = true;
              private boolean followEditor;
              private String activePath;
              private final Map<String, String> sessionPaths = new ConcurrentHashMap<>();
              private final IPartListener2 partListener = new PartListener2Adapter() {

                @Override
                public void partActivated(IWorkbenchPartReference ref) {
                  String path = pathOf(ref.getPart(false));
                  if (path != null && !path.equals(activePath)) {
                    activePath = path;
                    if (followEditor)
                      refreshFollow();
                  }
                }
              };
```
/answer 1bbb-75-73 allow
ReasoningToken: 65
Control Request:
```yaml
id: 1bbb-78-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: "record ModelMessage|enum Kind|enum MessageKind|(Thinking|Text)\\s*[,;(]"
    file_include_mask:
    - '*.java'
    limit: 20
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver
    pattern: SESSION_WIDTH|ACTION_WIDTH|TOOL_WIDTH|CHARS_WIDTH|DETAIL_MAX
    file_include_mask:
    - AutoApprovePanel.java
  reason: Find ModelMessage kinds and width constants
```
/answer 1bbb-78-0 allow
Control Request:
```yaml
id: 1bbb-7f-78
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/autoapprove/AnswerParser.java
          notice: 1 additional matches hidden
          matches:
          - String tool = node.path("tool").asText(node.path("name").asText(node.path("tool").asText("")));
        - path: connector/src/xy/ai/conscious/autoapprove/ApprovalItem.java
          matches:
          - "public enum Kind {"
        - path: connector/src/xy/ai/conscious/autoapprove/rules/DeepPathReadRule.java
          matches:
          - "return result.isTextual() ? result.asText().length() : result.toString().length();"
        - path: connector/src/xy/ai/conscious/autoapprove/rules/DenyOwnPromptFileRule.java
          matches:
          - return List.of(result.asText());
        - path: connector/src/xy/ai/conscious/autoapprove/rules/PathArguments.java
          matches:
          - out.add(value.asText());
        - path: connector/src/xy/ai/conscious/autoapprove/rules/SmallResultRule.java
          matches:
          - "return result.isTextual() ? result.asText().length() : result.toString().length();"
        - path: connector/src/xy/ai/conscious/commands/include/PathIncludeCommand.java
          notice: 1 additional matches hidden
          matches:
          - "void includePath(String pathText, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: connector/src/xy/ai/conscious/connector/claude/ClaudeConnector.java
          notice: 6 additional matches hidden
          matches:
          - import xy.ai.conscious.connector.openapi.anthropic.components.OneOfThinking;
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
          notice: 3 additional matches hidden
          matches:
          - "includeProcessor.processText(input, List.of(), callbacks, out, includeProcessor);"
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCControlClient.java
          notice: 2 additional matches hidden
          matches:
          - "res.append(String.format(\"%s\\n```yaml\\n%s\\n```\\n%s %s allow\", IEditorInterface.CONTROL_REQUEST, toYaml(first), AnswerCommand.CMD_ANSWER, first.path(\"id\").asText()));"
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCRequest.java
          notice: 2 additional matches hidden
          matches:
          - public final String promptText;
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCResponse.java
          notice: 3 additional matches hidden
          matches:
          - public String resultText;
        - path: connector/src/xy/ai/conscious/connector/claudecode/JsonUtil.java
          notice: 2 additional matches hidden
          matches:
          - "* <li>{@link #plainText(JsonNode)} — the logical value of a node"
        - path: connector/src/xy/ai/conscious/connector/claudecode/ProtocolParser.java
          notice: 27 additional matches hidden
          matches:
          - String type = JsonUtil.plainText(node.path("type"));
        - path: connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          notice: 4 additional matches hidden
          matches:
          - ft.setName(tool.path("name").asText(toolName));
        - path: connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
          notice: 3 additional matches hidden
          matches:
          - Content systemInstruction = Content.fromParts(Part.fromText(fc.systemPrompt));
        - path: connector/src/xy/ai/conscious/connector/mcp/MCPClient.java
          notice: 4 additional matches hidden
          matches:
          - if (name.equals(tool.path("name").asText()))
        - path: connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
          notice: 1 additional matches hidden
          matches:
          - String name = call.path("tool").asText(null);
        - path: connector/src/xy/ai/conscious/connector/mcp/MCPControlClient.java
          notice: 8 additional matches hidden
          matches:
          - "sb.append(\"tool: \").append(tool.path(\"name\").asText()).append(\"\\n\");"
        - path: connector/src/xy/ai/conscious/connector/mcp/MCPResponse.java
          notice: 1 additional matches hidden
          matches:
          - public String resultText;
        warnings:
        - "Limit of 20 matches reached (total 340); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
        - 62 files are hidden.
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver
        matches:
        - path: AutoApprovePanel.java
          matches:
          - private static final int SESSION_WIDTH = 10;
          - private static final int ACTION_WIDTH = 9;
          - private static final int TOOL_WIDTH = 16;
          - private static final int CHARS_WIDTH = 7;
          - private static final int DETAIL_MAX = 200;
          - "String line = fit(sessionId, SESSION_WIDTH) + \" | \" + fit(message.kind().name(), ACTION_WIDTH) + \" | \" + fit(\"-\", TOOL_WIDTH) + \" | \" + pad(Integer.toString(message.text().length()), CHARS_WIDTH) + \" | \" + pad(\"\", 15) + shorten(message.text(), DETAIL_MAX);"
          - "String line = fit(d.sessionId(), SESSION_WIDTH) + \" | \" + fit(action, ACTION_WIDTH) + \" | \" + fit(tool, TOOL_WIDTH) + \" | \" + pad(Integer.toString(d.answerLength()), CHARS_WIDTH);"
          - "line += \" | \" + reason + \":   \" + shorten(detail, DETAIL_MAX);"
          - "line += \" | \" + pad(\"\", 15) + shorten(detail, DETAIL_MAX);"
```
/answer 1bbb-7f-78 allow
ReasoningToken: 129
Control Request:
```yaml
id: 1bbb-82-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    ids:
    - AutoApprovePanel.shorten
    - AutoApprovePanel.oneLine
  reason: Check shorten/oneLine behaviour
```
/answer 1bbb-82-0 allow
Control Request:
```yaml
id: 1bbb-83-82
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
        nodes:
        - id: AutoApprovePanel.shorten
          type: MethodDeclaration
          code: |2
              private static String shorten(String s, int max) {
                String line = oneLine(s);
                return line.length() <= max ? line : line.substring(0, max - 1) + "…";
              }
        - id: AutoApprovePanel.oneLine
          type: MethodDeclaration
          code: |2
              private static String oneLine(String s) {
                return s == null ? "" : s.replaceAll("\\s+", " ").strip();
              }
```
/answer 1bbb-83-82 allow
Control Request:
```yaml
id: 1bbb-85-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.append
    old_text: |2
          buffer.addLast(entry);
    new_text: |2
          boolean follow = console.getLineAtOffset(console.getCaretOffset()) >= visible.size() - 1;
          buffer.addLast(entry);
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.append
    old_text: |2-
            scrollToEnd();
            if (showOnChange)
    new_text: |2-
            if (follow)
              scrollToEnd();
            if (showOnChange)
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.toEntry
    old_text: "fit(sessionId, SESSION_WIDTH) + \" | \" + fit(message.kind().name(), ACTION_WIDTH) + \" | \" + fit(\"-\", TOOL_WIDTH) + \" | \" + pad(Integer.toString(message.text().length()), CHARS_WIDTH) + \" | \" + pad(\"\", 15) + shorten(message.text(), DETAIL_MAX);"
    new_text: "fit(sessionId, SESSION_WIDTH) + \" | \" + oneLine(message.text());"
  reason: Remove Action/Tool/Chars columns from message entries; autoscroll only when caret is on or after last entry
```
/answer 1bbb-85-0 allow
ReasoningToken: 885
ReasoningToken: 190
Control Request:
```yaml
id: 1bbb-8b-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.toEntry
    old_text: '" | " + oneLine(message.text());'
    new_text: "\" | \" + shorten(message.text(), MESSAGE_MAX);"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.uxnwF9|nsLboS
    old_text: private static final int DETAIL_MAX = 200;
    new_text: |-
      private static final int DETAIL_MAX = 200;
        private static final int MESSAGE_MAX = 1000;
  reason: Bound the length of message lines with a dedicated constant
```
/answer 1bbb-8b-0 allow
Control Request:
```yaml
id: 1bbb-8e-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: build
  reason: Verify the changes compile
```
/answer 1bbb-8e-0 allow
Control Request:
```yaml
id: 1bbb-90-8e
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (319 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261205-195009.log)
```
/answer 1bbb-90-8e allow
Result Stats: id=3a0396fa-f090-4eb6-a29f-711083666c4d, total: 24006, in: 16, out: 4151, reason: 0, read: 101402, write: 19839, start: 1796496610052, end: 1796496615247, time: 5174, total: 57997, io: 0, control: 21, sent: 0, recv: 127
Ich habe beide Änderungen in `AutoApprovePanel.java` umgesetzt. Der Build läuft durch (2 Warnungen, Details in `/tmp/build-dump-20261205-195009.log`). Ich habe nur gebaut und nicht in der Oberfläche ausprobiert. Den Testlauf habe ich nicht gestartet.

**Text- und Thinking-Einträge**
- Diese Zeilen bestehen jetzt nur noch aus der Session-Spalte und dem Text. Die Spalten Action, Tools und Zeichenanzahl sind weg, ebenso der leere Einzug davor.
- Der Text wird auf eine Zeile verkürzt, und zwar bei 1000 Zeichen (neue Konstante `MESSAGE_MAX`) statt bisher 200. Bei Decision-Einträgen bleibt alles wie vorher.
- Weil die Action-Spalte weg ist, kann man in der Liste Text und Thinking nicht mehr voneinander unterscheiden.

**Autoscroll**
- In `append` wird vor dem Einfügen geprüft, ob der Cursor auf dem letzten Eintrag oder dahinter steht. Nur dann scrollt die Ansicht zum neuen Eintrag weiter.
- Steht der Cursor weiter oben, bleiben Ansicht, Cursor und Detailbereich unverändert. Setzt man den Cursor wieder ans Ende, läuft die Ansicht ab dem nächsten Event wieder mit.
- Beim Ändern des Filters scrollt die Ansicht weiterhin zum Ende, weil das kein neues Event ist. Sag Bescheid, wenn sie dort auch stehen bleiben soll.
Ändere die truncation zurück auf den vorherigen Stand von 200
SystemInit:  id=3a0396fa-f090-4eb6-a29f-711083666c4d, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 1bbb-a0-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.toEntry
    old_text: "shorten(message.text(), MESSAGE_MAX);"
    new_text: "shorten(message.text(), DETAIL_MAX);"
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/approver/AutoApprovePanel.java
    id: AutoApprovePanel.3l2uGz|T1HDwt
    old_text: |2-

        private static final int MESSAGE_MAX = 1000;
    new_text: ""
  reason: Revert message truncation to DETAIL_MAX (200) and remove the unused MESSAGE_MAX constant
```
/answer 1bbb-a0-0 allow
Control Request:
```yaml
id: 1bbb-a1-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: build
  reason: Verify the revert compiles
```
/answer 1bbb-a1-0 allow
Control Request:
```yaml
id: 1bbb-a3-a1
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (440 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261205-195248.log)
```
/answer 1bbb-a3-a1 allow
Result Stats: id=3a0396fa-f090-4eb6-a29f-711083666c4d, total: 26128, in: 22, out: 4761, reason: 0, read: 162850, write: 21345, start: 1796496768846, end: 1796496770902, time: 2010, total: 72057, io: 0, control: 46, sent: 0, recv: 30
Die Kürzung steht wieder bei 200 Zeichen (`DETAIL_MAX`). Ich habe die Konstante `MESSAGE_MAX` entfernt, weil sie nicht mehr gebraucht wird. Der Build läuft durch (2 Warnungen, Details in `/tmp/build-dump-20261205-195248.log`).
