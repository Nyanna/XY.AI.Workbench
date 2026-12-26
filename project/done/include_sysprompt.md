Include Tags sollen im Systemprompt verarbeitet werden, sowohl in der Eintragsliste als auch im Freitextfeld.

Die Eintragsliste wird bereits als Zeilen abgebildet so das die Anforderung das ein Include Tag in einer neuen Zeile beginnen muss erfüllt wird.
Ich denke mal es wird notwendig sein das in allen Konnektoren zu implementieren.
Beachte bei der Analyse den Unterschied das der Verantwortliche Processor bereits im Converter und Selection Modus verwendet wird.

`/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java`
[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich starte mit der Analyse: Include-Command, Processor und Systemprompt-Verarbeitung.
Control Request:
```yaml
id: a47e-74-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: FileIncludeCommand|IncludeProcessor|IncludeTag|include.*Processor
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: "[sS]ystemPrompt|systemMessage|SystemMessage"
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  reason: Read the include command and locate processor and system prompt usages
```
/answer a47e-74-0 allow
Control Request:
```yaml
id: a47e-75-74
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/editor/drag/IncludeDropSupport.java
          matches:
          - "insert(IncludeTags.of(paths), offsetAt(event));"
        - path: xy/ai/workbench/editor/drag/IncludeTags.java
          matches:
          - "class IncludeTags {"
        - path: xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/CursorIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/DirectoryIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/EditorIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/FileIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          - "public FileIncludeCommand(IIncludeAdapter adapter) {"
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/FilesIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/IIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv);"
        - path: xy/ai/conscious/commands/include/IncludeCommandRegistry.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - register(new FileIncludeCommand<>(adapter));
          - "public void execute(String kind, String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/PathIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
          - "void includePath(Path target, IncludeArgs.ByteRange range, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/commands/include/SearchIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.ISessionIncludeProcessor;
          - "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - import xy.ai.conscious.harness.IncludeProcessor;
          - private final IncludeProcessor<String> includeProcessor;
          - this.includeProcessor = new IncludeProcessor<>(includeAdapter);
          - "includeProcessor.processText(input, List.of(), callbacks, out, includeProcessor);"
        - path: xy/ai/conscious/harness/ISessionIncludeProcessor.java
          matches:
          - "public interface ISessionIncludeProcessor<M> {"
          - "public void processText(String text, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv);"
        - path: xy/ai/conscious/harness/IncludeProcessor.java
          matches:
          - "public class IncludeProcessor<M> implements ISessionIncludeProcessor<M> {"
          - "public IncludeProcessor(IIncludeAdapter adapter) {"
          - "public void include(String kind, String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
          - "void includeLine(String line, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
          - "public void processText(String text, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
        - path: xy/ai/conscious/harness/SessionProcessor.java
          matches:
          - "public class SessionProcessor<M> implements ISessionIncludeProcessor<M> {"
          - private final IncludeProcessor<M> includeProcessor;
          - this.includeProcessor = new IncludeProcessor<>(adapter);
          - "public void processText(String text, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {"
          - "if (IncludeProcessor.INCLUDE_LINE.matcher(line).matches()) {"
          - "includeProcessor.includeLine(line, chain, call, out, recursiv);"
          - return s.startsWith(AIAnswer.RESULT) || IncludeProcessor.INCLUDE_LINE.matcher(line).matches() || s.equals(IEditorInterface.USER) || s.equals(IEditorIn…| s.equals(IEditorInterface.TEXT) || s.equals(IEditorInterface.TOOLUSE) || s.equals(IEditorInterface.TOOLRESULT) || CommandRegistry.detect(s) != null;
        warnings:
        - 1 match line(s) exceeded 300 characters and were shortened in the middle.
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/MementoConverter.java
          notice: 1 additional matches hidden
          matches:
          - snap.systemPrompt = cfg.systemPrompt;
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          notice: 1 additional matches hidden
          matches:
          - if (snap.systemPrompt != null)
        - path: xy/ai/workbench/view/InputStats.java
          notice: 2 additional matches hidden
          matches:
          - "case SystemPrompt:"
          - StringBuffer systemPrompt = new StringBuffer();
          - Arrays.stream(cfg.getSystemPrompt()).filter(e -> !e.startsWith("#")).forEach(e -> systemPrompt.append("* ").append(e).append(".\n"));
        - path: xy/ai/workbench/view/SessionDetailDialog.java
          matches:
          - "sb.append(\"\\nSystemprompt:\\n\").append(p.systemPrompt != null ? p.systemPrompt : \"\");"
        - path: xy/ai/workbench/view/session/EditTab.java
          notice: 2 additional matches hidden
          matches:
          - "cfg.addSystemPromptObs(p -> updateEditList(p.systemPrompt), true);"
          - cfg.setSystemPrompt(instructionEdit.getText().split("\n"));
          - "private void updateEditList(String[] systemPrompt) {"
        - path: xy/ai/workbench/view/session/PresetsTab.java
          notice: 2 additional matches hidden
          matches:
          - "if (PresetHandler.writePreset(cfg.getSystemPrompt(), tools.getSelection(), cfg.getOuputMode(), inputs.getSelection(), rules.getSelection(), settings, shell))"
          - "String[] cur = cfg.getSystemPrompt();"
        - path: xy/ai/workbench/view/session/SelectTab.java
          notice: 2 additional matches hidden
          matches:
          - "instructionList = new MultiSelectTable(comp, () -> cfg.setSystemPrompt(togglePromptLines()));"
          - "cfg.addSystemPromptObs(p -> updateInstructionList(p.systemPrompt), true);"
          - "private void updateInstructionList(String[] systemPrompt) {"
          - if (!instructionList.updateTexts(systemPrompt))
        - path: xy/ai/conscious/connector/SessionParameters.java
          notice: 2 additional matches hidden
          matches:
          - public final String systemPrompt;
          - "public SessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          notice: 1 additional matches hidden
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          notice: 2 additional matches hidden
          matches:
          - "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          notice: 1 additional matches hidden
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          notice: 1 additional matches hidden
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: xy/ai/conscious/connector/mcp/MCPRequest.java
          notice: 2 additional matches hidden
          matches:
          - public final String systemPrompt;
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          notice: 1 additional matches hidden
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
        - path: xy/ai/conscious/core/ConfigManager.java
          notice: 3 additional matches hidden
          matches:
          - private List<Consumer<SessionConfig>> systemPromptObs = new ArrayList<>();
          - systemPromptObs.clear();
          - systemPromptObs.forEach(c -> c.accept(cfg));
          - "public void setSystemPrompt(String[] systemPrompt) {"
          - "if (Arrays.equals(this.getSystemPrompt(), systemPrompt))"
          - cfg.setSystemPrompt(systemPrompt);
          - inputModeObs.forEach(c -> c.accept(InputMode.SystemPrompt));
          - "public String[] getSystemPrompt() {"
        - path: xy/ai/conscious/core/InputMode.java
          matches:
          - "SystemPrompt, Tools, Selection, Converter"
        - path: xy/ai/conscious/core/SessionConfig.java
          notice: 3 additional matches hidden
          matches:
          - "public String[] systemPrompt = new String[] {"
          - "setInputMode(InputMode.SystemPrompt, true);"
          - "this.systemPrompt = other.systemPrompt != null ? other.systemPrompt.clone() : null;"
          - "public String[] getSystemPrompt() {"
        - path: xy/ai/conscious/harness/FrozenConfig.java
          notice: 3 additional matches hidden
          matches:
          - public final String systemPrompt;
          - "private FrozenConfig(String keys, Model model, AgentProfile profile, Reasoning reasoning, List<String> tools, String systemPrompt, Double topP, Double…tputTokens, Integer reasoningBudget, CacheMode cacheMode, OutputMode outputMode, String mcpcIgnoreAdditions, Map<String, RuleSettings> ruleSettings) {"
          - this.systemPrompt = systemPrompt;
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, outputMode, mcpcIgnoreAdditions, ruleSettings);"
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, mode, mcpcIgnoreAdditions, ruleSettings);"
          - String systemPrompt = null;
          - "if (cfg.isInputEnabled(InputMode.SystemPrompt)) {"
          - "String[] rawPrompt = cfg.getSystemPrompt();"
          - systemPrompt = sb.toString();
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
        warnings:
        - "Limit of 50 matches reached (total 79); narrow pattern, directory or the file/dir masks."
        - 1 match line(s) exceeded 300 characters and were shortened in the middle.
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
        nodes:
        - id: g88odJ|vjpE2Y
          excert: import java.nio.file.Path;
        - id: FileIncludeCommand
          excert: "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: FileIncludeCommand.FileIncludeCommand
            excert: public FileIncludeCommand(IIncludeAdapter adapter)
          - id: FileIncludeCommand.kind
            excert: public String kind()
          - id: FileIncludeCommand.execute
            excert: "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, Lis…"
```
/answer a47e-75-74 allow
Control Request:
```yaml
id: a47e-76-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IncludeProcessor.java
    regexp: .*
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    regexp: .*
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    regexp: .*
  reason: Read the core include processing classes and FrozenConfig system prompt construction
```
/answer a47e-76-0 allow
Control Request:
```yaml
id: a47e-77-76
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IncludeProcessor.java
        nodes:
        - id: CJTOAQ|jn3SR2
          code: |
            import java.nio.file.Path;
            import java.util.List;
            import java.util.regex.Matcher;
            import java.util.regex.Pattern;
            import xy.ai.conscious.commands.include.IncludeCommandRegistry;
        - id: IncludeProcessor
          excert: "public class IncludeProcessor<M> implements ISessionIncludeProcessor<M> {"
          children:
          - id: IncludeProcessor.9ULz91|4YRM35
            code: |2
                public static final Pattern INCLUDE_LINE = Pattern.compile("^(\\s*\\[include(?:\\s+\\w+)?\\]\\([^)]*\\)\\s*)+$");
                public static final Pattern INCLUDE_TAG = Pattern.compile("\\[include(?:\\s+(\\w+))?\\]\\(([^)]*)\\)");
                private final IncludeCommandRegistry<M> commands;
          - id: IncludeProcessor.IncludeProcessor
            code: |2
                public IncludeProcessor(IIncludeAdapter adapter) {
                  this.commands = new IncludeCommandRegistry<>(adapter);
                }
          - id: IncludeProcessor.include
            code: |2
                public void include(String kind, String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  commands.execute(kind, arg, chain, call, out, recursiv);
                }
          - id: IncludeProcessor.includeLine
            code: |2
                void includeLine(String line, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  Matcher m = INCLUDE_TAG.matcher(line);
                  while (m.find()) include(m.group(1), m.group(2).strip(), chain, call, out, recursiv);
                }
          - id: IncludeProcessor.processText
            code: |2
                @Override
                public void processText(String text, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  String[] lines = text == null ? new String[0] : text.split("\n", -1);
                  StringBuilder buffer = new StringBuilder();
                  for (String line : lines) {
                    if (INCLUDE_LINE.matcher(line).matches()) {
                      flush(buffer, call, out);
                      includeLine(line, chain, call, out, recursiv);
                      continue;
                    }
                    if (buffer.length() > 0)
                      buffer.append("\n");
                    buffer.append(line);
                  }
                  flush(buffer, call, out);
                }
          - id: IncludeProcessor.flush
            code: |2
                private void flush(StringBuilder buffer, SessionCallbacks<M> call, List<M> out) {
                  String text = buffer.toString().strip();
                  buffer.setLength(0);
                  if (!text.isEmpty())
                    out.add(call.message(Role.User, text));
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
        nodes:
        - id: kDRcCD|EJzMgK
          code: |
            import java.nio.file.Path;
            import java.util.ArrayList;
            import java.util.Iterator;
            import java.util.List;
            import java.util.Map;
            import com.fasterxml.jackson.databind.JsonNode;
            import com.fasterxml.jackson.databind.ObjectMapper;
            import com.fasterxml.jackson.databind.node.ArrayNode;
            import com.fasterxml.jackson.databind.node.NullNode;
            import com.fasterxml.jackson.databind.node.ObjectNode;
            import com.fasterxml.jackson.databind.node.TextNode;
            import xy.ai.conscious.commands.Command;
            import xy.ai.conscious.commands.CommandRegistry;
            import xy.ai.conscious.connector.claudecode.YamlRenderer;
            import xy.ai.conscious.core.IEditorInterface;
            import xy.ai.conscious.model.AIAnswer;
        - id: SessionProcessor
          excert: "/**  * Deterministic, symmetric text &lt;-&gt; message-list translator shared b…"
          docstring: "Deterministic, symmetric text &lt;-&gt; message-list translator shared by all"
          children:
          - id: SessionProcessor.xlYT76|PduIEz
            code: |2
                private static final ObjectMapper JSON = new ObjectMapper();
                private final YamlRenderer yaml = new YamlRenderer();
                private final IncludeProcessor<M> includeProcessor;
          - id: SessionProcessor.SessionProcessor
            code: |2
                public SessionProcessor(IIncludeAdapter adapter) {
                  this.includeProcessor = new IncludeProcessor<>(adapter);
                }
          - id: SessionProcessor.process
            code: |2
                public List<M> process(List<String> inputs, boolean enabled, SessionCallbacks<M> callbacks) {
                  List<M> out = new ArrayList<>();
                  if (inputs == null)
                    return out;
                  if (!enabled) {
                    String joined = inputs.stream().filter(i -> i != null && !i.isBlank()).collect(java.util.stream.Collectors.joining("\n"));
                    if (!joined.isBlank())
                      out.add(callbacks.message(Role.User, joined));
                    return out;
                  }
                  for (String input : inputs) if (input != null && !input.isBlank())
                    processText(input, List.of(), callbacks, out, this);
                  return out;
                }
          - id: SessionProcessor.process_2
            code: |2
                public List<M> process(String input, boolean enabled, Path rootPath, SessionCallbacks<M> callbacks) {
                  List<M> out = new ArrayList<>();
                  if (!enabled) {
                    if (input != null && !input.isBlank())
                      out.add(callbacks.message(Role.User, input));
                    return out;
                  }
                  List<Path> chain = rootPath == null ? List.of() : List.of(rootPath.toAbsolutePath().normalize());
                  processText(input, chain, callbacks, out, this);
                  return out;
                }
          - id: SessionProcessor.processText
            code: |2
                @Override
                public void processText(String text, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  Role role = Role.User;
                  StringBuilder buff = new StringBuilder();
                  String[] lines = text == null ? new String[0] : text.split("\n", -1);
                  int i = 0;
                  while (i < lines.length) {
                    String line = lines[i];
                    String stripped = line.strip();
                    Command command = CommandRegistry.detect(line);
                    if (command != null)
                      switch(command.processorAction()) {
                        case IGNORE_BLOCK:
                          {
                            flush(buff, role, call, out);
                            int[] range = fenceRange(lines, i + 1);
                            i = range != null ? range[1] + 1 : i + 1;
                            continue;
                          }
                        case TRANSFORM:
                          {
                            flush(buff, role, call, out);
                            String rest = command.parameter(2);
                            if (rest != null && !rest.isBlank()) {
                              if (buff.length() > 0)
                                buff.append("\n");
                              buff.append(rest);
                            }
                            i++;
                            continue;
                          }
                        case REMOVE:
                          {
                            flush(buff, role, call, out);
                            i++;
                            continue;
                          }
                        default:
                          break;
                      }
                    if (IncludeProcessor.INCLUDE_LINE.matcher(line).matches()) {
                      flush(buff, role, call, out);
                      includeProcessor.includeLine(line, chain, call, out, recursiv);
                      i++;
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.USER)) {
                      flush(buff, role, call, out);
                      role = Role.User;
                      i++;
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.AGENT)) {
                      flush(buff, role, call, out);
                      role = Role.Agent;
                      i++;
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.THINKING)) {
                      flush(buff, role, call, out);
                      i = consumeReasoning(lines, i + 1, role, call, out);
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.TEXT)) {
                      flush(buff, role, call, out);
                      i = consumeText(lines, i + 1, role, call, out);
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.TOOLUSE)) {
                      flush(buff, role, call, out);
                      i = consumeToolCall(lines, i + 1, call, out);
                      continue;
                    }
                    if (stripped.equals(IEditorInterface.TOOLRESULT)) {
                      flush(buff, role, call, out);
                      i = consumeToolResult(lines, i + 1, call, out);
                      continue;
                    }
                    if (stripped.startsWith(AIAnswer.RESULT)) {
                      flush(buff, role, call, out);
                      AIAnswer result = AIAnswer.fromString(stripped);
                      if (result != null)
                        call.resultLine(result.status);
                      i++;
                      continue;
                    }
                    if (buff.length() > 0)
                      buff.append("\n");
                    buff.append(line);
                    i++;
                  }
                  flush(buff, role, call, out);
                }
          - id: SessionProcessor.flush
            code: |2
                private void flush(StringBuilder buffer, Role role, SessionCallbacks<M> call, List<M> out) {
                  String text = buffer.toString().strip();
                  buffer.setLength(0);
                  if (!text.isEmpty())
                    out.add(call.message(role, text));
                }
          - id: SessionProcessor.isMarkerLine
            code: |2
                private boolean isMarkerLine(String line) {
                  String s = line.strip();
                  return s.startsWith(AIAnswer.RESULT) || IncludeProcessor.INCLUDE_LINE.matcher(line).matches() || s.equals(IEditorInterface.USER) || s.equals(IEditorInterface.AGENT) || s.equals(IEditorInterface.THINKING) || s.equals(IEditorInterface.TEXT) || s.equals(IEditorInterface.TOOLUSE) || s.equals(IEditorInterface.TOOLRESULT) || CommandRegistry.detect(s) != null;
                }
          - id: SessionProcessor.consumeReasoning
            code: |2
                private int consumeReasoning(String[] lines, int start, Role role, SessionCallbacks<M> call, List<M> out) {
                  List<String> texts = new ArrayList<>();
                  String meta = null;
                  int i = start;
                  while (i < lines.length) {
                    StringBuilder body = new StringBuilder();
                    while (i < lines.length) {
                      String stripped = lines[i].strip();
                      if (stripped.equals(IEditorInterface.THINKING) || stripped.startsWith(IEditorInterface.THINKING_META))
                        break;
                      if (body.length() > 0)
                        body.append("\n");
                      body.append(lines[i]);
                      i++;
                    }
                    texts.add(body.toString().strip());
                    if (i >= lines.length)
                      // malformed: missing the mandatory Thinking Meta terminator
                      break;
                    String stripped = lines[i].strip();
                    i++;
                    if (stripped.startsWith(IEditorInterface.THINKING_META)) {
                      meta = stripped.substring(IEditorInterface.THINKING_META.length()).strip();
                      break;
                    }
                    // else: another Thinking: line starts the next text entry
                  }
                  if (meta != null)
                    meta = substituteReasoningPlaceholders(meta, texts);
                  boolean hasText = texts.stream().anyMatch(t -> !t.isEmpty());
                  if (hasText || meta != null)
                    out.add(call.reasoning(role, texts, meta));
                  return i;
                }
          - id: SessionProcessor.substituteReasoningPlaceholders
            code: |2
                private String substituteReasoningPlaceholders(String meta, List<String> texts) {
                  try {
                    JsonNode node = JSON.readTree(meta);
                    substituteInPlace(node, texts);
                    return node.toString();
                  } catch (Exception e) {
                    throw new IllegalStateException("Invalid Thinking Meta JSON: " + e.getMessage(), e);
                  }
                }
          - id: SessionProcessor.substituteInPlace
            code: |2
                private void substituteInPlace(JsonNode node, List<String> texts) {
                  if (node.isObject()) {
                    ObjectNode obj = (ObjectNode) node;
                    for (@SuppressWarnings("deprecation") Iterator<Map.Entry<String, JsonNode>> it = obj.fields(); it.hasNext(); ) {
                      Map.Entry<String, JsonNode> entry = it.next();
                      int idx = placeholderIndex(entry.getValue(), texts);
                      if (idx >= 0)
                        obj.put(entry.getKey(), texts.get(idx));
                      else
                        substituteInPlace(entry.getValue(), texts);
                    }
                  } else if (node.isArray()) {
                    ArrayNode arr = (ArrayNode) node;
                    for (int j = 0; j < arr.size(); j++) {
                      int idx = placeholderIndex(arr.get(j), texts);
                      if (idx >= 0)
                        arr.set(j, TextNode.valueOf(texts.get(idx)));
                      else
                        substituteInPlace(arr.get(j), texts);
                    }
                  }
                }
          - id: SessionProcessor.placeholderIndex
            code: |2
                private int placeholderIndex(JsonNode value, List<String> texts) {
                  if (!value.isTextual())
                    return -1;
                  for (int idx = 0; idx < texts.size(); idx++) if (SessionRenderer.reasoningPlaceholder(idx).equals(value.asText()))
                    return idx;
                  return -1;
                }
          - id: SessionProcessor.consumeText
            code: |2
                private int consumeText(String[] lines, int start, Role role, SessionCallbacks<M> call, List<M> out) {
                  StringBuilder body = new StringBuilder();
                  int i = start;
                  while (i < lines.length && !isMarkerLine(lines[i])) {
                    if (body.length() > 0)
                      body.append("\n");
                    body.append(lines[i]);
                    i++;
                  }
                  String text = body.toString().strip();
                  if (!text.isEmpty())
                    out.add(call.message(role, text));
                  return i;
                }
          - id: SessionProcessor.consumeToolCall
            code: |2
                private int consumeToolCall(String[] lines, int start, SessionCallbacks<M> call, List<M> out) {
                  int[] range = fenceRange(lines, start);
                  if (range == null)
                    return start;
                  JsonNode node = readYaml(lines, range);
                  out.add(call.toolCall(new ToolCall(node.path("id").asText(""), node.path("tool").asText(""), node.path("arguments"))));
                  return range[1] + 1;
                }
          - id: SessionProcessor.consumeToolResult
            code: |2
                private int consumeToolResult(String[] lines, int start, SessionCallbacks<M> call, List<M> out) {
                  int[] range = fenceRange(lines, start);
                  if (range == null)
                    return start;
                  boolean json = "json".equalsIgnoreCase(fenceSpecifier(lines, range));
                  JsonNode node = json ? readJson(lines, range) : readYaml(lines, range);
                  out.add(call.toolResult(new ToolResult(node.path("id").asText(""), compact(node.path("result")), node)));
                  return range[1] + 1;
                }
          - id: SessionProcessor.compact
            code: |2
                private String compact(JsonNode result) {
                  if (result.isTextual())
                    return result.asText("");
                  if (result.isMissingNode() || result.isNull())
                    return "";
                  try {
                    return JSON.writeValueAsString(result);
                  } catch (Exception e) {
                    return result.toString();
                  }
                }
          - id: SessionProcessor.fenceRange
            code: |2
                private int[] fenceRange(String[] lines, int from) {
                  int i = from;
                  while (i < lines.length && lines[i].isBlank()) i++;
                  if (i >= lines.length || !lines[i].strip().startsWith("```"))
                    return null;
                  int start = i;
                  i++;
                  while (i < lines.length && !lines[i].strip().equals("```")) i++;
                  if (i >= lines.length)
                    return null;
                  return new int[] { start, i };
                }
          - id: SessionProcessor.readYaml
            code: |2
                private JsonNode readYaml(String[] lines, int[] range) {
                  StringBuilder body = new StringBuilder();
                  for (int j = range[0] + 1; j < range[1]; j++) body.append(lines[j]).append("\n");
                  try {
                    JsonNode node = yaml.readTree(body.toString());
                    return node == null ? NullNode.getInstance() : node;
                  } catch (Exception e) {
                    throw new IllegalStateException("Invalid YAML block: " + e.getMessage(), e);
                  }
                }
          - id: SessionProcessor.fenceSpecifier
            code: |2
                private String fenceSpecifier(String[] lines, int[] range) {
                  String head = lines[range[0]].strip();
                  return head.length() > 3 ? head.substring(3).strip() : "";
                }
          - id: SessionProcessor.readJson
            code: |2
                private JsonNode readJson(String[] lines, int[] range) {
                  StringBuilder body = new StringBuilder();
                  for (int j = range[0] + 1; j < range[1]; j++) body.append(lines[j]).append("\n");
                  try {
                    JsonNode node = JSON.readTree(body.toString());
                    return node == null ? NullNode.getInstance() : node;
                  } catch (Exception e) {
                    throw new IllegalStateException("Invalid JSON block: " + e.getMessage(), e);
                  }
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
        nodes:
        - id: 0gUTBT|9BG9gM
          code: |
            import java.util.Arrays;
            import java.util.List;
            import java.util.Map;
            import xy.ai.conscious.autoapprove.rules.RuleSettings;
            import xy.ai.conscious.core.AgentProfile;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.InputMode;
            import xy.ai.conscious.core.OutputMode;
            import xy.ai.conscious.model.CacheMode;
            import xy.ai.conscious.model.Model;
            import xy.ai.conscious.model.Reasoning;
            import xy.ai.conscious.tools.Hash;
        - id: FrozenConfig
          excert: "public class FrozenConfig {"
          children:
          - id: FrozenConfig.219SGp|lqBGa2
            code: |2
                public Model model;
                public String keys;
                public final AgentProfile profile;
                public final Reasoning reasoning;
                public final List<String> tools;
                public final String systemPrompt;
                public final Double topP;
                public final Double temperature;
                public final Long maxOutputTokens;
                public final Integer reasoningBudget;
                public final CacheMode cacheMode;
                public final OutputMode outputMode;
                /**
                 * Session-specific additional .mcpcignore allow lines. Not part of the hash:
                 * it can be changed at any time within the same session.
                 */
                public final String mcpcIgnoreAdditions;
                /**
                 * Rule id to settings deviating from the rule defaults. Not part of the hash:
                 * it only steers the evaluation of answers, not the session.
                 */
                public final Map<String, RuleSettings> ruleSettings;
                private String hash;
          - id: FrozenConfig.FrozenConfig
            code: |2
                private FrozenConfig(String keys, Model model, AgentProfile profile, Reasoning reasoning, List<String> tools, String systemPrompt, Double topP, Double temperature, Long maxOutputTokens, Integer reasoningBudget, CacheMode cacheMode, OutputMode outputMode, String mcpcIgnoreAdditions, Map<String, RuleSettings> ruleSettings) {
                  this.keys = keys;
                  this.model = model;
                  this.profile = profile;
                  this.reasoning = reasoning;
                  this.tools = tools;
                  this.systemPrompt = systemPrompt;
                  this.topP = topP;
                  this.temperature = temperature;
                  this.maxOutputTokens = maxOutputTokens;
                  this.reasoningBudget = reasoningBudget;
                  this.cacheMode = cacheMode;
                  this.outputMode = outputMode;
                  this.mcpcIgnoreAdditions = mcpcIgnoreAdditions;
                  this.ruleSettings = Map.copyOf(RuleSettings.copyOf(ruleSettings));
                }
          - id: FrozenConfig.copy
            code: |2
                public FrozenConfig copy() {
                  return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, outputMode, mcpcIgnoreAdditions, ruleSettings);
                }
          - id: FrozenConfig.withOutputMode
            code: |2
                public FrozenConfig withOutputMode(OutputMode mode) {
                  return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, mode, mcpcIgnoreAdditions, ruleSettings);
                }
          - id: FrozenConfig.from
            code: |2
                public static FrozenConfig from(ConfigManager cfg) {
                  String systemPrompt = null;
                  if (cfg.isInputEnabled(InputMode.SystemPrompt)) {
                    String[] rawPrompt = cfg.getSystemPrompt();
                    StringBuilder sb = new StringBuilder();
                    Arrays.stream(rawPrompt != null ? rawPrompt : new String[0]).filter(e -> !e.startsWith("#")).forEach(e -> sb.append("- ").append(e).append("\n"));
                    String freeText = cfg.getFreeText();
                    if (freeText != null && !freeText.isBlank())
                      sb.append("\n- ").append(freeText).append("\n");
                    systemPrompt = sb.toString();
                  }
                  String[] rawTools = cfg.isInputEnabled(InputMode.Tools) ? cfg.getEnabledTools() : null;
                  List<String> tools = List.of(rawTools != null ? rawTools : new String[0]);
                  String keys = cfg.getKeys();
                  for (String key : keys.split(",")) if (cfg.getModel().cap.acceptsKey(key))
                    keys = key;
                  return new FrozenConfig(keys, cfg.getModel(), cfg.getProfile(), cfg.getReasoning(), tools, systemPrompt, cfg.getTopP(), cfg.getTemperature(), cfg.getMaxOutputTokens(), cfg.getReasoningBudget(), cfg.getCacheMode(), cfg.getOuputMode(), cfg.getMcpcIgnoreAdditions(), cfg.getRuleSettings());
                }
          - id: FrozenConfig.getHash
            code: |2
                public String getHash() {
                  if (hash == null)
                    hash = computeHash();
                  return hash;
                }
          - id: FrozenConfig.computeHash
            code: |2
                private String computeHash() {
                  String input = (model != null ? model.apiName : "") + "|" + (profile != null ? profile.name : "") + "|" + (reasoning != null ? reasoning.name() : "") + "|" + String.join(",", tools) + "|" + systemPrompt + "|" + topP + "|" + temperature + "|" + maxOutputTokens + "|" + reasoningBudget;
                  return Hash.hash(input);
                }
```
/answer a47e-77-76 allow
ReasoningToken: 72
Control Request:
```yaml
id: a47e-78-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: systemPrompt|getSystemPrompt|\.systemPrompt
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
    file_exclude_mask:
    - InputStats.java
    - PresetsTab.java
    - SelectTab.java
    - EditTab.java
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: new SessionProcessor|SessionProcessor<|IIncludeAdapter
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: InputMode\.(Converter|Selection)
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "See how each connector consumes systemPrompt, where SessionProcessor/IIncludeAdapter are used, and the converter/selection mode usage"
```
/answer a47e-78-0 allow
Control Request:
```yaml
id: a47e-79-78
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/MementoConverter.java
          matches:
          - snap.systemPrompt = cfg.systemPrompt;
          - "public String[] systemPrompt;"
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          matches:
          - if (snap.systemPrompt != null)
          - cm.setSystemPrompt(snap.systemPrompt);
        - path: xy/ai/workbench/view/SessionDetailDialog.java
          matches:
          - "sb.append(\"\\nSystemprompt:\\n\").append(p.systemPrompt != null ? p.systemPrompt : \"\");"
        - path: xy/ai/conscious/connector/SessionParameters.java
          matches:
          - public final String systemPrompt;
          - "public SessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
          - this.systemPrompt = systemPrompt;
          - "&& Objects.equals(cfg.systemPrompt, systemPrompt) //"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - system.add(textBlock(fc.systemPrompt));
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          matches:
          - "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
          - "super(cwd, systemPrompt, tools, model, reasoning, agentProfile, cacheMode, filePath, null, null, null);"
          - "cmd.add(systemPrompt != null ? systemPrompt : \"\");"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - part.setInstructions(new xy.ai.workbench.connector.openapi.deepseek.operators.AnyOfInstructions(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - request.setSystemInstruction(fc.systemPrompt);
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: xy/ai/conscious/connector/mcp/MCPRequest.java
          matches:
          - public final String systemPrompt;
          - "public MCPRequest(String id, String systemPrompt, List<String> tools, String mcpcIgnoreAdditions, Command command, String yamlBlock) {"
          - this.systemPrompt = systemPrompt;
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/core/ConfigManager.java
          notice: 1 additional matches hidden
          matches:
          - private List<Consumer<SessionConfig>> systemPromptObs = new ArrayList<>();
          - systemPromptObs.clear();
          - systemPromptObs.forEach(c -> c.accept(cfg));
          - "public void setSystemPrompt(String[] systemPrompt) {"
          - "if (Arrays.equals(this.getSystemPrompt(), systemPrompt))"
          - cfg.setSystemPrompt(systemPrompt);
          - "public String[] getSystemPrompt() {"
          - return cfg.getSystemPrompt();
        - path: xy/ai/conscious/core/SessionConfig.java
          notice: 1 additional matches hidden
          matches:
          - "public String[] systemPrompt = new String[] {"
          - "this.systemPrompt = other.systemPrompt != null ? other.systemPrompt.clone() : null;"
          - "public String[] getSystemPrompt() {"
          - return systemPrompt;
          - "public void setSystemPrompt(String[] systemPrompt) {"
        - path: xy/ai/conscious/harness/FrozenConfig.java
          notice: 1 additional matches hidden
          matches:
          - public final String systemPrompt;
          - "private FrozenConfig(String keys, Model model, AgentProfile profile, Reasoning reasoning, List<String> tools, String systemPrompt, Double topP, Double…tputTokens, Integer reasoningBudget, CacheMode cacheMode, OutputMode outputMode, String mcpcIgnoreAdditions, Map<String, RuleSettings> ruleSettings) {"
          - this.systemPrompt = systemPrompt;
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, outputMode, mcpcIgnoreAdditions, ruleSettings);"
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, mode, mcpcIgnoreAdditions, ruleSettings);"
          - String systemPrompt = null;
          - "String[] rawPrompt = cfg.getSystemPrompt();"
          - systemPrompt = sb.toString();
          - "return new FrozenConfig(keys, cfg.getModel(), cfg.getProfile(), cfg.getReasoning(), tools, systemPrompt, cfg.getTopP(), cfg.getTemperature(), cfg.getMaxOutputTokens(), cfg.getReasoningBudget(), cfg.getCacheMode(), cfg.getOuputMode(), cfg.getMcpcIgnoreAdditions(), cfg.getRuleSettings());"
          - "* systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget."
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
        warnings:
        - "Limit of 50 matches reached (total 53); narrow pattern, directory or the file/dir masks."
        - 1 match line(s) exceeded 300 characters and were shortened in the middle.
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/IncludeAdapter.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public class IncludeAdapter implements IIncludeAdapter {"
        - path: xy/ai/conscious/autoapprove/AnswerParser.java
          matches:
          - private static final SessionProcessor<Object> PROCESSOR = new SessionProcessor<>(null);
        - path: xy/ai/conscious/commands/include/AdapterIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - private final IIncludeAdapter adapter;
          - "protected AdapterIncludeCommand(IIncludeAdapter adapter) {"
          - "protected IIncludeAdapter requireAdapter() {"
          - throw new IllegalStateException("No IIncludeAdapter configured for this SessionProcessor");
        - path: xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public ContextPromptIncludeCommand(IIncludeAdapter adapter) {"
        - path: xy/ai/conscious/commands/include/CursorIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public CursorIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter.EditorState state = requireAdapter().activeEditor();
        - path: xy/ai/conscious/commands/include/DirectoryIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public DirectoryIncludeCommand(IIncludeAdapter adapter, PathIncludeCommand<M> pathCommand) {"
          - "for (IIncludeAdapter.Entry entry : requireAdapter().selectedDirectories()) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
        - path: xy/ai/conscious/commands/include/EditorIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public EditorIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter.EditorState state = requireAdapter().activeEditor();
        - path: xy/ai/conscious/commands/include/FileIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public FileIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter adapter = requireAdapter();
        - path: xy/ai/conscious/commands/include/FilesIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public FilesIncludeCommand(IIncludeAdapter adapter) {"
          - "for (IIncludeAdapter.Entry entry : requireAdapter().files(IncludeArgs.path(arg))) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
        - path: xy/ai/conscious/commands/include/IncludeCommandRegistry.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public IncludeCommandRegistry(IIncludeAdapter adapter) {"
        - path: xy/ai/conscious/commands/include/SearchIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public SearchIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter a = requireAdapter();
          - "for (IIncludeAdapter.Entry entry : a.searchFiles()) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
          - List<IIncludeAdapter.Match> matches = a.searchMatches();
          - "private String renderMatches(List<IIncludeAdapter.Match> matches) {"
          - "for (IIncludeAdapter.Match match : matches) {"
        - path: xy/ai/conscious/connector/AdaptingConnector.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public AdaptingConnector(ConfigManager cfg, CCSessionManager sessionManager, MCPClient mcpClient, IIncludeAdapter includeAdapter, IMCPCLauncher mcpc) {"
          - sessionProcessor = new SessionProcessor<>(includeAdapter);
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - private final SessionProcessor<Void> sessionProcessor;
          - "public ClaudeConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<Void> sessionProcessor) {"
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdapter, MCPCEndpoint mcpc) {"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - private final SessionProcessor<ObjectNode> sessionProcessor;
          - "public DeepSeekConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<ObjectNode> sessionProcessor) {"
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          notice: 1 additional matches hidden
          matches:
          - private final SessionProcessor<OneOfStepsElement> sessionProcessor;
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          notice: 1 additional matches hidden
          matches:
          - private final SessionProcessor<ObjectNode> sessionProcessor;
        - path: xy/ai/conscious/harness/IIncludeAdapter.java
          matches:
          - "public interface IIncludeAdapter {"
        - path: xy/ai/conscious/harness/IncludeProcessor.java
          matches:
          - "public IncludeProcessor(IIncludeAdapter adapter) {"
        - path: xy/ai/conscious/harness/SessionProcessor.java
          notice: 1 additional matches hidden
          matches:
          - "* kinds delegate to an injected {@link IIncludeAdapter}, keeping this class"
          - "* stateless besides the injected {@link IIncludeAdapter}."
          - "public class SessionProcessor<M> implements ISessionIncludeProcessor<M> {"
        warnings:
        - "Limit of 50 matches reached (total 53); narrow pattern, directory or the file/dir masks."
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/workbench/editor/EditorChangeListener.java
          matches:
          - inputStatObs.forEach(c -> c.accept(InputMode.Selection));
          - inputStatObs.forEach(c -> c.accept(InputMode.Converter));
          - Display.getDefault().asyncExec(() -> inputStatObs.forEach(c -> c.accept(InputMode.Selection)));
        - path: xy/ai/conscious/core/ConfigManager.java
          matches:
          - "if (enable && (mode == InputMode.Converter || mode == InputMode.Selection)) {"
          - "InputMode other = mode == InputMode.Converter ? InputMode.Selection : InputMode.Converter;"
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - arg.processorEnabled = cfg.isInputEnabled(InputMode.Converter);
          - boolean useSelection = cfg.isInputEnabled(InputMode.Selection);
```
/answer a47e-79-78 allow
ReasoningToken: 266
Control Request:
```yaml
id: a47e-7a-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptInputHandler.java
    regexp: .*
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionCallbacks.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/PathIncludeCommand.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
    regexp: .*
  reason: "Read prompt handler, callbacks, and include commands to understand what includes emit"
```
/answer a47e-7a-0 allow
Control Request:
```yaml
id: a47e-7b-7a
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptInputHandler.java
        nodes:
        - id: f5WnFj|DDzGM8
          code: |
            import java.util.regex.Matcher;
            import java.util.regex.Pattern;
            import xy.ai.conscious.api.IActiveEditor;
            import xy.ai.conscious.api.IActiveEditor.Selection;
            import xy.ai.conscious.api.IExecutor;
            import xy.ai.conscious.commands.AnswerCommand;
            import xy.ai.conscious.commands.CallEditCommand;
            import xy.ai.conscious.commands.Command;
            import xy.ai.conscious.commands.CommandRegistry;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.IEditorInterface;
            import xy.ai.conscious.core.InputMode;
            import java.util.Arrays;
            import xy.ai.conscious.commands.CallCommand;
            import xy.ai.conscious.commands.PromptCommand;
            import java.util.List;
        - id: PromptInputHandler
          excert: "/**  * Input handling extracted from {"
          docstring: "Input handling extracted from {@link PromptHandler}: aggregates editor/config"
          children:
          - id: PromptInputHandler.3vFeve|ODKP5L
            code: |2
                private static final Pattern YAML_BLOCK = Pattern.compile("^```yaml\\R(.*?)^```$", Pattern.MULTILINE | Pattern.DOTALL);
                private final ConfigManager cfg;
                private final IActiveEditor editorListener;
          - id: PromptInputHandler.PromptInputHandler
            code: |2
                public PromptInputHandler(ConfigManager cfg, IActiveEditor editorListener) {
                  this.cfg = cfg;
                  this.editorListener = editorListener;
                }
          - id: PromptInputHandler.buildPrompt
            code: |2
                public Prompt buildPrompt(IExecutor exec, boolean batch) {
                  PromptArguments arg = new PromptArguments();
                  exec.syncExec(() -> {
                    captureOperatorContext(arg);
                    readOperatorInput(arg);
                  });
                  cfg.promptTriggered();
                  return buildPrompt(arg, batch, FrozenConfig.from(cfg), null);
                }
          - id: PromptInputHandler.captureOperatorContext
            code: "  private void captureOperatorContext(PromptArguments arg) {\n\t    arg.setEditor(editorListener.getLastTextEditor());\n\t    if (arg.getEditor() == null)\n\t        throw new IllegalArgumentException(\"Result editor unset\");\n\t    arg.absoluteFilePath = editorListener.resolveAbsoluteFilePath();\n\t    arg.project = editorListener.resolveProjectPath();\n  }\n"
          - id: PromptInputHandler.readOperatorInput
            code: "  private void readOperatorInput(PromptArguments arg) {\n\t    arg.processorEnabled = cfg.isInputEnabled(InputMode.Converter);\n\t    boolean useSelection = cfg.isInputEnabled(InputMode.Selection);\n\t    if (!useSelection && !arg.processorEnabled)\n\t      return;\n\t    Selection selected = useSelection ? editorListener.getSelection() : editorListener.getFileContent();\n\t    checkPromptTags(selected);\n\t    if (useSelection)\n\t      detectSelection(selected, arg, true);\n\t    else\n\t      detectFullFile(selected, arg);\n  }\n"
          - id: PromptInputHandler.checkPromptTags
            code: |2
                private static void checkPromptTags(Selection selection) {
                  if (selection == null || selection.selection() == null)
                    return;
                  for (String line : selection.selection()) if (IEditorInterface.containsPromptTag(line))
                    throw new IllegalStateException("Prompt accidentally triggered on a line containing a prompt tag");
                }
          - id: PromptInputHandler.buildPrompt_2
            code: |2
                private Prompt buildPrompt(PromptArguments arg, boolean batch, FrozenConfig frozen, Prompt origin) {
                  if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
                    throw new IllegalArgumentException("Input and System Prompt and Command Empty");
                  if (arg.command instanceof CallCommand)
                    arg.origin = origin != null ? origin : new Prompt(List.of(), batch, frozen.copy(), contextOf(arg));
                  return new Prompt(arg.inputs, batch, frozen, arg);
                }
          - id: PromptInputHandler.followUp
            code: |2
                public Prompt followUp(Prompt origin, Selection sel) {
                  PromptArguments arg = contextOf(origin.arg);
                  boolean fullFile = isPrompt(sel);
                  if (fullFile)
                    sel = withPrompt(editorListener.getFileContent(arg.absoluteFilePath), arg.absoluteFilePath);
                  checkPromptTags(sel);
                  if (fullFile)
                    detectFullFile(sel, arg);
                  else
                    detectSelection(sel, arg, false);
                  return buildPrompt(arg, origin.batch, origin.config.copy(), origin);
                }
          - id: PromptInputHandler.contextOf
            code: |2
                private static PromptArguments contextOf(PromptArguments from) {
                  PromptArguments arg = new PromptArguments();
                  arg.setEditor(from.getEditor());
                  arg.absoluteFilePath = from.absoluteFilePath;
                  arg.project = from.project;
                  arg.processorEnabled = from.processorEnabled;
                  arg.sessionUuid = from.sessionUuid;
                  return arg;
                }
          - id: PromptInputHandler.isPrompt
            code: |2
                private static boolean isPrompt(Selection sel) {
                  return sel != null && sel.selection() != null && sel.selection().length == 1 && CommandRegistry.detect(sel.selection()[0]) instanceof PromptCommand;
                }
          - id: PromptInputHandler.withPrompt
            code: |2
                private static Selection withPrompt(Selection file, String path) {
                  if (file == null || file.selection() == null)
                    throw new IllegalStateException("File content unavailable: " + path);
                  String[] lines = Arrays.copyOf(file.selection(), file.selection().length + 1);
                  lines[lines.length - 1] = PromptCommand.CMD_PROMPT;
                  return new Selection(lines, null);
                }
          - id: PromptInputHandler.detectSelection
            code: |2
                private void detectSelection(Selection sel, PromptArguments arg, boolean useActiveCursor) {
                  if (sel == null || sel.selection() == null || sel.selection().length == 0)
                    return;
                  String[] lines = sel.selection();
                  if (lines.length > 1) {
                    // selection solely of a YAML block
                    String text = String.join(System.lineSeparator(), lines);
                    Command blockCmd = CommandRegistry.detect(text);
                    if (blockCmd instanceof CallEditCommand) {
                      arg.command = blockCmd;
                      return;
                    }
                    arg.inputs.add(IActiveEditor.removeCommentLines(sel));
                    // An /answer command starting at the beginning of the block spans the
                    // whole selection, allowing a multi-line reason/hint for
                    // allow and deny alike.
                    if (blockCmd instanceof AnswerCommand ac) {
                      arg.command = blockCmd;
                      arg.yaml = captureYamlBlock(lines, 0);
                      ac.setYaml(arg.yaml);
                    } else // multi-line command takes precedence over a trailing command
                    if (!detectedCmd(lines[0], lines, 0, arg))
                      detectedCmd(lines[lines.length - 1], lines, lines.length - 1, arg);
                    return;
                  }
                  arg.inputs.add(lines[0]);
                  // Cursor-only (no real selection): "lines" is just the current line, so a
                  // preceding ```yaml block cannot be found within it. Fall back to the full
                  // document to locate the block before the cursor line.
                  if (detectedCmd(lines[0], lines, 0, arg) && arg.yaml == null && useActiveCursor) {
                    Selection full = editorListener.getFileContent();
                    if (full != null && full.selection() != null && full.cursorOffset() != null) {
                      arg.yaml = captureYamlBlock(full.selection(), full.cursorOffset());
                      if (arg.command instanceof AnswerCommand ac)
                        ac.setYaml(arg.yaml);
                    }
                  }
                }
          - id: PromptInputHandler.detectFullFile
            code: |2
                private void detectFullFile(Selection content, PromptArguments arg) {
                  if (content == null || content.selection() == null || content.selection().length == 0)
                    return;
                  String[] lines = content.selection();
                  arg.inputs.add(String.join("\n", lines));
                  Integer cursorLine = content.cursorOffset();
                  if (cursorLine != null && cursorLine >= 0 && cursorLine < lines.length && detectedCmd(lines[cursorLine], lines, cursorLine, arg))
                    return;
                  int lastLine = lines.length - 1;
                  detectedCmd(lines[lastLine], lines, lastLine, arg);
                }
          - id: PromptInputHandler.detectedCmd
            code: |2
                private static boolean detectedCmd(String line, String[] lines, int lineIndex, PromptArguments arg) {
                  Command cmd = CommandRegistry.detect(line);
                  if (cmd == null)
                    return false;
                  arg.command = cmd;
                  arg.yaml = captureYamlBlock(lines, lineIndex);
                  if (cmd instanceof AnswerCommand ac)
                    ac.setYaml(arg.yaml);
                  return true;
                }
          - id: PromptInputHandler.captureYamlBlock
            code: |2
                private static String captureYamlBlock(String[] lines, int lineIndex) {
                  StringBuilder prefix = new StringBuilder();
                  for (int i = 0; i < lineIndex && i < lines.length; i++) prefix.append(lines[i]).append("\n");
                  Matcher m = YAML_BLOCK.matcher(prefix);
                  String last = null;
                  while (m.find()) last = m.group(1);
                  return last;
                }
          - id: PromptInputHandler.ParsedCommand
            code: |2
                public record ParsedCommand(Command command, String yaml) {
                }
          - id: PromptInputHandler.parseTrailingCommand
            code: |2
                public static ParsedCommand parseTrailingCommand(String text) {
                  if (text == null || text.isBlank())
                    return null;
                  String[] lines = text.stripTrailing().split("\\R");
                  int last = lines.length - 1;
                  PromptArguments arg = new PromptArguments();
                  if (!detectedCmd(lines[last], lines, last, arg))
                    return null;
                  return new ParsedCommand(arg.command, arg.yaml);
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionCallbacks.java
        nodes:
        - id: tVq2dM|YlVHlq
          code: |
            import java.util.List;
            import java.util.ArrayList;
            import java.nio.file.Path;
            import xy.ai.conscious.model.StatusStats;
        - id: SessionCallbacks
          excert: "/**  * Connector callback set invoked by {"
          docstring: "Connector callback set invoked by {@link SessionProcessor}, in document"
          children:
          - id: SessionCallbacks.message
            code: |2
                M message(Role role, String text);
          - id: SessionCallbacks.restoreCache
            code: |2
                default void restoreCache(Path source) {
                }
          - id: SessionCallbacks.resultLine
            code: |2
                default void resultLine(StatusStats status) {
                }
          - id: SessionCallbacks.reasoning
            code: |2
                default M reasoning(Role role, List<String> texts, String meta) {
                  return message(role, SessionRenderer.reasoning(texts, "{}"));
                }
          - id: SessionCallbacks.toolCall
            code: |2
                default M toolCall(ToolCall call) {
                  return message(Role.Agent, SessionRenderer.toolCall(call));
                }
          - id: SessionCallbacks.toolResult
            code: |2
                default M toolResult(ToolResult result) {
                  return message(Role.User, SessionRenderer.toolResult(result));
                }
          - id: SessionCallbacks.includedFile
            code: |2
                default M includedFile(ToolResult result) {
                  return toolResult(result);
                }
          - id: SessionCallbacks.Request
            excert: /**  * Base for provider callbacks that replay a complete session.  */ abstract…
            docstring: Base for provider callbacks that replay a complete session.
            children:
            - id: SessionCallbacks.Request.XZbHip|X4Inkw
              code: |2
                    private List<String> openCalls = new ArrayList<>();
            - id: SessionCallbacks.Request.toolCall
              code: |2
                    @Override
                    public final M toolCall(ToolCall call) {
                      if (call.id != null && !call.id.isBlank())
                        openCalls.add(call.id);
                      return renderToolCall(call);
                    }
            - id: SessionCallbacks.Request.toolResult
              code: |2
                    @Override
                    public final M toolResult(ToolResult result) {
                      if (!openCalls.remove(result.id))
                        throw new IllegalStateException("Tool result without matching call: " + (result.id == null || result.id.isBlank() ? "<missing id>" : result.id));
                      return renderToolResult(result);
                    }
            - id: SessionCallbacks.Request.includedFile
              code: |2
                    @Override
                    public final M includedFile(ToolResult result) {
                      return message(Role.User, SessionRenderer.toolResult(result));
                    }
            - id: SessionCallbacks.Request.renderToolCall
              code: |2
                    protected M renderToolCall(ToolCall call) {
                      return SessionCallbacks.super.toolCall(call);
                    }
            - id: SessionCallbacks.Request.renderToolResult
              code: |2
                    protected M renderToolResult(ToolResult result) {
                      return SessionCallbacks.super.toolResult(result);
                    }
            - id: SessionCallbacks.Request.assertFullfilledTool
              code: |2
                    public void assertFullfilledTool() {
                      if (!openCalls.isEmpty())
                        throw new IllegalStateException("Calls without results: " + openCalls);
                    }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
        nodes:
        - id: g88odJ|vjpE2Y
          code: |
            import java.nio.file.Path;
            import java.util.List;
            import xy.ai.conscious.harness.IIncludeAdapter;
            import xy.ai.conscious.harness.ISessionIncludeProcessor;
            import xy.ai.conscious.harness.SessionCallbacks;
            import xy.ai.conscious.harness.ToolResult;
        - id: FileIncludeCommand
          excert: "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: FileIncludeCommand.FileIncludeCommand
            code: |2
                public FileIncludeCommand(IIncludeAdapter adapter) {
                  super(adapter);
                }
          - id: FileIncludeCommand.kind
            code: |2
                @Override
                public String kind() {
                  return "file";
                }
          - id: FileIncludeCommand.execute
            code: |2
                @Override
                public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  IncludeArgs.FileTarget target = IncludeArgs.fileTarget(arg);
                  IncludeArgs.ByteRange range = target.range();
                  IIncludeAdapter adapter = requireAdapter();
                  String content = range == null ? adapter.file(target.path()) : adapter.file(target.path(), range.start(), range.length());
                  if (content != null)
                    out.add(call.includedFile(new ToolResult(target.path(), content)));
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/PathIncludeCommand.java
        nodes:
        - id: KyesN2|Wm65kp
          code: |
            import java.io.IOException;
            import java.nio.file.Files;
            import java.nio.file.Path;
            import java.nio.file.Paths;
            import java.util.ArrayList;
            import java.util.List;
            import xy.ai.conscious.harness.IncludeCycleException;
            import xy.ai.conscious.harness.ISessionIncludeProcessor;
            import xy.ai.conscious.harness.SessionCallbacks;
            import java.nio.channels.Channels;
            import java.nio.channels.SeekableByteChannel;
            import java.nio.charset.StandardCharsets;
        - id: PathIncludeCommand
          excert: "public class PathIncludeCommand<M> implements IIncludeCommand<M> {"
          children:
          - id: PathIncludeCommand.kind
            code: |2
                @Override
                public String kind() {
                  return null;
                }
          - id: PathIncludeCommand.execute
            code: |2
                @Override
                public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  IncludeArgs.FileTarget target = IncludeArgs.fileTarget(arg);
                  if (target.path().isBlank())
                    throw new IllegalStateException("Include path must not be empty");
                  Path source = Paths.get(target.path());
                  call.restoreCache(source.toAbsolutePath().normalize());
                  includePath(source, target.range(), chain, call, out, recursiv);
                }
          - id: PathIncludeCommand.includePath
            code: |2
                void includePath(Path target, IncludeArgs.ByteRange range, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  Path path = target.toAbsolutePath().normalize();
                  if (chain.contains(path))
                    throw new IncludeCycleException(path.toString());
                  String content;
                  try {
                    content = range == null ? Files.readString(path) : readRange(path, range);
                  } catch (IOException e) {
                    throw new IllegalStateException("Could not read include target: " + path, e);
                  }
                  List<Path> nested = new ArrayList<>(chain);
                  nested.add(path);
                  recursiv.processText(content, nested, call, out, recursiv);
                }
          - id: PathIncludeCommand.readRange
            code: |2
                private String readRange(Path path, IncludeArgs.ByteRange range) throws IOException {
                  try (SeekableByteChannel channel = Files.newByteChannel(path)) {
                    channel.position(range.start());
                    return new String(Channels.newInputStream(channel).readNBytes(range.length()), StandardCharsets.UTF_8);
                  }
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
        nodes:
        - id: Gwqkgi|ZNTkV4
          code: |
            import java.nio.file.Path;
            import java.util.List;

            import xy.ai.conscious.harness.IIncludeAdapter;
            import xy.ai.conscious.harness.ISessionIncludeProcessor;
            import xy.ai.conscious.harness.Role;
            import xy.ai.conscious.harness.SessionCallbacks;
        - id: ContextPromptIncludeCommand
          excert: "public class ContextPromptIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: ContextPromptIncludeCommand.ContextPromptIncludeCommand
            code: |2
                public ContextPromptIncludeCommand(IIncludeAdapter adapter) {
                  super(adapter);
                }
          - id: ContextPromptIncludeCommand.kind
            code: |2
                @Override
                public String kind() {
                  return "contextprompt";
                }
          - id: ContextPromptIncludeCommand.execute
            code: |2
                @Override
                public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  String text = requireAdapter().contextPrompt(arg);
                  if (text != null && !text.isBlank())
                    out.add(call.message(Role.User, text.strip()));
                }
```
/answer a47e-7b-7a allow
ReasoningToken: 2072
Control Request:
```yaml
id: a47e-7c-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector
    pattern: sessionProcessor|includeProcessor|SessionCallbacks|systemPrompt
    file_include_mask:
    - '*.java'
    intent: retrieve_context
    limit: 50
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/AdaptingConnector.java
    regexp: .*
  reason: Inspect connector code around systemPrompt usage and callbacks creation
```
/answer a47e-7c-0 allow
Control Request:
```yaml
id: a47e-7d-7c
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector
        matches:
        - path: AdaptingConnector.java
          nodes:
          - id: AdaptingConnector.VG9tFx|iQKf7Q
            matches:
            - private SessionProcessor sessionProcessor;
          - id: AdaptingConnector.AdaptingConnector
            matches:
            - sessionProcessor = new SessionProcessor<>(includeAdapter);
            - "batchChad = new OpenAIBatchConnector(cfg, chad = new OpenAIConnector(mcpClient, endpoint, sessionProcessor, mcpc));"
            - "gemini = new GeminiConnector(mcpClient, endpoint, sessionProcessor);"
            - "batchClaude = new ClaudeBatchConnector(cfg, claude = new ClaudeConnector(mcpClient, endpoint, sessionProcessor));"
            - "deepseek = new DeepSeekConnector(mcpClient, endpoint, sessionProcessor);"
        - path: SessionParameters.java
          nodes:
          - id: SessionParameters.e7vy43|Ug0X4f
            matches:
            - public final String systemPrompt;
          - id: SessionParameters.SessionParameters
            matches:
            - "public SessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
            - this.systemPrompt = systemPrompt;
          - id: SessionParameters.equalsConfig
            matches:
            - "&& Objects.equals(cfg.systemPrompt, systemPrompt) //"
        - path: claude/ClaudeConnector.java
          notice: 1 additional matches hidden
          nodes:
          - id: GwlVvM|R0iJRZ
            matches:
            - import xy.ai.conscious.harness.SessionCallbacks;
          - id: ClaudeConnector.xtw3Na|eO2So5
            matches:
            - private final SessionProcessor<Void> sessionProcessor;
          - id: ClaudeConnector.ClaudeConnector
            matches:
            - "public ClaudeConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<Void> sessionProcessor) {"
            - this.sessionProcessor = sessionProcessor;
          - id: ClaudeConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - system.add(textBlock(fc.systemPrompt));
            - "SessionCallbacks.Request<Void> cb = new SessionCallbacks.Request<>() {"
        - path: claudecode/CCConnector.java
          notice: 1 additional matches hidden
          nodes:
          - id: XMRg0E|WqgNQo
            matches:
            - import xy.ai.conscious.harness.SessionCallbacks;
          - id: CCConnector.gou8f5|HpLhDC
            matches:
            - private final SessionCallbacks<String> callbacks = new SessionRequestCallbacks();
            - private final IncludeProcessor<String> includeProcessor;
          - id: CCConnector.CCConnector
            matches:
            - this.includeProcessor = new IncludeProcessor<>(includeAdapter);
          - id: CCConnector.createRequest
            matches:
            - "includeProcessor.processText(input, List.of(), callbacks, out, includeProcessor);"
          - id: CCConnector.SessionRequestCallbacks
            matches:
            - "private static class SessionRequestCallbacks implements SessionCallbacks<String> {"
        - path: claudecode/CCSessionParameters.java
          notice: 1 additional matches hidden
          nodes:
          - id: CCSessionParameters.CCSessionParameters
            matches:
            - "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
            - "super(cwd, systemPrompt, tools, model, reasoning, agentProfile, cacheMode, filePath, null, null, null);"
        - path: deepseek/DeepSeekConnector.java
          notice: 1 additional matches hidden
          nodes:
          - id: nhiMDD|HOLVZ4
            matches:
            - import xy.ai.conscious.harness.SessionCallbacks;
          - id: DeepSeekConnector.CqKWSR|62TScW
            matches:
            - private final SessionProcessor<ObjectNode> sessionProcessor;
          - id: DeepSeekConnector.DeepSeekConnector
            matches:
            - "public DeepSeekConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<ObjectNode> sessionProcessor) {"
            - this.sessionProcessor = sessionProcessor;
          - id: DeepSeekConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - part.setInstructions(new xy.ai.workbench.connector.openapi.deepseek.operators.AnyOfInstructions(TextNode.valueOf(fc.systemPrompt)));
            - "for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);"
        - path: google/GeminiConnector.java
          notice: 1 additional matches hidden
          nodes:
          - id: B5LF38|EqFjs0
            matches:
            - import xy.ai.conscious.harness.SessionCallbacks;
          - id: GeminiConnector.KQFw56|fxO1bp
            matches:
            - private final SessionProcessor<OneOfStepsElement> sessionProcessor;
          - id: GeminiConnector.GeminiConnector
            matches:
            - "public GeminiConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<OneOfStepsElement> sessionProcessor) {"
            - this.sessionProcessor = sessionProcessor;
          - id: GeminiConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - request.setSystemInstruction(fc.systemPrompt);
            - "List<OneOfStepsElement> steps = sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callback);"
          - id: GeminiConnector.SessionConversion
            matches:
            - "static class SessionConversion implements SessionCallbacks<OneOfStepsElement> {"
        - path: mcp/MCPConnector.java
          nodes:
          - id: MCPConnector.createRequest
            matches:
            - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: mcp/MCPRequest.java
          notice: 1 additional matches hidden
          nodes:
          - id: MCPRequest.71UuDv|KGsBA5
            matches:
            - public final String systemPrompt;
          - id: MCPRequest.MCPRequest
            matches:
            - "public MCPRequest(String id, String systemPrompt, List<String> tools, String mcpcIgnoreAdditions, Command command, String yamlBlock) {"
        - path: openai/OpenAIConnector.java
          notice: 1 additional matches hidden
          nodes:
          - id: v824zL|cUcO5I
            matches:
            - import xy.ai.conscious.harness.SessionCallbacks;
          - id: OpenAIConnector.OoO9RZ|YEulJ3
            matches:
            - private final SessionProcessor<ObjectNode> sessionProcessor;
          - id: OpenAIConnector.OpenAIConnector
            matches:
            - "public OpenAIConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<ObjectNode> sessionProcessor, IMCPCLauncher launcher) {"
            - this.sessionProcessor = sessionProcessor;
          - id: OpenAIConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
            - "for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);"
        warnings:
        - "Limit of 50 matches reached (total 57); narrow pattern, directory or the file/dir masks."
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/AdaptingConnector.java
        nodes:
        - id: aXpqw4|P09Koy
          code: |
            import java.util.Collection;
            import java.util.List;
            import xy.ai.conscious.api.IExecutor.IProgress;
            import xy.ai.conscious.api.ext.IMCPCLauncher;
            import xy.ai.conscious.batch.NewBatch;
            import xy.ai.conscious.connector.claude.ClaudeBatch;
            import xy.ai.conscious.connector.claude.ClaudeBatchConnector;
            import xy.ai.conscious.connector.claude.ClaudeConnector;
            import xy.ai.conscious.connector.claude.ClaudeRequest;
            import xy.ai.conscious.connector.claude.ClaudeResponse;
            import xy.ai.conscious.connector.claudecode.CCConnector;
            import xy.ai.conscious.connector.claudecode.CCRequest;
            import xy.ai.conscious.connector.claudecode.CCResponse;
            import xy.ai.conscious.connector.claudecode.CCSessionManager;
            import xy.ai.conscious.connector.deepseek.DeepSeekConnector;
            import xy.ai.conscious.connector.deepseek.DeepSeekRequest;
            import xy.ai.conscious.connector.deepseek.DeepSeekResponse;
            import xy.ai.conscious.connector.google.GeminiBatch;
            import xy.ai.conscious.connector.google.GeminiBatchConnector;
        - id: bIIjix|ofHUDU
          code: |
            import xy.ai.conscious.connector.google.GeminiConnector;
            import xy.ai.conscious.connector.google.GeminiRequest;
            import xy.ai.conscious.connector.google.GeminiResponse;
            import xy.ai.conscious.connector.mcp.MCPClient;
            import xy.ai.conscious.connector.mcp.MCPConnector;
            import xy.ai.conscious.connector.mcp.MCPRequest;
            import xy.ai.conscious.connector.mcp.MCPResponse;
            import xy.ai.conscious.connector.openai.OpenAIBatch;
            import xy.ai.conscious.connector.openai.OpenAIBatchConnector;
            import xy.ai.conscious.connector.openai.OpenAIConnector;
            import xy.ai.conscious.connector.openai.OpenAIRequest;
            import xy.ai.conscious.connector.openai.OpenAIResponse;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.harness.IIncludeAdapter;
            import xy.ai.conscious.harness.Prompt;
            import xy.ai.conscious.harness.SessionProcessor;
            import xy.ai.conscious.model.AIAnswer;
            import xy.ai.conscious.model.IModelRequest;
            import xy.ai.conscious.model.IModelResponse;
            import xy.ai.conscious.model.Model;
        - id: Ioy0ZS|Bkx9sO
          code: |
            import xy.ai.conscious.model.Model.KeyPattern;
            import java.util.function.Consumer;
            import xy.ai.conscious.connector.claudecode.ControlApproval;
            import xy.ai.conscious.connector.mcp.MCPCEndpoint;
        - id: AdaptingConnector
          excert: "public class AdaptingConnector implements IAIConnector<IModelRequest, IModelRes…"
          children:
          - id: AdaptingConnector.VG9tFx|iQKf7Q
            code: |2
                private ConfigManager cfg;
                private OpenAIConnector chad;
                private IAIBatchConnector batchChad;
                private GeminiConnector gemini;
                private IAIBatchConnector batchGemini;
                private ClaudeConnector claude;
                private IAIBatchConnector batchClaude;
                private CCConnector claudeCode;
                private DeepSeekConnector deepseek;
                private MCPConnector mcp;
                private IAIBatchConnector newBatch;
                @SuppressWarnings("rawtypes")
                private SessionProcessor sessionProcessor;
          - id: AdaptingConnector.AdaptingConnector
            code: |2
                @SuppressWarnings("unchecked")
                public AdaptingConnector(ConfigManager cfg, CCSessionManager sessionManager, MCPClient mcpClient, IIncludeAdapter includeAdapter, IMCPCLauncher mcpc) {
                  this.cfg = cfg;
                  sessionProcessor = new SessionProcessor<>(includeAdapter);
                  MCPCEndpoint endpoint = new MCPCEndpoint(mcpc);
                  batchChad = new OpenAIBatchConnector(cfg, chad = new OpenAIConnector(mcpClient, endpoint, sessionProcessor, mcpc));
                  gemini = new GeminiConnector(mcpClient, endpoint, sessionProcessor);
                  batchGemini = new GeminiBatchConnector(cfg);
                  batchClaude = new ClaudeBatchConnector(cfg, claude = new ClaudeConnector(mcpClient, endpoint, sessionProcessor));
                  deepseek = new DeepSeekConnector(mcpClient, endpoint, sessionProcessor);
                  claudeCode = new CCConnector(sessionManager, includeAdapter, endpoint);
                  mcp = new MCPConnector(mcpClient, endpoint);
                  newBatch = new NewBatchConnector();
                }
          - id: AdaptingConnector.addApprovalListener
            code: |2
                public void addApprovalListener(Consumer<ControlApproval> listener) {
                  claudeCode.addApprovalListener(listener);
                }
          - id: AdaptingConnector.getSupportedKeyPattern
            code: |2
                @Override
                public KeyPattern getSupportedKeyPattern() {
                  return KeyPattern.None;
                }
          - id: AdaptingConnector.getConnector
            code: |2
                private IAIConnector<? extends IModelRequest, ? extends IModelResponse> getConnector(Model model) {
                  switch(model.cap.getKeyPattern()) {
                    case OpenAI:
                      return chad;
                    case Gemini:
                      return gemini;
                    case Claude:
                      return claude;
                    case Deepseek:
                      return deepseek;
                    case ClaudeCode:
                      return claudeCode;
                    case Misc:
                      return mcp;
                    default:
                  }
                  throw new IllegalArgumentException("Model unsupported: " + model.displayName);
                }
          - id: AdaptingConnector.getBatchConnector
            code: |2
                public IAIBatchConnector getBatchConnector(Model model) {
                  switch(model.cap.getKeyPattern()) {
                    case OpenAI:
                      return batchChad;
                    case Gemini:
                      return batchGemini;
                    case Claude:
                      return batchClaude;
                    default:
                  }
                  throw new IllegalArgumentException("Model unsupported: " + model.displayName);
                }
          - id: AdaptingConnector.getConnector_2
            code: |2
                @SuppressWarnings("rawtypes")
                public IAIConnector getConnector(IModelRequest request) {
                  if (request instanceof GeminiRequest)
                    return gemini;
                  else if (request instanceof OpenAIRequest)
                    return chad;
                  else if (request instanceof ClaudeRequest)
                    return claude;
                  else if (request instanceof DeepSeekRequest)
                    return deepseek;
                  else if (request instanceof CCRequest)
                    return claudeCode;
                  else if (request instanceof MCPRequest)
                    return mcp;
                  throw new IllegalArgumentException("Model unsupported");
                }
          - id: AdaptingConnector.getConnector_3
            code: |2
                @SuppressWarnings("rawtypes")
                private IAIConnector getConnector(IModelResponse response) {
                  if (response instanceof GeminiResponse)
                    return gemini;
                  else if (response instanceof OpenAIResponse)
                    return chad;
                  else if (response instanceof ClaudeResponse)
                    return claude;
                  else if (response instanceof DeepSeekResponse)
                    return deepseek;
                  else if (response instanceof CCResponse)
                    return claudeCode;
                  else if (response instanceof MCPResponse)
                    return mcp;
                  throw new IllegalArgumentException("Model unsupported");
                }
          - id: AdaptingConnector.getBatchConnector_2
            code: |2
                private IAIBatchConnector getBatchConnector(IModelRequest request) {
                  if (request instanceof GeminiRequest)
                    return batchGemini;
                  else if (request instanceof OpenAIRequest)
                    return batchChad;
                  else if (request instanceof ClaudeRequest)
                    return batchClaude;
                  throw new IllegalArgumentException("Model unsupported");
                }
          - id: AdaptingConnector.getBatchConnector_3
            code: |2
                private IAIBatchConnector getBatchConnector(IAIBatch entry) {
                  if (entry instanceof GeminiBatch)
                    return batchGemini;
                  else if (entry instanceof OpenAIBatch)
                    return batchChad;
                  else if (entry instanceof ClaudeBatch)
                    return batchClaude;
                  else if (entry instanceof NewBatch)
                    return newBatch;
                  throw new IllegalArgumentException("Model unsupported");
                }
          - id: AdaptingConnector.createRequest
            code: |2
                @Override
                public IModelRequest createRequest(Prompt prompt, IProgress mon) {
                  return getConnector(prompt.config.model).createRequest(prompt, mon);
                }
          - id: AdaptingConnector.updateBatches
            code: |2
                @Override
                public List<IAIBatch> updateBatches(IProgress mon) {
                  return getBatchConnector(cfg.getModel()).updateBatches(mon);
                }
          - id: AdaptingConnector.submitBatch
            code: |2
                @Override
                public IAIBatch submitBatch(NewBatch entry, IProgress mon) {
                  return getBatchConnector(cfg.getModel()).submitBatch(entry, mon);
                }
          - id: AdaptingConnector.executeRequest
            code: |2
                @SuppressWarnings("unchecked")
                @Override
                public IModelResponse executeRequest(IModelRequest request, IProgress mon) {
                  @SuppressWarnings("rawtypes")
                  IAIConnector con = getConnector(request);
                  mon.setTaskName(String.format("%s: prompting [%s]", con.getClass().getSimpleName(), request.getID()));
                  return con.executeRequest(request, mon);
                }
          - id: AdaptingConnector.requestsToJson
            code: |2
                @Override
                public String requestsToJson(Collection<IModelRequest> reqs) {
                  return getBatchConnector(reqs.iterator().next()).requestsToJson(reqs);
                }
          - id: AdaptingConnector.convertResponse
            code: |2
                @SuppressWarnings("unchecked")
                @Override
                public AIAnswer convertResponse(IModelResponse response, IProgress mon) {
                  return getConnector(response).convertResponse(response, mon);
                }
          - id: AdaptingConnector.cancelBatch
            code: |2
                @Override
                public IAIBatch cancelBatch(IAIBatch entry, IProgress mon) {
                  return getBatchConnector(entry).cancelBatch(entry, mon);
                }
          - id: AdaptingConnector.loadBatch
            code: |2
                @Override
                public void loadBatch(IAIBatch entry, IProgress mon) {
                  getBatchConnector(entry).loadBatch(entry, mon);
                }
          - id: AdaptingConnector.convertAnswers
            code: |2
                @Override
                public void convertAnswers(IAIBatch obj, IProgress mon) {
                  getBatchConnector(obj).convertAnswers(obj, mon);
                }
```
/answer a47e-7d-7c allow
ReasoningToken: 122
Control Request:
```yaml
id: a47e-7e-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claude/ClaudeConnector.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    name: createRequest
  reason: Read createRequest implementations of all connectors
```
/answer a47e-7e-0 allow
Control Request:
```yaml
id: a47e-7f-7e
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.createRequest
          code: |2
              @Override
              public CCRequest createRequest(Prompt prompt, IProgress mon) {
                IProgress sub = mon.setTask("Create request", 1);
                Command command = prompt.arg.command;
                String promptText = null;
                if (command == null) {
                  List<String> out = new ArrayList<>();
                  for (String input : prompt.inputs) {
                    if (input != null && !input.isBlank())
                      includeProcessor.processText(input, List.of(), callbacks, out, includeProcessor);
                  }
                  promptText = out.stream().map(String::strip).filter(s -> !s.isBlank()).collect(Collectors.joining("\n"));
                  if (promptText.isEmpty())
                    throw new IllegalStateException("Prompt text is empty and no command");
                }
                sub.worked();
                String title = promptText == null ? null : promptText.substring(0, Math.min(100, promptText.length())).replace('\n', ' ');
                return new CCRequest(UUID.randomUUID().toString(), title, prompt.config, promptText, prompt.arg);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claude/ClaudeConnector.java
        nodes:
        - id: ClaudeConnector.createRequest
          code: |2
              @Override
              public ClaudeRequest createRequest(Prompt prompt, IProgress mon) {
                IProgress sub = mon.setTask("BuildRequest", 1);
                FrozenConfig fc = prompt.config;
                CreateMessageParams params = new CreateMessageParams();
                Metadata metadata = new Metadata();
                metadata.setUserId(new AnyOfExplanation(TextNode.valueOf(new Random().nextInt(Integer.MAX_VALUE) + "")));
                params.setMetadata(metadata);
                if (Reasoning.Disabled.equals(fc.reasoning)) {
                  params.setTemperature(fc.temperature);
                  params.setTopP(fc.topP);
                } else {
                  ThinkingConfigEnabled thinking = new ThinkingConfigEnabled();
                  thinking.setType(ElementParamsThinkingTypeEnum.ENABLED);
                  thinking.setBudgetTokens(fc.reasoningBudget.longValue());
                  params.setThinking(new OneOfThinking(thinking.node()));
                }
                params.setModel(new AnyOfModel(TextNode.valueOf(fc.model.apiName)));
                params.setMaxTokens(fc.maxOutputTokens);
                SystemList system = new SystemList();
                if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
                  system.add(textBlock(fc.systemPrompt));
                if (prompt.inputs != null && !prompt.inputs.isEmpty()) {
                  // Session text (markers/includes) is parsed deterministically; unmarked plain
                  // text still ends up as one system message per input, same as before.
                  SessionCallbacks.Request<Void> cb = new SessionCallbacks.Request<>() {

                    @Override
                    public Void message(xy.ai.conscious.harness.Role role, String text) {
                      system.add(textBlock(text));
                      return null;
                    }
                  };
                  sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, cb);
                  cb.assertFullfilledTool();
                }
                if (system.size() > 0)
                  params.setSystem(new AnyOfSystem(system.node()));
                params.setMessages(new MessagesList());
                if (fc.tools != null && !fc.tools.isEmpty()) {
                  if (!mcpc.isMCPCAvailable())
                    throw new IllegalStateException("MCPC not reachable for tools");
                  appendTools(params, fc.tools);
                }
                sub.worked();
                return new ClaudeRequest(params);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        nodes:
        - id: OpenAIConnector.createRequest
          code: |2
              @Override
              public OpenAIRequest createRequest(Prompt prompt, IProgress mon) {
                IProgress sub = mon.setTask("BuildRequest", 1);
                FrozenConfig fc = prompt.config;
                AllOfBody requestBody = new AllOfBody(mapper.createObjectNode());
                String reqId = Integer.toString(new Random().nextInt(Integer.MAX_VALUE));
                ResponseProperties props = requestBody.getResponseProperties();
                props.setModel(new AnyOfModel(TextNode.valueOf(fc.model.apiName)));
                boolean oauth = OpenAIBearerResolver.isOAuth(fc.keys);
                if (oauth)
                  ((ObjectNode) requestBody.node()).put("stream", true);
                else
                  props.setMaxToolCalls(new AnyOfLine(LongNode.valueOf(0)));
                CreateResponseAllOfPart part = requestBody.getCreateResponseAllOfPart();
                if (!oauth && fc.maxOutputTokens != null)
                  part.setMaxOutputTokens(new AnyOfLine(LongNode.valueOf(fc.maxOutputTokens)));
                part.setParallelToolCalls(new AnyOfParallelToolCalls(BooleanNode.FALSE));
                // stateless: reasoning items are replayed from the session via encrypted_content
                part.setStore(new AnyOfParallelToolCalls(BooleanNode.FALSE));
                if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
                  part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
                ModelResponseProperties modelProps = requestBody.getCreateModelResponsePropertiesAllOf().getModelResponseProperties();
                if (!oauth) {
                  modelProps.setSafetyIdentifier(new AnyOfParam(TextNode.valueOf(reqId)));
                  // temperature or top_p, the API recommends altering only one of them
                  if (fc.model.cap.isSupportTemperature(fc.reasoning) && fc.temperature != null)
                    modelProps.setTemperature(new AnyOfTemperature(DoubleNode.valueOf(fc.temperature)));
                  if (fc.model.cap.isSupportTopP(fc.reasoning) && fc.topP != null)
                    modelProps.setTopP(new AnyOfTemperature(DoubleNode.valueOf(fc.topP)));
                }
                xy.ai.conscious.connector.openapi.openai.operators.Reasoning reasoning = new xy.ai.conscious.connector.openapi.openai.operators.Reasoning();
                EffortEnum effort = toEffort(fc.reasoning);
                if (effort != null)
                  reasoning.setEffort(new AnyOfEffort(TextNode.valueOf(effort.rawValue())));
                reasoning.setSummary(new AnyOfSummary(TextNode.valueOf(SummaryEnum.AUTO.rawValue())));
                part.setReasoning(new AnyOfReasoning(reasoning.node()));
                if (effort != null && effort != EffortEnum.NONE)
                  ((ObjectNode) requestBody.node()).putArray("include").add("reasoning.encrypted_content");
                ArrayNode input = mapper.createArrayNode();
                SessionRequestCallbacks callbacks = new SessionRequestCallbacks(oauth);
                if (prompt.inputs != null && !prompt.inputs.isEmpty())
                  for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);
                callbacks.assertFullfilledTool();
                String cacheKey = callbacks.cacheSource == null ? prompt.sessionId() : prompt.sessionIdForPath(callbacks.cacheSource.toString());
                modelProps.setPromptCacheKey(new AnyOfParam(TextNode.valueOf(cacheKey)));
                if (input.size() > 0)
                  part.setInput(new OneOfInput(input));
                if (fc.tools != null && !fc.tools.isEmpty()) {
                  if (!mcpc.isMCPCAvailable())
                    throw new IllegalStateException("MCPC not reachable for tools");
                  appendTools(requestBody, fc.tools, oauth);
                }
                sub.worked();
                return new OpenAIRequest(requestBody, reqId, cacheKey);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
        nodes:
        - id: DeepSeekConnector.createRequest
          code: |2
              @Override
              public DeepSeekRequest createRequest(Prompt prompt, IProgress mon) {
                IProgress sub = mon.setTask("BuildRequest", 1);
                FrozenConfig fc = prompt.config;
                ObjectMapper mapper = new ObjectMapper();
                ObjectNode root = mapper.createObjectNode();
                AllOfBody requestBody = new AllOfBody(root);
                requestBody.getResponseProperties().setModel(new AnyOfBodyModel(TextNode.valueOf(fc.model.apiName)));
                CreateResponseAllOfPart part = requestBody.getCreateResponseAllOfPart();
                part.setMaxOutputTokens(new AnyOfMaxOutputTokens(LongNode.valueOf(fc.maxOutputTokens)));
                if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
                  part.setInstructions(new xy.ai.workbench.connector.openapi.deepseek.operators.AnyOfInstructions(TextNode.valueOf(fc.systemPrompt)));
                ModelResponseProperties modelProps = requestBody.getCreateModelResponsePropertiesAllOf().getModelResponseProperties();
                String reqId = Integer.toString(new Random().nextInt(Integer.MAX_VALUE));
                // don't set User ID, segmentation prevents caching
                // modelProps.setUser(userId);
                if (fc.model.cap.isSupportTemperature(fc.reasoning))
                  // ignored when thinking, 0-2
                  modelProps.setTemperature(new AnyOfTemperature(DoubleNode.valueOf(fc.temperature)));
                if (fc.model.cap.isSupportTopP(fc.reasoning))
                  // onl yused when thinking 0.95-1
                  modelProps.setTopP(new AnyOfTemperature(DoubleNode.valueOf(fc.topP)));
                EffortEnum effort = toEffort(fc.reasoning);
                if (effort != null) {
                  ObjectNode reasoningNode = mapper.createObjectNode();
                  new xy.ai.workbench.connector.openapi.deepseek.operators.Reasoning(reasoningNode).setEffort(new AnyOfEffort(TextNode.valueOf(effort.rawValue())));
                  part.setReasoning(new AnyOfReasoning(reasoningNode));
                }
                ArrayNode input = mapper.createArrayNode();
                SessionRequestCallbacks callbacks = new SessionRequestCallbacks(mapper);
                if (prompt.inputs != null)
                  for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);
                callbacks.assertFullfilledTool();
                if (fc.tools != null && !fc.tools.isEmpty()) {
                  if (!mcpc.isMCPCAvailable())
                    throw new IllegalStateException("MCPC not reachable for tools");
                  appendTools(mapper, requestBody, fc.tools);
                }
                if (input.size() > 0)
                  part.setInput(new OneOfInput(input));
                sub.worked();
                return new DeepSeekRequest(requestBody, reqId);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
        nodes:
        - id: GeminiConnector.createRequest
          code: |2
              @Override
              public GeminiRequest createRequest(Prompt prompt, IProgress mon) {
                IProgress sub = mon.setTask("Build Gemini request", 1);
                FrozenConfig fc = prompt.config;
                String id = Integer.toString(ThreadLocalRandom.current().nextInt(Integer.MAX_VALUE));
                OneOfBody body = new OneOfBody(JSON.createObjectNode());
                CreateModelInteractionParams request = body.getCreateModelInteractionParams();
                setModel(request, fc.model.apiName);
                if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
                  request.setSystemInstruction(fc.systemPrompt);
                GenerationConfig generation = new GenerationConfig();
                if (fc.maxOutputTokens != null)
                  generation.setMaxOutputTokens(fc.maxOutputTokens);
                ThinkingLevelEnum level = thinkingLevel(fc);
                if (level != null)
                  generation.setThinkingLevel(level);
                request.setGenerationConfig(generation);
                appendTools(request, fc.tools);
                // Multiple independent inputs are not a single document with a well-defined EOF.
                boolean resume = !prompt.batch && fc.cacheMode != CacheMode.Disabled && prompt.arg.processorEnabled && prompt.inputs != null && prompt.inputs.stream().filter(s -> s != null && !s.isBlank()).count() == 1;
                SessionConversion callback = resume ? new GeminiHistory(prompt.sessionId()) : new SessionConversion();
                List<OneOfStepsElement> steps = sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callback);
                request.setInput(callback.input(steps));
                request.setPreviousInteractionId(callback.getPreviousInteractionId());
                request.setStore(resume);
                sub.worked();
                return new GeminiRequest(id, body, callback.checksumPrefix());
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
        nodes:
        - id: MCPConnector.createRequest
          code: |2
              @Override
              public MCPRequest createRequest(Prompt prompt, IProgress mon) {
                Command command = prompt.arg.command;
                if (!(command instanceof ExitCommand) && !(command instanceof ToolCommand) && !(command instanceof CallCommand) && !(command instanceof CallEditCommand))
                  throw new IllegalArgumentException(String.format("No command detected. [%s]", command == null ? "none" : command.getClass().getSimpleName()));
                return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);
              }
```
/answer a47e-7f-7e allow
ReasoningToken: 852
Control Request:
```yaml
id: a47e-80-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    name: SessionRequestCallbacks
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionRenderer.java
    name: toolResult
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
    regexp: systemPrompt
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    regexp: systemPrompt
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
    regexp: systemPrompt
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: \.systemPrompt|FrozenConfig\.from|CCSessionParameters\(|getFreeText
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 40
  reason: "Check CC callbacks, request/params usage of system prompt, MCP usage, token stats and renderer"
```
/answer a47e-80-0 allow
Control Request:
```yaml
id: a47e-81-80
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/connector/SessionParameters.java
          matches:
          - this.systemPrompt = systemPrompt;
          - "&& Objects.equals(cfg.systemPrompt, systemPrompt) //"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - system.add(textBlock(fc.systemPrompt));
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          matches:
          - "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
          - FrozenConfig fc = FrozenConfig.from(cfg);
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - part.setInstructions(new xy.ai.workbench.connector.openapi.deepseek.operators.AnyOfInstructions(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - request.setSystemInstruction(fc.systemPrompt);
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: xy/ai/conscious/connector/mcp/MCPRequest.java
          matches:
          - this.systemPrompt = systemPrompt;
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
          - part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/core/ConfigManager.java
          matches:
          - "if (Objects.equals(cfg.getFreeText(), freeText))"
          - "public String getFreeText() {"
          - return cfg.getFreeText();
        - path: xy/ai/conscious/core/SessionConfig.java
          matches:
          - "this.systemPrompt = other.systemPrompt != null ? other.systemPrompt.clone() : null;"
          - this.systemPrompt = systemPrompt;
          - "public String getFreeText() {"
        - path: xy/ai/conscious/harness/FrozenConfig.java
          matches:
          - this.systemPrompt = systemPrompt;
          - String freeText = cfg.getFreeText();
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - "return buildPrompt(arg, batch, FrozenConfig.from(cfg), null);"
          - if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
        - path: xy/ai/workbench/MementoConverter.java
          matches:
          - snap.systemPrompt = cfg.systemPrompt;
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          matches:
          - if (snap.systemPrompt != null)
          - cm.setSystemPrompt(snap.systemPrompt);
        - path: xy/ai/workbench/view/ClaudeCodeSessionView.java
          matches:
          - "private static final CCSession CNEW_LAUDE_CODE_SESSION = new CCSession(CCSessionManager.CREATE_NEW_MARKER, null, new CCSessionParameters(Path.of(\"\", \"\"), \"\", null, Model.NONE, Reasoning.Disabled, AgentProfile.basic, \"\", CacheMode.Default, \"none\") {"
        - path: xy/ai/workbench/view/InputStats.java
          matches:
          - String freeText = cfg.getFreeText();
          - systemPrompt.append(".\n").append(cfg.getFreeText()).append(".\n");
        - path: xy/ai/workbench/view/SessionDetailDialog.java
          matches:
          - "sb.append(\"\\nSystemprompt:\\n\").append(p.systemPrompt != null ? p.systemPrompt : \"\");"
        - path: xy/ai/workbench/view/session/EditTab.java
          matches:
          - "cfg.addSystemPromptObs(p -> updateEditList(p.systemPrompt), true);"
        - path: xy/ai/workbench/view/session/SelectTab.java
          matches:
          - "cfg.addSystemPromptObs(p -> updateInstructionList(p.systemPrompt), true);"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.SessionRequestCallbacks
          code: |2
              private static class SessionRequestCallbacks implements SessionCallbacks<String> {

                @Override
                public String message(Role role, String text) {
                  return text;
                }
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionRenderer.java
        nodes:
        - id: SessionRenderer.toolResult
          code: |2
              public static String toolResult(ToolResult result) {
                ObjectNode node = MAPPER.createObjectNode();
                node.put("id", result.id == null ? "" : result.id);
                if (result.node != null && result.node.hasNonNull("result"))
                  node.set("result", result.node.get("result"));
                else
                  node.put("result", result.content == null ? "" : result.content);
                return IEditorInterface.TOOLRESULT + "\n" + YAML.toYamlBlock(node);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
        nodes:
        - id: SessionParameters.e7vy43|Ug0X4f
          code: "\tpublic final Path cwd;\n\tpublic final String systemPrompt;\n\tpublic final List<String> tools;\n\tpublic final Model model;\n\tpublic final Reasoning reasoning;\n\tpublic final AgentProfile agentProfile;\n\tpublic final String filePath;\n\tpublic final CacheMode cacheMode;\n\tpublic final Double topP;\n\tpublic final Double temperature;\n\tpublic final Integer maxOutputTokens;\n\tprivate String hash;\n"
        - id: SessionParameters.SessionParameters
          code: "\tpublic SessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,\n\t\t\tAgentProfile agentProfile, CacheMode cacheMode, String filePath, Double topP, Double temperature,\n\t\t\tInteger maxOutputTokens) {\n\t\tif (cwd == null)\n\t\t\tthrow new IllegalStateException(\"Work directory (cwd) not set\");\n\t\tif (model == null)\n\t\t\tthrow new IllegalArgumentException(\"Model must not be null\");\n\t\tif (model.apiName == null || model.apiName.isBlank())\n\t\t\tthrow new IllegalArgumentException(\"Model apiName must not be null or blank\");\n\t\tif (reasoning == null)\n\t\t\tthrow new IllegalArgumentException(\"Reasoning must not be null\");\n\n\t\tthis.cwd = cwd;\n\t\tthis.systemPrompt = systemPrompt;\n\t\tthis.tools = tools != null ? tools : Collections.emptyList();\n\t\tthis.model = model;\n\t\tthis.reasoning = reasoning;\n\t\tthis.agentProfile = agentProfile;\n\t\tthis.filePath = filePath;\n\t\tthis.cacheMode = cacheMode;\n\t\tthis.topP = topP;\n\t\tthis.temperature = temperature;\n\t\tthis.maxOutputTokens = maxOutputTokens;\n\t}\n"
        - id: SessionParameters.equalsConfig
          code: "\tpublic boolean equalsConfig(FrozenConfig cfg, Path cwd, String filePath, List<String> tools) {\n\t\treturn Objects.equals(cwd, this.cwd) //\n\t\t\t\t&& Objects.equals(cfg.systemPrompt, systemPrompt) //\n\t\t\t\t&& Objects.equals(tools, this.tools) //\n\t\t\t\t&& Objects.equals(cfg.model, model) //\n\t\t\t\t&& Objects.equals(cfg.reasoning, reasoning) //\n\t\t\t\t&& Objects.equals(cfg.profile, agentProfile) //\n\t\t\t\t&& Objects.equals(filePath, this.filePath) //\n\t\t\t\t&& Objects.equals(cfg.cacheMode, cacheMode);\n\t}\n"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        nodes:
        - id: CCSessionParameters.CCSessionParameters
          code: "\tpublic CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,\n\t\t\tAgentProfile agentProfile, String cliProfile, CacheMode cacheMode, String filePath) {\n\t\tsuper(cwd, systemPrompt, tools, model, reasoning, agentProfile, cacheMode, filePath, null, null, null);\n\t\tthis.cliProfile = cliProfile;\n\t}\n"
        - id: CCSessionParameters.buildBaseCommand
          code: "\tpublic List<String> buildBaseCommand() {\n\t\tList<String> cmd = new ArrayList<>();\n\t\tif (AgentProfile.MCPC.equals(agentProfile)) {\n\t\t\tcmd.add(COMMAND);\n\t\t\tcmd.add(\"--system-prompt\");\n\t\t\tcmd.add(systemPrompt != null ? systemPrompt : \"\");\n\t\t\tcmd.add(\"--tools\");\n\t\t\tcmd.add(\"\"); // restrict builtin tools\n\t\t\t// evil: breaks STDIN handling\n//\t\t\tcmd.add(\"--debug\");\n//\t\t\tcmd.add(\"mcp\");\n\t\t\tcmd.add(\"--settings\");\n\t\t\tcmd.add(\"\"\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"hooks\": {\n\t\t\t\t\t\t\t\"PreToolUse\": [\n\t\t\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\t\t\"hooks\": [\n\t\t\t\t\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\t\t\t\t\"type\": \"http\",\n\t\t\t\t\t\t\t\t\t\t\t\"url\":\"http://localhost:9093/hooks/tool\",\n\t\t\t\t\t\t\t\t\t\t\t\"headers\":{\n\t\t\t\t\t\t\t\t\t\t\t   \"X-MCPC-SESSION-ID\":\"$MCPC_SESSION_ID\"\n\t\t\t\t\t\t\t\t\t\t\t},\n\t\t\t\t\t\t\t\t\t\t\t\"allowedEnvVars\":[\n\t\t\t\t\t\t\t\t\t\t\t   \"MCPC_SESSION_ID\"\n\t\t\t\t\t\t\t\t\t\t\t],\n\t\t\t\t\t\t\t\t\t\t\t\"timeout\": 86400\n\t\t\t\t\t\t\t\t\t\t}\n\t\t\t\t\t\t\t\t\t]\n\t\t\t\t\t\t\t\t}\n\t\t\t\t\t\t\t],\n\t\t\t\t\t\t\t\"PermissionRequest\": [\n\t\t\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\t\t\"hooks\": [\n\t\t\t\t\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\t\t\t\t\"type\": \"http\",\n\t\t\t\t\t\t\t\t\t\t\t\"url\":\"http://localhost:9093/hooks/permission\",\n\t\t\t\t\t\t\t\t\t\t\t\"headers\":{\n\t\t\t\t\t\t\t\t\t\t\t   \"X-MCPC-SESSION-ID\":\"$MCPC_SESSION_ID\"\n\t\t\t\t\t\t\t\t\t\t\t},\n\t\t\t\t\t\t\t\t\t\t\t\"allowedEnvVars\":[\n\t\t\t\t\t\t\t\t\t\t\t   \"MCPC_SESSION_ID\"\n\t\t\t\t\t\t\t\t\t\t\t],\n\t\t\t\t\t\t\t\t\t\t\t\"timeout\": 86400\n\t\t\t\t\t\t\t\t\t\t}\n\t\t\t\t\t\t\t\t\t]\n\t\t\t\t\t\t\t\t}\n\t\t\t\t\t\t\t]\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n\t\t\t\t\t\t\t\t\t\t\"\"\".replace(\"\\t\", \"\").replace(\"\\n\", \"\").strip());\n\t\t\tcmd.add(\"--mcp-config\");\n\t\t\tcmd.add(\"\"\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"mcpServers\": {\n\t\t\t\t\t\t\t\"mcpc\": {\n\t\t\t\t\t\t\t\t\"type\": \"ws\",\n\t\t\t\t\t\t\t\t\"url\": \"http://localhost:9094/mcp\",\n\t\t\t\t\t\t\t\t\"timeout\": 86400000,\n\t\t\t\t\t\t\t\t\"alwaysLoad\": true,\n\t\t\t\t\t\t\t\t\"headers\": {\n\t\t\t\t\t\t\t\t\t\"X-MCPC-SESSION-ID\": \"${MCPC_SESSION_ID}\",\n\t\t\t\t\t\t\t\t\t\"X-MCPC-TOOLS\": \"${MCPC_TOOLS}\",\n\t\t\t\t\t\t\t\t\t\"X-MCPC-CC-PROFILE\": \"${MCPC_CC_PROFILE}\"\n\t\t\t\t\t\t\t\t}\n\t\t\t\t\t\t\t}\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n\t\t\t\t\t\t\t\t\t\t\"\"\".replace(\"\\t\", \"\").replace(\"\\n\", \"\").strip());\n\t\t} else {\n\t\t\tcmd.add(SCRIPT);\n\t\t\tcmd.add(agentProfile != null ? agentProfile.name : \"\"); // Agent definition\n\t\t\tcmd.add(\"--profile\");\n\t\t\tcmd.add(cliProfile);\n\t\t}\n\n\t\tcmd.add(\"--verbose\");\n\t\tcmd.add(\"--disable-slash-commands\");\n\t\t// replaced by MCPC\n\t\t// cmd.add(\"--include-hook-events\");\n\t\tcmd.add(\"--include-partial-messages\");\n\t\tcmd.add(\"--input-format\");\n\t\tcmd.add(\"stream-json\");\n\t\tcmd.add(\"--output-format\");\n\t\tcmd.add(\"stream-json\");\n\t\t// replaced by self mirror input\n\t\t// cmd.add(\"--replay-user-messages\");\n\t\tcmd.add(\"--model\");\n\t\tcmd.add(model.apiName);\n\t\tif (Reasoning.Disabled != reasoning) {\n\t\t\tcmd.add(\"--effort\");\n\t\t\tcmd.add(reasoning.name().toLowerCase());\n\t\t}\n\t\tcmd.add(\"--dangerously-skip-permissions\"); // as long there is no permission prompt handling implemented\n\t\treturn cmd;\n\t}\n"
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/view/InputStats.java
        nodes:
        - id: InputStats.getInput
          code: |2
              private String getInput(InputMode mode) throws BadLocationException{
                switch(mode) {
                  case SystemPrompt:
                    StringBuffer systemPrompt = new StringBuffer();
                    Arrays.stream(cfg.getSystemPrompt()).filter(e -> !e.startsWith("#")).forEach(e -> systemPrompt.append("* ").append(e).append(".\n"));
                    String freeText = cfg.getFreeText();
                    if (freeText != null && !freeText.isBlank())
                      systemPrompt.append(".\n").append(cfg.getFreeText()).append(".\n");
                    String prompttext = systemPrompt.toString();
                    return prompttext.length() > 0 && !prompttext.isBlank() ? prompttext : null;
                  case Selection:
                    return IActiveEditor.removeCommentLines(editorListener.getSelection());
                  case Converter:
                    return IActiveEditor.removeCommentLines(editorListener.getFileContent());
                  case Tools:
                    throw new UnsupportedOperationException();
                }
                return null;
              }
```
/answer a47e-81-80 allow
Thinking:
Die Include-Verarbeitung existiert bereits, wird aber bisher nur auf Prompt-Inputs angewendet, während die fünf API-Connectors und Claude Code `fc.systemPrompt` noch roh durchreichen. Ich prüfe jetzt den Claude-Code-Pfad, da dort der Prompt auch zum Vergleichen von Sessions dient.


ReasoningToken: 386
Control Request:
```yaml
id: a47e-82-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: equalsConfig|CCSessionParameters|new MCPRequest|\.systemPrompt
    file_include_mask:
    - '*.java'
    intent: retrieve_context
    limit: 40
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    regexp: CCSessionParameters params
  reason: Read CCConnector session creation/reuse logic using systemPrompt and equalsConfig
```
/answer a47e-82-0 allow
Control Request:
```yaml
id: a47e-83-82
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/connector/SessionParameters.java
          nodes:
          - id: SessionParameters.SessionParameters
            matches:
            - this.systemPrompt = systemPrompt;
          - id: SessionParameters.equalsConfig
            matches:
            - "public boolean equalsConfig(FrozenConfig cfg, Path cwd, String filePath, List<String> tools) {"
            - "&& Objects.equals(cfg.systemPrompt, systemPrompt) //"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          nodes:
          - id: ClaudeConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - system.add(textBlock(fc.systemPrompt));
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          nodes:
          - id: CCConnector.executeRequest
            matches:
            - "CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);"
        - path: xy/ai/conscious/connector/claudecode/CCSession.java
          nodes:
          - id: CCSession.0wAS29|92BusB
            matches:
            - private final CCSessionParameters parameters;
          - id: CCSession.CCSession
            matches:
            - "public CCSession(CCSessionManager manager, CCSessionParameters parameters) {"
          - id: CCSession.CCSession_2
            matches:
            - "public CCSession(String sessionUuid, CCSessionManager manager, CCSessionParameters parameters) {"
          - id: CCSession.CCSession_3
            matches:
            - "private CCSession(String sessionUuid, boolean resume, CCSessionManager manager, CCSessionParameters parameters) {"
          - id: CCSession.getParameters
            matches:
            - "public CCSessionParameters getParameters() {"
        - path: xy/ai/conscious/connector/claudecode/CCSessionManager.java
          nodes:
          - id: CCSessionManager.requestSession
            matches:
            - "public synchronized CCSession requestSession(String selectedUuid, CCSessionParameters params) {"
          - id: CCSessionManager.getSession
            matches:
            - "public synchronized CCSession getSession(String selectedUuid, CCSessionParameters params) {"
          - id: CCSessionManager.importSession
            matches:
            - "public synchronized CCSession importSession(String uuid, CCSessionParameters params) {"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          nodes:
          - id: CCSessionParameters
            matches:
            - "public class CCSessionParameters extends SessionParameters {"
          - id: CCSessionParameters.CCSessionParameters
            matches:
            - "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, Model model, Reasoning reasoning,"
          - id: CCSessionParameters.equals
            matches:
            - "&& equalsConfig(fc, cwd, filePath, tools);"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          nodes:
          - id: DeepSeekConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - part.setInstructions(new xy.ai.workbench.connector.openapi.deepseek.operators.AnyOfInstructions(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          nodes:
          - id: GeminiConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - request.setSystemInstruction(fc.systemPrompt);
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          nodes:
          - id: MCPConnector.createRequest
            matches:
            - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: xy/ai/conscious/connector/mcp/MCPRequest.java
          nodes:
          - id: MCPRequest.MCPRequest
            matches:
            - this.systemPrompt = systemPrompt;
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          nodes:
          - id: OpenAIConnector.createRequest
            matches:
            - if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            - part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
        - path: xy/ai/conscious/core/SessionConfig.java
          nodes:
          - id: SessionConfig.SessionConfig_2
            matches:
            - "this.systemPrompt = other.systemPrompt != null ? other.systemPrompt.clone() : null;"
          - id: SessionConfig.setSystemPrompt
            matches:
            - this.systemPrompt = systemPrompt;
        - path: xy/ai/conscious/harness/FrozenConfig.java
          nodes:
          - id: FrozenConfig.FrozenConfig
            matches:
            - this.systemPrompt = systemPrompt;
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          nodes:
          - id: PromptInputHandler.buildPrompt_2
            matches:
            - if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
        - path: xy/ai/workbench/MementoConverter.java
          nodes:
          - id: MementoConverter.saveConfig
            matches:
            - snap.systemPrompt = cfg.systemPrompt;
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapter.java
          nodes:
          - id: ConfigManagerAdapter.loadConfig
            matches:
            - if (snap.systemPrompt != null)
            - cm.setSystemPrompt(snap.systemPrompt);
        - path: xy/ai/workbench/view/ClaudeCodeSessionView.java
          nodes:
          - id: k3gk8L|CmD3r6
            matches:
            - import xy.ai.conscious.connector.claudecode.CCSessionParameters;
          - id: ClaudeCodeSessionView.uqrXtd|HSX0dR
            matches:
            - "private static final CCSession CNEW_LAUDE_CODE_SESSION = new CCSession(CCSessionManager.CREATE_NEW_MARKER, null, new CCSessionParameters(Path.of(\"\", \"\"), \"\", null, Model.NONE, Reasoning.Disabled, AgentProfile.basic, \"\", CacheMode.Default, \"none\") {"
          - id: ClaudeCodeSessionView.findAssociatedSession
            matches:
            - CCSessionParameters p = s.getParameters();
        - path: xy/ai/workbench/view/SessionDetailDialog.java
          nodes:
          - id: M2t1wk|1t4FvJ
            matches:
            - import xy.ai.conscious.connector.claudecode.CCSessionParameters;
          - id: SessionDetailDialog.buildDetailText
            matches:
            - CCSessionParameters p = s.getParameters();
            - "sb.append(\"\\nSystemprompt:\\n\").append(p.systemPrompt != null ? p.systemPrompt : \"\");"
        - path: xy/ai/workbench/view/session/EditTab.java
          nodes:
          - id: EditTab.create
            matches:
            - "cfg.addSystemPromptObs(p -> updateEditList(p.systemPrompt), true);"
        - path: xy/ai/workbench/view/session/SelectTab.java
          nodes:
          - id: SelectTab.create
            matches:
            - "cfg.addSystemPromptObs(p -> updateInstructionList(p.systemPrompt), true);"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.executeRequest
          code: |2
              @Override
              public CCResponse executeRequest(CCRequest req, IProgress mon) {
                IProgress sub = mon.setTask(String.format("CCCon: prompt [%s]", req.getID()), 2);
                CCSession session = null;
                TimeStats ts = new TimeStats();
                ts.start();
                String relativeFilePath = req.arg.project.relativize(Paths.get(req.arg.absoluteFilePath)).toString();
                FrozenConfig fc = req.config;
                CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.systemPrompt, fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);
                params.setTitle(req.title);
                Command command = req.arg.command;
                // A follow-up (e.g. auto-approved answer) stays in the session it originates from; only a fresh,
                // user-triggered prompt falls back to the session currently selected in the UI.
                String selectedUuid = req.arg.sessionUuid != null ? req.arg.sessionUuid : sessionManager.getSelectedSessionUuid();
                if (command instanceof ResumeCommand rc) {
                  sub.setTaskName("Importing session");
                  sessionManager.importSession(rc.parameter(0), params);
                  return new CCResponse(req.id, "Session created");
                }
                if (command instanceof ExitCommand) {
                  session = sessionManager.getSession(selectedUuid, params);
                  sub.setTaskName("Terminating CLI process");
                  session.terminate();
                  return new CCResponse(req.id, "Session closed!");
                }
                if (command instanceof AnswerCommand ac) {
                  // resolve the session first: do not answer the control request if its session is gone
                  session = sessionManager.getSession(selectedUuid, params);
                  ts.control(() -> controlClient.answer(ac.parameter(0), ac.action(), ac.parameter(2), ac.yaml()));
                } else if (command instanceof CallCommand cc) {
                  if (req.arg.yaml == null || req.arg.yaml.isBlank())
                    throw new IllegalArgumentException("No preceding ```yaml block found before /call");
                  try {
                    cc.validateId(controlClient.fromYaml(req.arg.yaml).path("id").asText(null));
                  } catch (JsonProcessingException e) {
                    throw new IllegalArgumentException("YAML Error", e);
                  }
                  session = sessionManager.getSession(selectedUuid, params);
                  if (!ts.control(() -> controlClient.submitEdit(req.arg.yaml)))
                    throw new IllegalArgumentException("Invalid or incomplete edit YAML block");
                } else if (command == null) {
                  sub.setTaskName("Acquiring session");
                  session = sessionManager.requestSession(selectedUuid, params);
                } else
                  throw new UnsupportedOperationException("Unsupported command: " + command.prefix());
                try {
                  if (req.arg.sessionUuid == null)
                    req.arg.sessionUuid = session.getSessionUuid();
                  session.setInPrompt(true);
                  String promptJson = null;
                  if (command == null) {
                    if (AgentProfile.MCPC.equals(session.getParameters().agentProfile) && !ts.control(() -> mcpc.isMCPCAvailable()))
                      throw new IllegalStateException("MCPC not reachable for AgentProfile");
                    promptJson = requestBuilder.buildPromptJson(req.promptText);
                  }
                  sub.setTaskName("Waiting for answer");
                  session.prepare();
                  return readUntilResult(req, session, promptJson, sub.subProgress(), ts);
                } catch (IOException e) {
                  throw new IllegalStateException("Claude Code CLI error", e);
                } finally {
                  session.setInPrompt(false);
                }
              }
```
/answer a47e-83-82 allow
ReasoningToken: 153
Control Request:
```yaml
id: a47e-84-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    name: equals
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionManager.java
    regexp: equals|systemPrompt|getParameters
  reason: Understand how CC session parameter equality is evaluated against stored sessions
```
/answer a47e-84-0 allow
Control Request:
```yaml
id: a47e-85-84
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        nodes:
        - id: CCSessionParameters.equals
          code: "\tpublic boolean equals(ConfigManager cfg, Path cwd, String filePath, List<String> tools) {\n\t\tFrozenConfig fc = FrozenConfig.from(cfg);\n\t\treturn fc.keys.contains(cliProfile) //\n\t\t\t\t&& equalsConfig(fc, cwd, filePath, tools);\n\t}\n"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionManager.java
        nodes:
        - id: CCSessionManager.requestSession
          code: "\tpublic synchronized CCSession requestSession(String selectedUuid, CCSessionParameters params) {\n\t\tcleanupInvalidTerminated();\n\n\t\tCCSession session = null;\n\t\tif (CREATE_NEW_MARKER.equals(selectedUuid)) {\n\t\t\tsession = addSession(new CCSession(this, params));\n//\t\t\tLOG.info(\"New session created, hash=\" + params.getHash());\n\t\t} else if (selectedUuid != null) {\n\t\t\tif ((session = findByUuid(selectedUuid)) == null)\n\t\t\t\tthrow new IllegalStateException(\"Selected session not found: \" + selectedUuid);\n\t\t\telse if (!params.getHash().equals(session.getParameters().getHash()))\n\t\t\t\tthrow new IllegalStateException(\n\t\t\t\t\t\t\"Selected session parameters are incompatible with the current configuration\");\n\t\t\tif (session.isExpired())\n\t\t\t\tthrow new IllegalStateException(\"Session has expired\");\n\t\t} else if ((session = findByHash(params.getHash())) != null) {\n//\t\t\tLOG.info(\"Use param hash session, hash=\" + params.getHash());\n\t\t\tif (session.isExpired())\n\t\t\t\tthrow new IllegalStateException(\"Session has expired\");\n\t\t} else {\n\t\t\tsession = addSession(new CCSession(this, params));\n//\t\t\tLOG.info(\"New session created, hash=\" + params.getHash());\n\t\t}\n\n\t\treturn session;\n\t}\n"
        - id: CCSessionManager.getSession
          code: "\tpublic synchronized CCSession getSession(String selectedUuid, CCSessionParameters params) {\n\t\tcleanupInvalidTerminated();\n\t\tCCSession res = null;\n\n\t\tif (!CREATE_NEW_MARKER.equals(selectedUuid))\n\t\t\tres = selectedUuid != null ? findByUuid(selectedUuid) : findByHash(params.getHash());\n\n\t\tif (res == null)\n\t\t\tthrow new IllegalStateException(\"Cannot process command: no active Claude Code session exists\");\n\t\treturn res;\n\t}\n"
        - id: CCSessionManager.findByUuid
          code: "\tprivate CCSession findByUuid(String uuid) {\n\t\tif (uuid != null)\n\t\t\tfor (CCSession s : sessions)\n\t\t\t\tif (uuid.equals(s.getSessionUuid()))\n\t\t\t\t\treturn s;\n\t\treturn null;\n\t}\n"
        - id: CCSessionManager.findByHash
          code: "\tprivate CCSession findByHash(String hash) {\n\t\tfor (CCSession s : sessions)\n\t\t\tif (hash.equals(s.getParameters().getHash()))\n\t\t\t\treturn s;\n\t\treturn null;\n\t}\n"
```
/answer a47e-85-84 allow
ReasoningToken: 1779
Control Request:
```yaml
id: a47e-86-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPRequest.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    regexp: .*
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector
    - /home/user/xyan/xy.ai.workbench/test
    pattern: new (MCPConnector|ClaudeConnector|OpenAIConnector|DeepSeekConnector|GeminiConnector|CCConnector|SessionProcessor)\(
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "Check whether MCPRequest.systemPrompt is serialized/used, and how tests construct connectors"
```
/answer a47e-86-0 allow
Control Request:
```yaml
id: a47e-87-86
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector
        - /home/user/xyan/xy.ai.workbench/test
        matches:
        - path: src/xy/ai/conscious/connector/AdaptingConnector.java
          matches:
          - "batchChad = new OpenAIBatchConnector(cfg, chad = new OpenAIConnector(mcpClient, endpoint, sessionProcessor, mcpc));"
          - "gemini = new GeminiConnector(mcpClient, endpoint, sessionProcessor);"
          - "batchClaude = new ClaudeBatchConnector(cfg, claude = new ClaudeConnector(mcpClient, endpoint, sessionProcessor));"
          - "deepseek = new DeepSeekConnector(mcpClient, endpoint, sessionProcessor);"
          - "claudeCode = new CCConnector(sessionManager, includeAdapter, endpoint);"
          - "mcp = new MCPConnector(mcpClient, endpoint);"
        - path: test/xy/ai/conscious/connector/mcp/MCPConnectorToolChangeTest.java
          matches:
          - "private final MCPConnector connector = new MCPConnector(client, null);"
        - path: test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
          matches:
          - "private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);"
        - path: test/xy/ai/conscious/harness/PromptInputHandlerTest.java
          matches:
          - "var connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);"
        - path: test/xy/ai/conscious/harness/PromptValidationTest.java
          matches:
          - "return new OpenAIConnector(null, null, new SessionProcessor<>(null), null).createRequest(prompt, new IProgress() {"
        - path: xy/ai/conscious/connector/mcp/MCPConnectorDenialTest.java
          matches:
          - "private final MCPConnector connector = new MCPConnector(null, null);"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPRequest.java
        nodes:
        - id: k6VMmd|kEJBlO
          code: |
            import java.util.Collections;
            import java.util.List;
            import java.util.Objects;
            import xy.ai.conscious.commands.Command;
            import xy.ai.conscious.model.AbstractModelRequest;
        - id: MCPRequest
          excert: "public class MCPRequest extends AbstractModelRequest {"
          children:
          - id: MCPRequest.71UuDv|KGsBA5
            code: |2
                public final String id;
                public final String systemPrompt;
                public final List<String> tools;
                public final String mcpcIgnoreAdditions;
                public final Command command;
                public final String yamlBlock;
          - id: MCPRequest.MCPRequest
            code: |2
                public MCPRequest(String id, String systemPrompt, List<String> tools, String mcpcIgnoreAdditions, Command command, String yamlBlock) {
                  Objects.requireNonNull(command, "Command can't be null");
                  this.id = id;
                  this.systemPrompt = systemPrompt;
                  this.tools = tools != null ? tools : Collections.emptyList();
                  this.mcpcIgnoreAdditions = mcpcIgnoreAdditions;
                  this.command = command;
                  this.yamlBlock = yamlBlock;
                }
          - id: MCPRequest.getID
            code: |2
                @Override
                public String getID() {
                  return id;
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
        nodes:
        - id: jlQ82i|YU9LWb
          code: |
            import java.util.UUID;
            import com.fasterxml.jackson.databind.JsonNode;
            import com.fasterxml.jackson.databind.node.ObjectNode;
            import xy.ai.conscious.api.IExecutor.IProgress;
            import xy.ai.conscious.commands.CallCommand;
            import xy.ai.conscious.commands.CallEditCommand;
            import xy.ai.conscious.commands.Command;
            import xy.ai.conscious.commands.ExitCommand;
            import xy.ai.conscious.commands.ToolCommand;
            import xy.ai.conscious.connector.IAIConnector;
            import xy.ai.conscious.harness.Prompt;
            import xy.ai.conscious.model.AIAnswer;
            import xy.ai.conscious.model.Model.KeyPattern;
            import com.fasterxml.jackson.databind.node.TextNode;
            import java.util.ArrayList;
            import java.util.List;
            import xy.ai.conscious.core.IEditorInterface;
        - id: MCPConnector
          excert: "public class MCPConnector implements IAIConnector<MCPRequest, MCPResponse> {"
          children:
          - id: MCPConnector.jElwy3|BT1i80
            code: |2
                private final MCPClient client;
                private final MCPCEndpoint endpoint;
                private final MCPControlClient control = new MCPControlClient();
          - id: MCPConnector.MCPConnector
            code: |2
                public MCPConnector(MCPClient client, MCPCEndpoint endpoint) {
                  this.client = client;
                  this.endpoint = endpoint;
                }
          - id: MCPConnector.getSupportedKeyPattern
            code: |2
                @Override
                public KeyPattern getSupportedKeyPattern() {
                  return KeyPattern.Misc;
                }
          - id: MCPConnector.createRequest
            code: |2
                @Override
                public MCPRequest createRequest(Prompt prompt, IProgress mon) {
                  Command command = prompt.arg.command;
                  if (!(command instanceof ExitCommand) && !(command instanceof ToolCommand) && !(command instanceof CallCommand) && !(command instanceof CallEditCommand))
                    throw new IllegalArgumentException(String.format("No command detected. [%s]", command == null ? "none" : command.getClass().getSimpleName()));
                  return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);
                }
          - id: MCPConnector.executeRequest
            code: |2
                @Override
                public MCPResponse executeRequest(MCPRequest req, IProgress mon) {
                  if (req.command instanceof ExitCommand) {
                    client.close();
                    String restart = switch(endpoint.restart()) {
                      case RESTARTED ->
                        ", MCPC restarted";
                      case FAILED ->
                        ", MCPC restart failed";
                      case NOT_LAUNCHED ->
                        "";
                    };
                    return new MCPResponse(req.id, "MCP connection closed" + restart);
                  }
                  if (req.command instanceof ToolCommand tc && tc.action() != ToolCommand.Action.SCHEMA) {
                    boolean enable = tc.action() == ToolCommand.Action.ENABLE;
                    if (mon != null)
                      mon.setTaskName("MCP: " + (enable ? "enable" : "disable") + " tools — " + tc.parameter(0));
                    String key = sessionKeyOf(req.getPrompt());
                    JsonNode enabled = enable ? client.enableTools(key, tc.ids()) : client.disableTools(key, tc.ids());
                    return new MCPResponse(req.id, IEditorInterface.LINE_COMMENT + " tools " + (enable ? "enabled" : "disabled") + ": " + String.join(", ", tc.ids()) + "\n" + IEditorInterface.LINE_COMMENT + " active tools: " + toolNames(enabled));
                  }
                  if (req.command instanceof ToolCommand tc) {
                    String name = tc.parameter(0);
                    if (mon != null)
                      mon.setTaskName("MCP: tool schema — " + name);
                    JsonNode tool = client.findTool(name);
                    if (tool == null)
                      throw new IllegalArgumentException("Unknown tool: " + name);
                    return new MCPResponse(req.id, control.renderSchema(tool));
                  }
                  if (req.command instanceof CallCommand call) {
                    String denialMessage = call.denialMessage();
                    if (denialMessage != null)
                      return new MCPResponse(req.id, control.renderToolResult(TextNode.valueOf(call.parameter(0)), TextNode.valueOf(denialMessage)));
                    if (req.yamlBlock == null || req.yamlBlock.isBlank())
                      throw new IllegalArgumentException("No preceding ```yaml tool call block found before /call");
                    JsonNode yamlCall = control.parseYaml(req.yamlBlock);
                    call.validateId(yamlCall.path("id").asText(null));
                    return invokeCall(req, yamlCall, mon);
                  }
                  if (req.command instanceof CallEditCommand) {
                    if (req.command.parameter(0) == null || req.command.parameter(0).isBlank())
                      throw new IllegalArgumentException("No ```yaml tool call block found");
                    return invokeCall(req, control.parseYaml(req.command.parameter(0)), mon);
                  }
                  throw new UnsupportedOperationException("Unsupported command: " + req.command.prefix());
                }
          - id: MCPConnector.invokeCall
            code: |2
                private MCPResponse invokeCall(MCPRequest req, JsonNode call, IProgress mon) {
                  String name = call.path("tool").asText(null);
                  if (name == null || name.isBlank())
                    throw new IllegalArgumentException("Tool call is missing the 'tool' field");
                  if (mon != null)
                    mon.setTaskName("MCP: calling — " + name);
                  JsonNode tool = client.findTool(name);
                  JsonNode arguments = control.fillReason(tool, call.path("arguments"));
                  JsonNode result = client.callTool(name, arguments, call.path("id"), sessionKeyOf(req.getPrompt()), req.tools, req.mcpcIgnoreAdditions);
                  ObjectNode payload = ((ObjectNode) result).deepCopy();
                  JsonNode toolCallId = payload.remove("id");
                  return new MCPResponse(req.id, control.renderToolResult(toolCallId, payload));
                }
          - id: MCPConnector.toolNames
            code: |2
                private static String toolNames(JsonNode result) {
                  JsonNode list = result != null && result.isObject() ? result.path("tools") : result;
                  if (list == null || !list.isArray())
                    return result == null ? "" : result.asText(result.toString());
                  List<String> names = new ArrayList<>();
                  for (JsonNode n : list) names.add(n.isObject() ? n.path("name").asText() : n.asText());
                  return String.join(", ", names);
                }
          - id: MCPConnector.sessionKeyOf
            code: |2
                private static String sessionKeyOf(Prompt prompt) {
                  if (prompt == null)
                    return null;
                  Prompt origin = prompt.arg != null ? prompt.arg.origin : null;
                  return (origin != null ? origin : prompt).sessionId();
                }
          - id: MCPConnector.convertResponse
            code: |2
                @Override
                public AIAnswer convertResponse(MCPResponse resp, IProgress mon) {
                  AIAnswer answer = new AIAnswer(resp.id);
                  answer.answer = resp.resultText;
                  answer.showStats = false;
                  return answer;
                }
```
/answer a47e-87-86 allow
Thinking:
Die Ursache liegt in `FrozenConfig.from()`, das den Systemprompt mit `- `-Präfix baut, wodurch `INCLUDE_LINE` nie greift. Ich nehme deshalb für den Systemprompt nur den `IncludeProcessor` und setze das jetzt um.


ReasoningToken: 2156
Control Request:
```yaml
id: a47e-88-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SystemPromptResolver.java
    source: |
      package xy.ai.conscious.harness;

      import java.util.ArrayList;
      import java.util.List;
      import java.util.stream.Collectors;

      /**
       * Expands include tags standing on their own line in a system prompt. Only
       * includes are processed; session markers and commands stay plain text.
       */
      public class SystemPromptResolver {

        private final IncludeProcessor<String> processor;

        public SystemPromptResolver(IIncludeAdapter adapter) {
          this.processor = new IncludeProcessor<>(adapter);
        }

        public String resolve(String systemPrompt) {
          if (systemPrompt == null || !hasInclude(systemPrompt))
            return systemPrompt;
          List<String> out = new ArrayList<>();
          SessionCallbacks<String> callbacks = (role, text) -> text;
          processor.processText(systemPrompt, List.of(), callbacks, out, processor);
          return out.stream().map(String::strip).filter(s -> !s.isBlank()).collect(Collectors.joining("\n"));
        }

        private static boolean hasInclude(String text) {
          return text.lines().anyMatch(l -> IncludeProcessor.INCLUDE_LINE.matcher(l).matches());
        }
      }
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.from
    old_text: forEach(e -> sb.append("- ").append(e).append("\n"));
    new_text: "forEach(e -> sb.append(isIncludeLine(e) ? \"\" : \"- \").append(e).append(\"\\n\"));"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.from
    old_text: sb.append("\n- ").append(freeText).append("\n");
    new_text: "sb.append(\"\\n\").append(isIncludeLine(freeText.lines().findFirst().orElse(\"\")) ? \"\" : \"- \").append(freeText).append(\"\\n\");"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.SessionProcessor
    old_text: '    this.includeProcessor = new IncludeProcessor<>(adapter);'
    new_text: |2-
          this.includeProcessor = new IncludeProcessor<>(adapter);
          this.systemPromptResolver = new SystemPromptResolver(adapter);
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.from
    position: after
    source: |2
        private static boolean isIncludeLine(String line) {
          return IncludeProcessor.INCLUDE_LINE.matcher(line).matches();
        }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.SessionProcessor
    position: after
    source: |2
        public String resolveSystemPrompt(String systemPrompt) {
          return systemPromptResolver.resolve(systemPrompt);
        }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.xlYT76|PduIEz
    position: after
    source: |2
        private final SystemPromptResolver systemPromptResolver;
  reason: "Add SystemPromptResolver, keep include lines unprefixed in FrozenConfig, expose resolver via SessionProcessor"
```
/answer a47e-88-0 deny Erkläre mir zuerst dein Konzept
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 97805, in: 28, out: 16538, reason: 26, read: 569678, write: 81239, start: 1798280003982, end: 1798280016038, time: 11974, total: 121642, control: 82, recv: 343
ReasoningToken: 26
Ich habe noch nichts geändert. Hier ist das Konzept.

## Ausgangslage
- Include-Tags (`[include](pfad)`, `[include kind](arg)`) werden bisher nur in den Prompt-Inputs aufgelöst. Das macht der `IncludeProcessor`, entweder direkt (Claude Code) oder über den `SessionProcessor`.
- Der Systemprompt wird in `FrozenConfig.from()` zu einem String zusammengebaut: jeder Eintrag als `- eintrag\n`, das Freitextfeld als `\n- freitext\n`. Die Connectors Claude, OpenAI, DeepSeek, Gemini und Claude Code übernehmen `fc.systemPrompt` unverändert.
- `INCLUDE_LINE` verlangt, dass die Zeile mit dem Tag beginnt. Durch das `- `-Präfix greift das im Systemprompt nie.

## Unterschied zum Converter- und Selection-Modus
- Der `SessionProcessor` läuft für Inputs nur bei `processorEnabled`. Das ist nur der Converter-Modus. Im Selection-Modus wird der Text roh durchgereicht.
- Der `SessionProcessor` interpretiert außerdem Rollen-Marker (`User:`, `Agent:`, `Thinking:` …) und Commands. Das wäre im Systemprompt falsch.
- Für den Systemprompt nehme ich deshalb nur den `IncludeProcessor`, und zwar immer, unabhängig vom Modus. Verschachtelte Includes laufen ebenfalls darüber, so wie es `CCConnector` schon macht.

## Änderungen
1. **Neue Klasse `SystemPromptResolver`** (Package `harness`).
   - Sie löst Include-Zeilen mit einem `IncludeProcessor<String>` und einem einfachen Text-Callback auf.
   - Enthält der Prompt keine Include-Zeile, kommt er unverändert zurück. Hash, Caching und bestehende Tests bleiben dann identisch.
2. **`FrozenConfig.from()`** lässt bei Include-Zeilen das `- `-Präfix weg.
   - Das gilt für Einträge der Liste und für die erste Zeile des Freitexts.
   - Weitere Freitext-Zeilen stehen ohnehin am Zeilenanfang.
   - `FrozenConfig` bleibt der Rohtext. Die Auflösung passiert nicht dort. Sie braucht den `IIncludeAdapter`, den `FrozenConfig` nicht hat. Außerdem soll der Hash der Session nicht von Dateiinhalten abhängen.
3. **`SessionProcessor.resolveSystemPrompt(String)`** delegiert an den Resolver. Alle API-Connectors haben den `SessionProcessor` schon, die Konstruktor-Signaturen ändern sich also nicht.
4. **Connectors** rufen die Auflösung direkt dort auf, wo sie `fc.systemPrompt` verwenden:
   - Claude, OpenAI, DeepSeek und Gemini ersetzen `fc.systemPrompt` durch `sessionProcessor.resolveSystemPrompt(fc.systemPrompt)`.
   - **Claude Code:**
     - `CCConnector` bekommt einen eigenen `SystemPromptResolver`, weil er den `includeAdapter` schon hat.
     - `CCSessionParameters` behält den rohen Prompt für Hash und `equals`. Die UI ordnet Sessions über `FrozenConfig.from(cfg)` zu, das würde sonst nie mehr passen.
     - Zusätzlich bekommt `CCSessionParameters` ein Feld für den aufgelösten Prompt, das nur `buildBaseCommand()` für `--system-prompt` nutzt.
   - **MCP:** nichts zu tun. `MCPRequest.systemPrompt` wird nirgends gelesen.

## Folgen
- **Include-Format:** Ein `[include](datei.md)` fügt den Dateiinhalt als Text ein. Andere Kinds (`file`, `files`, `dir` …) erscheinen wie bei Inputs als gerenderter Tool-Result-Block.
- **Claude Code:** Der Prompt wird nur beim Start der CLI-Session gesetzt. Ändert sich eine inkludierte Datei, gilt das erst bei einer neuen Session.
- **Token-Statistik:** `InputStats` (UI) zählt für den Systemprompt nur den Tag-Text, nicht den Inhalt. Das kann ich bei Bedarf nachziehen, es braucht aber den Adapter in der View.
- **Fehler:** Ein unbekannter Pfad, ein Zyklus oder ein fehlender Adapter führt zu einer Exception beim Erstellen des Requests. Das ist dasselbe Verhalten wie bei Inputs.

Tests lege ich nur an, wenn du es ausdrücklich möchtest. Soll ich so umsetzen, oder willst du etwas anders haben?

Gib mir eine Minute
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 99698, in: 30, out: 16568, read: 650916, write: 83100, start: 1798280190716, end: 1798280192372, time: 1608, total: 123250, control: 48, sent: 1, recv: 19
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Klar, ich warte. Ich ändere nichts, bis du dich meldest.

Gegenvorschlag: Config und FrozenConfig behandel das Prefix nicht selbet sondern reichen nur eine sauber Stringliste mit den Einträgen der Liste und des Freitextfeldes durch. Ein `IncludeResolver` löst dann diese Eingaben auf und ersetzt potentiell einen Eintrag der Liste mit dem expandierten oder sogar rekursiv expandiertem Ergebnis und zwar für die normale Eingabe im Selection Modus und den SystemPrompt. Für den Selection Input ist das immer aktuell. Für den Systemprompt ist das bei Claude Code nur für den initialen Prozesstart relevant. Für andere Konnektoren würde eine ständiges Rebuild des Systempromptes möglicherweise das Caching stören. Ich denke das ist hier akzeptable. Prüfe daher die Möglichkeit Systemprompt und Selection erst in der spätest möglichen Schicht zu konvertieren.  
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 99800, in: 32, out: 16601, read: 734015, write: 83167, start: 1798280442098, end: 1798280443503, time: 1358, total: 124608, control: 47, sent: 1, recv: 15
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Kein Problem, ich warte. Bis du dich meldest, ändere ich nichts.

SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich prüfe die Machbarkeit und schaue mir dafür an, wo Systemprompt und Selection-Input durch die Schichten laufen und wer sie konsumiert.
ReasoningToken: 327
Control Request:
```yaml
id: a47e-89-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/Prompt.java
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptArguments.java
    regexp: .*
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: \.inputs\b|processorEnabled|prompt\.config|\.config\.
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: FrozenConfig
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test
    - /home/user/xyan/xy.ai.workbench/test
    pattern: FrozenConfig|systemPrompt|getSystemPrompt
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "Trace consumers of Prompt.inputs, Prompt config and free text to judge the latest conversion layer"
```
/answer a47e-89-0 allow
Control Request:
```yaml
id: a47e-8a-89
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/autoapprove/ApprovalContext.java
          matches:
          - "RuleSettings override = prompt == null ? null : prompt.config.ruleSettings.get(ruleId);"
        - path: xy/ai/conscious/autoapprove/AutoApprover.java
          matches:
          - if (call == null || !(call.arg.command instanceof CallCommand) || call.arg.origin == null || !call.arg.origin.arg.processorEnabled)
        - path: xy/ai/conscious/connector/AdaptingConnector.java
          matches:
          - "return getConnector(prompt.config.model).createRequest(prompt, mon);"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - FrozenConfig fc = prompt.config;
          - "if (prompt.inputs != null && !prompt.inputs.isEmpty()) {"
          - "sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, cb);"
          - V1MessagesResponse httpResp = createClient(req.getPrompt().config.keys).messages_post(req.params);
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "for (String input : prompt.inputs) {"
          - "return new CCRequest(UUID.randomUUID().toString(), title, prompt.config, promptText, prompt.arg);"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - FrozenConfig fc = prompt.config;
          - if (prompt.inputs != null)
          - "for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);"
          - "builder.header(\"Authorization\", \"Bearer \" + req.getPrompt().config.keys);"
        - path: xy/ai/conscious/connector/google/GeminiBatchConnector.java
          matches:
          - "String model = segment(first.getPrompt().config.model.apiName, \"models/\");"
          - String key = first.getPrompt().config.keys;
          - "if (!model.equals(segment(request.getPrompt().config.model.apiName, \"models/\")))"
          - "if (!Objects.equals(key, request.getPrompt().config.keys))"
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - FrozenConfig fc = prompt.config;
          - boolean resume = !prompt.batch && fc.cacheMode != CacheMode.Disabled && prompt.arg.processorEnabled && prompt.inputs != null && prompt.inputs.stream().filter(s -> s != null && !s.isBlank()).count() == 1;
          - "List<OneOfStepsElement> steps = sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callback);"
          - var response = client(req.getPrompt().config.keys).CreateInteraction(req.body);
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - "return new MCPRequest(UUID.randomUUID().toString(), prompt.config.systemPrompt, prompt.config.tools, prompt.config.mcpcIgnoreAdditions, command, prompt.arg.yaml);"
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - FrozenConfig fc = prompt.config;
          - if (prompt.inputs != null && !prompt.inputs.isEmpty())
          - "for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);"
          - String keys = req.getPrompt().config.keys;
        - path: xy/ai/conscious/harness/Prompt.java
          matches:
          - "this.inputs = inputs != null ? List.copyOf(inputs) : List.of();"
        - path: xy/ai/conscious/harness/PromptArguments.java
          matches:
          - public boolean processorEnabled;
          - c.inputs = new ArrayList<>(inputs);
          - c.processorEnabled = processorEnabled;
        - path: xy/ai/conscious/harness/PromptHandler.java
          matches:
          - if (!OutputMode.New_File.equals(prompt.config.outputMode))
          - "for (String key : prompt.config.keys.split(\",\")) if (prompt.config.model.cap.acceptsKey(key))"
          - prompt.config.keys = key;
          - prompt.config.model = Model.MCP_TOOLS;
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - arg.processorEnabled = cfg.isInputEnabled(InputMode.Converter);
          - if (!useSelection && !arg.processorEnabled)
          - if (arg.inputs.isEmpty() && (frozen.systemPrompt == null || frozen.systemPrompt.isBlank()) && arg.command == null)
          - "return new Prompt(arg.inputs, batch, frozen, arg);"
          - "return buildPrompt(arg, origin.batch, origin.config.copy(), origin);"
          - arg.processorEnabled = from.processorEnabled;
          - arg.inputs.add(IActiveEditor.removeCommentLines(sel));
          - "arg.inputs.add(lines[0]);"
          - "arg.inputs.add(String.join(\"\\n\", lines));"
        - path: xy/ai/workbench/EditorInterface.java
          matches:
          - OutputMode outputMode = req.getPrompt().config.outputMode;
          - "OutputMode mode = ans.prompt != null ? ans.prompt.config.outputMode : null;"
        - path: xy/ai/workbench/view/PresetHandler.java
          matches:
          - if (fm.inputs != null)
          - "preset.inputs = fm.inputs.toArray(new String[0]);"
        - path: xy/ai/workbench/view/session/PresetsTab.java
          matches:
          - if (preset.inputs != null)
          - inputs.setSelection(preset.inputs);
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/connector/SessionParameters.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - "public boolean equalsConfig(FrozenConfig cfg, Path cwd, String filePath, List<String> tools) {"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = prompt.config;
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = req.config;
        - path: xy/ai/conscious/connector/claudecode/CCRequest.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - public final FrozenConfig config;
          - "public CCRequest(String id, String title, FrozenConfig config, String promptText, PromptArguments arg) {"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = FrozenConfig.from(cfg);
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = prompt.config;
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = prompt.config;
          - "private static ThinkingLevelEnum thinkingLevel(FrozenConfig config) {"
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig fc = prompt.config;
        - path: xy/ai/conscious/harness/FrozenConfig.java
          matches:
          - "public class FrozenConfig {"
          - "private FrozenConfig(String keys, Model model, AgentProfile profile, Reasoning reasoning, List<String> tools, String systemPrompt, Double topP, Double…tputTokens, Integer reasoningBudget, CacheMode cacheMode, OutputMode outputMode, String mcpcIgnoreAdditions, Map<String, RuleSettings> ruleSettings) {"
          - "public FrozenConfig copy() {"
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, outputMode, mcpcIgnoreAdditions, ruleSettings);"
          - "public FrozenConfig withOutputMode(OutputMode mode) {"
          - "return new FrozenConfig(keys, model, profile, reasoning, tools, systemPrompt, topP, temperature, maxOutputTokens, reasoningBudget, cacheMode, mode, mcpcIgnoreAdditions, ruleSettings);"
          - "public static FrozenConfig from(ConfigManager cfg) {"
          - "return new FrozenConfig(keys, cfg.getModel(), cfg.getProfile(), cfg.getReasoning(), tools, systemPrompt, cfg.getTopP(), cfg.getTemperature(), cfg.getMaxOutputTokens(), cfg.getReasoningBudget(), cfg.getCacheMode(), cfg.getOuputMode(), cfg.getMcpcIgnoreAdditions(), cfg.getRuleSettings());"
        - path: xy/ai/conscious/harness/Prompt.java
          matches:
          - public final FrozenConfig config;
          - "public Prompt(List<String> inputs, boolean batch, FrozenConfig config, PromptArguments arg) {"
        - path: xy/ai/conscious/harness/PromptInputHandler.java
          matches:
          - "return buildPrompt(arg, batch, FrozenConfig.from(cfg), null);"
          - "private Prompt buildPrompt(PromptArguments arg, boolean batch, FrozenConfig frozen, Prompt origin) {"
        warnings:
        - 1 match line(s) exceeded 300 characters and were shortened in the middle.
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test
        - /home/user/xyan/xy.ai.workbench/test
        matches:
        - path: xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - FrozenConfig config = config(100L);
          - FrozenConfig initial = config(100L);
          - FrozenConfig changed = config(200L);
          - "private Prompt prompt(Path path, String input, boolean converter, boolean batch, FrozenConfig config) {"
          - "private FrozenConfig config(long maxOutputTokens) throws IOException {"
          - return FrozenConfig.from(manager);
        - path: xy/ai/conscious/core/ConfigManagerTest.java
          matches:
          - "assertArrayEquals(new String[] { \"one\", \"two\" }, cm.getSystemPrompt());"
        - path: xy/ai/conscious/harness/SessionFixture.java
          matches:
          - "return new Prompt(List.of(\"doc\"), false, FrozenConfig.from(cfg), arg);"
        - path: xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
          matches:
          - import xy.ai.conscious.harness.FrozenConfig;
          - String hashBefore = FrozenConfig.from(cm).getHash();
          - FrozenConfig frozen = FrozenConfig.from(cm);
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/Prompt.java
        nodes:
        - id: W9TUuR|tOs2pn
          code: |
            import java.util.List;
            import xy.ai.conscious.core.OutputMode;
            import xy.ai.conscious.tools.Hash;
        - id: Prompt
          excert: "/**  * Immutable, frozen prompt: semantically separated Inputs / Batch / Config…"
          docstring: "Immutable, frozen prompt: semantically separated Inputs / Batch / Config /"
          children:
          - id: Prompt.uUxVT7|RYVfcb
            code: |2
                public final List<String> inputs;
                public final boolean batch;
                public final FrozenConfig config;
                public final PromptArguments arg;
                private String sessionId;
          - id: Prompt.Prompt
            code: |2
                public Prompt(List<String> inputs, boolean batch, FrozenConfig config, PromptArguments arg) {
                  if (config == null)
                    throw new IllegalArgumentException("config must not be null");
                  if (arg.absoluteFilePath == null || arg.absoluteFilePath.isBlank())
                    throw new IllegalArgumentException("absoluteFilePath must not be blank");
                  if (arg.project == null)
                    throw new IllegalArgumentException("projectPath must not be null");
                  this.inputs = inputs != null ? List.copyOf(inputs) : List.of();
                  this.batch = batch;
                  this.config = config;
                  this.arg = arg;
                }
          - id: Prompt.sessionId
            code: |2
                public String sessionId() {
                  if (sessionId == null)
                    sessionId = sessionIdForPath(arg.absoluteFilePath);
                  return sessionId;
                }
          - id: Prompt.sessionIdForPath
            code: |2
                public String sessionIdForPath(String absoluteFilePath) {
                  String input = absoluteFilePath + "|" + batch + "|" + config.getHash();
                  return Hash.hash(input);
                }
          - id: Prompt.withTarget
            code: |2
                public Prompt withTarget(String absoluteFilePath, OutputMode mode) {
                  PromptArguments copy = arg.copy();
                  copy.absoluteFilePath = absoluteFilePath;
                  copy.setEditor(null);
                  return new Prompt(inputs, batch, config.withOutputMode(mode), copy);
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptArguments.java
        nodes:
        - id: TLGErr|Ew8ehZ
          code: |
            import java.lang.ref.WeakReference;
            import java.nio.file.Path;
            import java.util.ArrayList;
            import java.util.List;
            import xy.ai.conscious.commands.Command;
        - id: PromptArguments
          excert: "public class PromptArguments {"
          children:
          - id: PromptArguments.TsqVYY|E2dFDl
            code: |2
                public List<String> inputs = new ArrayList<>();
                public String absoluteFilePath;
                public Path project;
                public Command command;
                public String yaml;
                // Editor active when the prompt was built; used as a hint for tag replacement.
                private WeakReference<Object> editor;
                public boolean processorEnabled;
                // follow-ups, so they stay bound to their own session regardless of the (global) UI selection.
                public volatile String sessionUuid;
                // Session prompt a /call sub-session was started from; links its result back to the session.
                public Prompt origin;
          - id: PromptArguments.setEditor
            code: |2
                public void setEditor(Object editor) {
                  this.editor = editor != null ? new WeakReference<>(editor) : null;
                }
          - id: PromptArguments.getEditor
            code: |2
                public Object getEditor() {
                  return editor != null ? editor.get() : null;
                }
          - id: PromptArguments.copy
            code: |2
                public PromptArguments copy() {
                  PromptArguments c = new PromptArguments();
                  c.inputs = new ArrayList<>(inputs);
                  c.absoluteFilePath = absoluteFilePath;
                  c.project = project;
                  c.command = command;
                  c.yaml = yaml;
                  c.setEditor(getEditor());
                  c.processorEnabled = processorEnabled;
                  c.sessionUuid = sessionUuid;
                  c.origin = origin;
                  return c;
                }
```
/answer a47e-8a-89 allow
ReasoningToken: 3498
Control Request:
```yaml
id: a47e-8b-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: createRequest\(|setPrompt\(|getPrompt\(\)
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 40
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
    name: getHash
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    regexp: class SessionRequestCallbacks
  reason: "Check where createRequest is invoked, how the request keeps its Prompt, and how session hashes are built"
```
/answer a47e-8b-0 allow
Control Request:
```yaml
id: a47e-8c-8b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/connector/AdaptingConnector.java
          matches:
          - "public IModelRequest createRequest(Prompt prompt, IProgress mon) {"
          - "return getConnector(prompt.config.model).createRequest(prompt, mon);"
        - path: xy/ai/conscious/connector/IAIConnector.java
          matches:
          - "REQ createRequest(Prompt prompt, IProgress mon);"
        - path: xy/ai/conscious/connector/claude/ClaudeConnector.java
          matches:
          - "public ClaudeRequest createRequest(Prompt prompt, IProgress mon) {"
          - V1MessagesResponse httpResp = createClient(req.getPrompt().config.keys).messages_post(req.params);
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "public CCRequest createRequest(Prompt prompt, IProgress mon) {"
        - path: xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
          matches:
          - "public DeepSeekRequest createRequest(Prompt prompt, IProgress mon) {"
          - "builder.header(\"Authorization\", \"Bearer \" + req.getPrompt().config.keys);"
        - path: xy/ai/conscious/connector/google/GeminiBatchConnector.java
          matches:
          - "String model = segment(first.getPrompt().config.model.apiName, \"models/\");"
          - String key = first.getPrompt().config.keys;
          - "if (!model.equals(segment(request.getPrompt().config.model.apiName, \"models/\")))"
          - "if (!Objects.equals(key, request.getPrompt().config.keys))"
        - path: xy/ai/conscious/connector/google/GeminiBatchMapping.java
          matches:
          - var settings = source.getPrompt().config;
        - path: xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - "public GeminiRequest createRequest(Prompt prompt, IProgress mon) {"
          - var response = client(req.getPrompt().config.keys).CreateInteraction(req.body);
        - path: xy/ai/conscious/connector/mcp/MCPConnector.java
          matches:
          - "public MCPRequest createRequest(Prompt prompt, IProgress mon) {"
          - String key = sessionKeyOf(req.getPrompt());
          - "JsonNode result = client.callTool(name, arguments, call.path(\"id\"), sessionKeyOf(req.getPrompt()), req.tools, req.mcpcIgnoreAdditions);"
        - path: xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - "public OpenAIRequest createRequest(Prompt prompt, IProgress mon) {"
          - String keys = req.getPrompt().config.keys;
          - "String cacheKey = req.cacheKey == null ? req.getPrompt().sessionId() : req.cacheKey;"
        - path: xy/ai/conscious/harness/PromptHandler.java
          matches:
          - "IModelRequest req = connector.createRequest(prompt, sub);"
          - req.setPrompt(prompt);
          - res.prompt = req.getPrompt();
          - Prompt prompt = req.getPrompt();
        - path: xy/ai/conscious/model/AbstractModelRequest.java
          matches:
          - "public Prompt getPrompt() {"
          - "public void setPrompt(Prompt prompt) {"
        - path: xy/ai/conscious/model/IModelRequest.java
          matches:
          - public Prompt getPrompt();
          - public void setPrompt(Prompt prompt);
        - path: xy/ai/workbench/EditorInterface.java
          matches:
          - OutputMode outputMode = req.getPrompt().config.outputMode;
          - PromptArguments arg = req.getPrompt().arg;
        - path: xy/ai/workbench/eclipse/GitSupport.java
          matches:
          - Prompt prompt = req.getPrompt();
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
        nodes:
        - id: SessionParameters.getHash
          code: "\tpublic String getHash() {\n\t\tif (hash == null)\n\t\t\thash = computeHash();\n\t\treturn hash;\n\t}\n"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        nodes:
        - id: OpenAIConnector.SessionRequestCallbacks
          code: |2
              private final class SessionRequestCallbacks extends SessionCallbacks.Request<ObjectNode> {
                private final boolean oauth;
                private String lastCallId;
                private Path cacheSource;
                private boolean hasInput;

                SessionRequestCallbacks(boolean oauth) {
                  this.oauth = oauth;
                }

                @Override
                public void restoreCache(Path source) {
                  // Before the first input item, later includes (including recursive ones) win.
                  if (!hasInput)
                    cacheSource = source;
                }

                @Override
                public ObjectNode message(Role role, String text) {
                  hasInput = true;
                  ObjectNode node = mapper.createObjectNode();
                  EasyInputMessage msg = new EasyInputMessage(node);
                  msg.setType(TypeEnum.MESSAGE);
                  msg.setRole(role == Role.Agent ? RoleEnum.ASSISTANT : RoleEnum.USER);
                  msg.setContent(new OneOfContent(TextNode.valueOf(text)));
                  return node;
                }

                @Override
                protected ObjectNode renderToolCall(ToolCall call) {
                  hasInput = true;
                  ObjectNode node = mapper.createObjectNode();
                  FunctionToolCall ftc = new FunctionToolCall(node);
                  ftc.setType(InputElementTypeEnum.FUNCTION_CALL);
                  ftc.setCallId(lastCallId = call.id);
                  ftc.setName(call.name);
                  if (oauth)
                    ftc.setNamespace(TOOL_NAMESPACE);
                  ftc.setArguments(call.arguments == null ? "{}" : call.arguments.toString());
                  return node;
                }

                @Override
                protected ObjectNode renderToolResult(ToolResult result) {
                  hasInput = true;
                  ObjectNode node = mapper.createObjectNode();
                  FunctionCallOutputItemParam out = new FunctionCallOutputItemParam(node);
                  out.setType(OutputElementTypeEnum.FUNCTION_CALL_OUTPUT);
                  out.setCallId(new AnyOfParam(TextNode.valueOf(result.id != null ? result.id : lastCallId != null ? lastCallId : "")));
                  out.setOutput(new OneOfOutput(TextNode.valueOf(result.content == null ? "" : result.content)));
                  return node;
                }

                @Override
                public ObjectNode reasoning(Role role, List<String> texts, String meta) {
                  hasInput = true;
                  if (meta != null && !meta.isBlank())
                    try {
                      JsonNode item = mapper.readTree(meta);
                      // sessions stored before reasoning replay carry an empty meta object
                      if (item.isObject() && item.has("type"))
                        return (ObjectNode) item;
                    } catch (Exception e) {
                      LOG.error("Invalid Thinking Meta JSON, falling back to plain text: " + e.getMessage(), e);
                    }
                  return message(role, SessionRenderer.reasoning(texts, null));
                }
              }
```
/answer a47e-8c-8b allow
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 124468, in: 38, out: 27172, reason: 3590, read: 991253, write: 97258, start: 1798280553810, end: 1798280597319, time: 43371, total: 206879, control: 138, recv: 494
ReasoningToken: 3590
Ich habe nichts geändert. Dein Gegenvorschlag ist machbar und sauberer als mein erster Entwurf. Ich würde ihn mit ein paar Anpassungen umsetzen.

## Warum die späte Schicht passt
- `PromptHandler` ruft `connector.createRequest(prompt)` auf und setzt danach mit `req.setPrompt(prompt)` das **ursprüngliche** Prompt auf den Request.
- Alles, was in `createRequest` aufgelöst wird, bleibt also lokal. `Prompt.sessionId()`, der OpenAI-Cache-Key und der `FrozenConfig`-Hash basieren weiter auf den rohen Einträgen. Sie ändern sich nicht, wenn sich der Inhalt einer inkludierten Datei ändert.
- Die Auflösung gehört damit in `createRequest` bzw. in den `SessionProcessor`, der dort ohnehin aufgerufen wird.

## Systemprompt
**Rohdaten:**
- `FrozenConfig.systemPrompt` wird zu einer `List<String>` mit den Listeneinträgen plus dem Freitext als letztem Element. Keine Präfixe, kein Include-Wissen.
- Hash und `SessionParameters.equalsConfig` arbeiten auf dieser Liste.

**Rendering:**
- Ein `SystemPromptRenderer` formatiert und löst im selben Schritt auf. Der Resolver allein reicht nicht, weil Präfix und Include-Erkennung zusammenhängen.
- Pro Eintrag gilt:
  - Include-Zeile: expandieren, rekursiv, ohne Präfix.
  - Sonst: `- ` voranstellen.
- Mehrzeiliger Freitext wird zeilenweise geprüft.

**Aufrufstellen:**
- Claude, OpenAI, DeepSeek und Gemini rufen ihn über den vorhandenen `SessionProcessor` auf.
- Claude Code bekommt den Renderer direkt, weil er schon den `includeAdapter` hat.

**Claude Code im Detail:**
- `CCSessionParameters` behält die rohe Liste für Hash und `equals`. Die UI ordnet Sessions über `FrozenConfig.from(cfg)` zu, das würde sonst nie mehr passen.
- Für `--system-prompt` bekommt es einen `Supplier<String>`. Der wird nur in `buildBaseCommand()` ausgewertet, also nur beim Prozessstart. Das setzt deine Annahme „nur initial relevant“ exakt um und spart das Datei-Lesen bei jedem Prompt.

**Warum nicht zentral in `AdaptingConnector.createRequest`:**
- Tests und andere Aufrufer rufen die Connectors direkt auf (`OpenAICacheRestoreTest`, `PromptValidationTest`). Sie würden den Systemprompt dann still verlieren.
- Claude Code braucht Roh- und Auflösungsstand getrennt.

## Selection-Input
- Die Auflösung gehört in `SessionProcessor.process(...)`, und zwar in die beiden Zweige `!enabled`.
- Dort wird heute nur roh verbunden. Künftig läuft vorher der Include-Resolver, und das Ergebnis geht weiter als **eine** User-Message. Das Verhalten bleibt wie bisher, nur mit expandierten Includes.
- Der Converter-Modus bleibt unverändert. Er braucht den Rohtext, weil der `SessionProcessor` Includes und Rollen-Marker in einem Durchlauf verarbeitet.
- Claude Code löst Includes in `CCConnector.createRequest` schon heute immer auf. Dort ist nichts zu tun, und es gibt keine Doppelauflösung.
- Der Resolver nutzt als Rekursion den `IncludeProcessor` und nicht den `SessionProcessor`. Rollen-Marker in inkludierten Dateien bleiben im Selection-Modus also Klartext. Das passt zu „Selection = Rohtext“.
- Das Ergebnis ist immer aktuell, weil bei jedem Request neu aufgelöst wird.

## Aufwand
Der Typwechsel `String` → `List<String>` betrifft:
- `FrozenConfig`
- `SessionParameters` und `CCSessionParameters`
- `PromptInputHandler` (Blank-Check)
- `SessionDetailDialog` (Anzeige)
- `MCPRequest` (Feld ungenutzt, kann entfallen oder auf die Liste umgestellt werden)
- die vier API-Connectors und `CCConnector`

Dazu kommen der neue Renderer und der Resolver. Der `IncludeResolver` kann die Logik des geplanten `SystemPromptResolver` übernehmen.

## Entscheidungen für dich
1. **Freitext-Trennung:** Heute steht vor dem Freitext eine Leerzeile (`\n- text`). In einer reinen Stringliste geht diese Unterscheidung verloren. Soll der Renderer die Leerzeile für das letzte Element weiter erzeugen, oder darf sich das Format minimal ändern? Eine Änderung verwirft einmalig den Provider-Cache.
2. **Fehlerverhalten:** Ein ungültiger Pfad im Systemprompt bricht den Request ab, wie bei Inputs. Alternativ könnte man die Zeile unverändert lassen. Ich empfehle den Abbruch.
3. **`InputStats`:** Die Token-Anzeige verwendet eine eigene Formatierung (`* `, `.`). Sie sollte denselben Renderer nutzen, damit sie den expandierten Text zählt. Das braucht den `IncludeAdapter` der UI und ist eine optionale Erweiterung.

Soll ich so umsetzen? Dann brauche ich noch deine Antwort zu Punkt 1 und 3.
Gib mir eine Minute
Keine generischen Functionals wie Supplier. Der Prefix "-" ist eigentlich nur für Auswahlliste relevant und kann im Freitext selbst eingefügt werden. Ja, im fehlerfall Abbrechen. InputStats soll simpel bleiben als reine Aproximation und muss nicht tief auflösen.
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 130236, in: 40, out: 27202, read: 1088510, write: 102994, start: 1798280852803, end: 1798280854155, time: 1307, total: 208186, control: 45, sent: 1, recv: 14
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Klar, ich warte. Bis du dich meldest, ändere ich nichts.

SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Dann setze ich so um:
- Das `- `-Präfix gibt es nur für Listeneinträge. Der Freitext wird unverändert übernommen.
- `FrozenConfig` hält dafür Listeneinträge und Freitext getrennt.
- Claude Code bekommt den Renderer als Objekt statt als `Supplier`.

Zuerst kommen die neuen Klassen und `FrozenConfig`.
ReasoningToken: 6597
Control Request:
```yaml
id: a47e-8d-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IncludeResolver.java
    source: |
      package xy.ai.conscious.harness;

      import java.util.ArrayList;
      import java.util.List;
      import java.util.stream.Collectors;

      /**
       * Expands include tags standing on their own line, recursively. Session markers
       * and commands are left untouched as plain text.
       */
      public class IncludeResolver {

        private final IncludeProcessor<String> processor;

        public IncludeResolver(IIncludeAdapter adapter) {
          this.processor = new IncludeProcessor<>(adapter);
        }

        public boolean hasInclude(String text) {
          return text != null && text.lines().anyMatch(l -> IncludeProcessor.INCLUDE_LINE.matcher(l).matches());
        }

        public String resolve(String text) {
          if (!hasInclude(text))
            return text;
          List<String> out = new ArrayList<>();
          SessionCallbacks<String> callbacks = (role, content) -> content;
          processor.processText(text, List.of(), callbacks, out, processor);
          return out.stream().map(String::strip).filter(s -> !s.isBlank()).collect(Collectors.joining("\n"));
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SystemPromptRenderer.java
    source: |
      package xy.ai.conscious.harness;

      import java.util.List;

      /**
       * Renders the system prompt from the selected entries and the free text. Entries
       * are bulleted unless they are include lines, which are expanded instead.
       */
      public class SystemPromptRenderer {

        private final IncludeResolver resolver;

        public SystemPromptRenderer(IncludeResolver resolver) {
          this.resolver = resolver;
        }

        public String render(FrozenConfig config) {
          return render(config.systemPrompt, config.systemFreeText);
        }

        public String render(List<String> entries, String freeText) {
          if (entries == null)
            return null;
          StringBuilder sb = new StringBuilder();
          for (String entry : entries) {
            if (!resolver.hasInclude(entry)) {
              sb.append("- ").append(entry).append("\n");
              continue;
            }
            String expanded = resolver.resolve(entry);
            if (!expanded.isBlank())
              sb.append(expanded).append("\n");
          }
          if (freeText != null && !freeText.isBlank()) {
            String expanded = resolver.resolve(freeText);
            if (!expanded.isBlank())
              sb.append("\n").append(expanded).append("\n");
          }
          return sb.toString();
        }
      }
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.219SGp|lqBGa2
    old_text: public final String systemPrompt;
    new_text: |-
      public final List<String> systemPrompt;
        public final String systemFreeText;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.FrozenConfig
    old_text: "List<String> tools, String systemPrompt, Double topP"
    new_text: "List<String> tools, List<String> systemPrompt, String systemFreeText, Double topP"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.FrozenConfig
    old_text: this.systemPrompt = systemPrompt;
    new_text: |-
      this.systemPrompt = systemPrompt;
          this.systemFreeText = systemFreeText;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.copy
    old_text: "tools, systemPrompt, topP,"
    new_text: "tools, systemPrompt, systemFreeText, topP,"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.withOutputMode
    old_text: "tools, systemPrompt, topP,"
    new_text: "tools, systemPrompt, systemFreeText, topP,"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.from
    old_text: "tools, systemPrompt, cfg.getTopP()"
    new_text: "tools, systemPrompt, systemFreeText, cfg.getTopP()"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.computeHash
    old_text: + systemPrompt + "|" + topP
    new_text: + systemPrompt + "|" + systemFreeText + "|" + topP
  edit_marks:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.from
    start_marker: String systemPrompt = null;
    end_marker: systemPrompt = sb.toString();
    content: |-
      List<String> systemPrompt = null;
          String systemFreeText = null;
          if (cfg.isInputEnabled(InputMode.SystemPrompt)) {
            String[] rawPrompt = cfg.getSystemPrompt();
            systemPrompt = Arrays.stream(rawPrompt != null ? rawPrompt : new String[0]).filter(e -> !e.startsWith("#")).toList();
            String freeText = cfg.getFreeText();
            if (freeText != null && !freeText.isBlank())
              systemFreeText = freeText;
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    id: FrozenConfig.getHash
    position: before
    source: |2
        public boolean hasSystemPrompt() {
          return systemPrompt != null && systemPrompt.stream().anyMatch(e -> !e.isBlank()) || systemFreeText != null;
        }

        /**
         * Unrendered system prompt used for session identity; null when disabled.
         */
        public String rawSystemPrompt() {
          if (systemPrompt == null)
            return null;
          String entries = String.join("\n", systemPrompt);
          return systemFreeText == null ? entries : entries + "\n\n" + systemFreeText;
        }
  reason: Create IncludeResolver and SystemPromptRenderer; change FrozenConfig to hold raw entries and free text
```
/answer a47e-8d-0 allow
ReasoningToken: 55
Control Request:
```yaml
id: a47e-8e-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
    ids:
    - FrozenConfig.from
    - FrozenConfig.computeHash
  reason: Verify edited FrozenConfig.from
```
/answer a47e-8e-0 allow
Control Request:
```yaml
id: a47e-8f-8e
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/FrozenConfig.java
        nodes:
        - id: FrozenConfig.from
          type: MethodDeclaration
          code: |2
              public static FrozenConfig from(ConfigManager cfg) {
                List<String> systemPrompt = null;
                String systemFreeText = null;
                if (cfg.isInputEnabled(InputMode.SystemPrompt)) {
                  String[] rawPrompt = cfg.getSystemPrompt();
                  systemPrompt = Arrays.stream(rawPrompt != null ? rawPrompt : new String[0]).filter(e -> !e.startsWith("#")).toList();
                  String freeText = cfg.getFreeText();
                  if (freeText != null && !freeText.isBlank())
                    systemFreeText = freeText;
                }
                String[] rawTools = cfg.isInputEnabled(InputMode.Tools) ? cfg.getEnabledTools() : null;
                List<String> tools = List.of(rawTools != null ? rawTools : new String[0]);
                String keys = cfg.getKeys();
                for (String key : keys.split(",")) if (cfg.getModel().cap.acceptsKey(key))
                  keys = key;
                return new FrozenConfig(keys, cfg.getModel(), cfg.getProfile(), cfg.getReasoning(), tools, systemPrompt, systemFreeText, cfg.getTopP(), cfg.getTemperature(), cfg.getMaxOutputTokens(), cfg.getReasoningBudget(), cfg.getCacheMode(), cfg.getOuputMode(), cfg.getMcpcIgnoreAdditions(), cfg.getRuleSettings());
              }
        - id: FrozenConfig.computeHash
          type: MethodDeclaration
          code: |2
              private String computeHash() {
                String input = (model != null ? model.apiName : "") + "|" + (profile != null ? profile.name : "") + "|" + (reasoning != null ? reasoning.name() : "") + "|" + String.join(",", tools) + "|" + systemPrompt + "|" + systemFreeText + "|" + topP + "|" + temperature + "|" + maxOutputTokens + "|" + reasoningBudget;
                return Hash.hash(input);
              }
```
/answer a47e-8f-8e allow
Text:
 Als Nächstes folgen `SessionProcessor`, die Connectors, `PromptInputHandler` und die Claude-Code-Parameter.
ReasoningToken: 99
Control Request:
```yaml
id: a47e-90-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    name: CCConnector
  reason: Read CCSessionParameters structure and the connector blocks to edit precisely
```
/answer a47e-90-0 allow
Control Request:
```yaml
id: a47e-91-90
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        nodes:
        - id: UFnlmf|lEjnOe
          excert: import java.nio.file.Path;
        - id: CCSessionParameters
          excert: "public class CCSessionParameters extends SessionParameters {"
          children:
          - id: CCSessionParameters.vATDDU|Ywvkst
            excert: private static final String SCRIPT = System.getProperty("user.home")
          - id: CCSessionParameters.CCSessionParameters
            excert: "public CCSessionParameters(Path cwd, String systemPrompt, List<String> tools, M…"
          - id: CCSessionParameters.equals
            excert: "public boolean equals(ConfigManager cfg, Path cwd, String filePath, List<String…"
          - id: CCSessionParameters.getHash
            excert: public String getHash()
          - id: CCSessionParameters.computeHash
            excert: protected String computeHash()
          - id: CCSessionParameters.buildBaseCommand
            excert: public List<String> buildBaseCommand()
          - id: CCSessionParameters.buildEvironment
            excert: public void buildEvironment(ProcessBuilder pb)
          - id: CCSessionParameters.setTitle
            excert: public void setTitle(String title)
          - id: CCSessionParameters.getTitle
            excert: public String getTitle()
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector
          excert: "public class CCConnector implements IAIConnector<CCRequest, CCResponse> {"
          children:
          - id: CCConnector.CCConnector
            code: |2
                public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdapter, MCPCEndpoint mcpc) {
                  this.sessionManager = sessionManager;
                  this.includeProcessor = new IncludeProcessor<>(includeAdapter);
                  this.mcpc = mcpc;
                  this.controlClient = new CCControlClient(mcpc);
                }
```
/answer a47e-91-90 allow
Control Request:
```yaml
id: a47e-92-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    ids:
    - UFnlmf|lEjnOe
    - CCSessionParameters.vATDDU|Ywvkst
    - CCSessionParameters.computeHash
    - CCSessionParameters.setTitle
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    ids:
    - CCConnector.gou8f5|HpLhDC
  reason: Read CCSessionParameters fields/computeHash/imports and CCConnector fields/imports
```
/answer a47e-92-0 allow
Control Request:
```yaml
id: a47e-93-92
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        nodes:
        - id: UFnlmf|lEjnOe
          type: ImportGroup
          code: |
            import java.nio.file.Path;
            import java.util.ArrayList;
            import java.util.List;

            import xy.ai.conscious.connector.SessionParameters;
            import xy.ai.conscious.core.AgentProfile;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.harness.FrozenConfig;
            import xy.ai.conscious.model.CacheMode;
            import xy.ai.conscious.model.Model;
            import xy.ai.conscious.model.Reasoning;
            import xy.ai.conscious.tools.Hash;
        - id: CCSessionParameters.vATDDU|Ywvkst
          type: StatementGroup
          code: "\tprivate static final String SCRIPT = System.getProperty(\"user.home\")\n\t\t\t+ \"/xyan/xy.ai.workbench/claude-code/claude-session.sh\";\n\tprivate static final String COMMAND = \"claude\";\n\tprivate String title;\n\tpublic final String cliProfile;\n\tprivate String hash;\n"
        - id: CCSessionParameters.computeHash
          type: MethodDeclaration
          code: "\tprotected String computeHash() {\n\t\tString input = cliProfile + \"|\" + super.computeHash();\n\t\treturn Hash.hash(input);\n\t}\n"
        - id: CCSessionParameters.setTitle
          type: MethodDeclaration
          code: "\tpublic void setTitle(String title) {\n\t\tif (this.title == null)\n\t\t\tthis.title = title;\n\t}\n"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        nodes:
        - id: CCConnector.gou8f5|HpLhDC
          type: StatementGroup
          code: |2
              private static final int DEAD_TIMEOUT = 180_000;
              private static final long CONTROL_CHECK_INTERVAL_MS = 300;
              private static final long IDLE_WAIT_MS = 50;
              private final CCRequestBuilder requestBuilder = new CCRequestBuilder();
              private final ProtocolParser jsonParser = new ProtocolParser();
              private final MCPCEndpoint mcpc;
              private final CCControlClient controlClient;
              private final SessionCallbacks<String> callbacks = new SessionRequestCallbacks();
              private final CCSessionManager sessionManager;
              private final IncludeProcessor<String> includeProcessor;
```
/answer a47e-93-92 allow
ReasoningToken: 430
Control Request:
```yaml
id: a47e-94-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.vATDDU|Ywvkst
    old_text: "\tprivate String hash;"
    new_text: "\tprivate String hash;\n\tprivate FrozenConfig promptSource;\n\tprivate SystemPromptRenderer promptRenderer;"
    addImport:
    - import xy.ai.conscious.harness.SystemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.buildBaseCommand
    old_text: "cmd.add(systemPrompt != null ? systemPrompt : \"\");"
    new_text: cmd.add(launchSystemPrompt());
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.gou8f5|HpLhDC
    old_text: "\tprivate final IncludeProcessor<String> includeProcessor;"
    new_text: "\tprivate final IncludeProcessor<String> includeProcessor;\n  private final SystemPromptRenderer systemPromptRenderer;"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.CCConnector
    old_text: '    this.mcpc = mcpc;'
    new_text: |2-
          this.systemPromptRenderer = new SystemPromptRenderer(new IncludeResolver(includeAdapter));
          this.mcpc = mcpc;
    addImport:
    - import xy.ai.conscious.harness.IncludeResolver;
    - import xy.ai.conscious.harness.SystemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: "req.arg.project, fc.systemPrompt, fc.tools"
    new_text: "req.arg.project, fc.rawSystemPrompt(), fc.tools"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: '    params.setTitle(req.title);'
    new_text: |2-
          params.setSystemPromptSource(fc, systemPromptRenderer);
          params.setTitle(req.title);
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
    id: SessionParameters.equalsConfig
    old_text: "Objects.equals(cfg.systemPrompt, systemPrompt)"
    new_text: "Objects.equals(cfg.rawSystemPrompt(), systemPrompt)"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptInputHandler.java
    id: PromptInputHandler.buildPrompt_2
    old_text: (frozen.systemPrompt == null || frozen.systemPrompt.isBlank())
    new_text: '!frozen.hasSystemPrompt()'
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
    id: MCPConnector.createRequest
    old_text: "prompt.config.systemPrompt,"
    new_text: "prompt.config.rawSystemPrompt(),"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claude/ClaudeConnector.java
    id: ClaudeConnector.createRequest
    old_text: |2-
          if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            system.add(textBlock(fc.systemPrompt));
    new_text: |2-
          String systemText = sessionProcessor.renderSystemPrompt(fc);
          if (systemText != null && !systemText.isBlank())
            system.add(textBlock(systemText));
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    id: OpenAIConnector.createRequest
    old_text: |2-
          if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            part.setInstructions(new AnyOfParam(TextNode.valueOf(fc.systemPrompt)));
    new_text: |2-
          String systemText = sessionProcessor.renderSystemPrompt(fc);
          if (systemText != null && !systemText.isBlank())
            part.setInstructions(new AnyOfParam(TextNode.valueOf(systemText)));
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
    id: DeepSeekConnector.createRequest
    old_text: |2-
          if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            part.setInstructions(
    new_text: |2-
          String systemText = sessionProcessor.renderSystemPrompt(fc);
          if (systemText != null && !systemText.isBlank())
            part.setInstructions(
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
    id: DeepSeekConnector.createRequest
    old_text: AnyOfInstructions(TextNode.valueOf(fc.systemPrompt))
    new_text: AnyOfInstructions(TextNode.valueOf(systemText))
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
    id: GeminiConnector.createRequest
    old_text: |2-
          if (fc.systemPrompt != null && !fc.systemPrompt.isBlank())
            request.setSystemInstruction(fc.systemPrompt);
    new_text: |2-
          String systemText = sessionProcessor.renderSystemPrompt(fc);
          if (systemText != null && !systemText.isBlank())
            request.setSystemInstruction(systemText);
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.SessionProcessor
    old_text: '    this.includeProcessor = new IncludeProcessor<>(adapter);'
    new_text: |2-
          this.includeProcessor = new IncludeProcessor<>(adapter);
          this.includeResolver = new IncludeResolver(adapter);
          this.systemPromptRenderer = new SystemPromptRenderer(includeResolver);
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.xlYT76|PduIEz
    old_text: '  private final IncludeProcessor<M> includeProcessor;'
    new_text: |2-
        private final IncludeProcessor<M> includeProcessor;
        private final IncludeResolver includeResolver;
        private final SystemPromptRenderer systemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.process
    old_text: |2-
            if (!joined.isBlank())
              out.add(callbacks.message(Role.User, joined));
    new_text: |2-
            if (!joined.isBlank())
              addPlain(includeResolver.resolve(joined), callbacks, out);
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.process_2
    old_text: |2-
            if (input != null && !input.isBlank())
              out.add(callbacks.message(Role.User, input));
    new_text: |2-
            if (input != null && !input.isBlank())
              addPlain(includeResolver.resolve(input), callbacks, out);
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.setTitle
    position: before
    source: "\tpublic void setSystemPromptSource(FrozenConfig source, SystemPromptRenderer renderer) {\n\t\tthis.promptSource = source;\n\t\tthis.promptRenderer = renderer;\n\t}\n\n\tprivate String launchSystemPrompt() {\n\t\tif (promptSource == null || promptRenderer == null)\n\t\t\treturn systemPrompt != null ? systemPrompt : \"\";\n\t\tString rendered = promptRenderer.render(promptSource);\n\t\treturn rendered != null ? rendered : \"\";\n\t}\n"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
    id: SessionProcessor.flush
    position: before
    source: |2
        public String renderSystemPrompt(FrozenConfig config) {
          return systemPromptRenderer.render(config);
        }

        private void addPlain(String text, SessionCallbacks<M> callbacks, List<M> out) {
          if (!text.isBlank())
            out.add(callbacks.message(Role.User, text));
        }
  reason: "Wire renderer into Claude Code, raw prompt for session identity, and system prompt rendering in all API connectors"
```
/answer a47e-94-0 allow
Control Request:
```yaml
id: a47e-95-94
result:
  structuredContent:
    insert:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        id: CCSessionParameters.setTitle
        inserted: 2
        ids:
        - CCSessionParameters.setSystemPromptSource
        - CCSessionParameters.launchSystemPrompt
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
        id: SessionProcessor.flush
        inserted: 2
        ids:
        - SessionProcessor.renderSystemPrompt
        - SessionProcessor.addPlain
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        id: CCSessionParameters.buildBaseCommand
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        id: CCConnector.CCConnector
        imports:
          added:
          - import xy.ai.conscious.harness.IncludeResolver;
          - import xy.ai.conscious.harness.SystemPromptRenderer;
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        id: CCConnector.executeRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/SessionParameters.java
        id: SessionParameters.equalsConfig
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/PromptInputHandler.java
        id: PromptInputHandler.buildPrompt_2
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/mcp/MCPConnector.java
        id: MCPConnector.createRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claude/ClaudeConnector.java
        id: ClaudeConnector.createRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        id: OpenAIConnector.createRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/deepseek/DeepSeekConnector.java
        id: DeepSeekConnector.createRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
        id: GeminiConnector.createRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
        id: SessionProcessor.SessionProcessor
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
        id: SessionProcessor.xlYT76|PduIEz
        new_id: SessionProcessor.YoQsDV|mjzvOk
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionProcessor.java
        ids:
        - SessionProcessor.process
        - SessionProcessor.process_2
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
        id: CCSessionParameters.vATDDU|Ywvkst
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: '  private String hash;'
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
        id: CCConnector.gou8f5|HpLhDC
        error: Text not found in node; its content appears to have changed.
        reason: content_changed
        guess: '  private final IncludeProcessor<String> includeProcessor;'
```
/answer a47e-95-94 allow
ReasoningToken: 157
Control Request:
```yaml
id: a47e-96-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.vATDDU|Ywvkst
    old_text: private String hash;
    new_text: "private String hash;\n\tprivate FrozenConfig promptSource;\n\tprivate SystemPromptRenderer promptRenderer;"
    addImport:
    - import xy.ai.conscious.harness.SystemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.gou8f5|HpLhDC
    old_text: private final IncludeProcessor<String> includeProcessor;
    new_text: |-
      private final IncludeProcessor<String> includeProcessor;
        private final SystemPromptRenderer systemPromptRenderer;
  reason: Retry the two field insertions that failed on whitespace
```
/answer a47e-96-0 allow
Text:
 Alle Änderungen sind eingespielt. Ich starte jetzt den Build und die Tests.
Control Request:
```yaml
id: a47e-97-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Build and run connector tests to verify the changes compile and nothing regressed
```
/answer a47e-97-0 allow
Control Request:
```yaml
id: a47e-98-97
result:
  structuredContent:
    results:
    - index: 0
      exit_code: 1
      stdout: |
        FAIL (exit 1): 1 failed, 137 passed - 0 errors, 0 warnings
        Failed tests:
          OpenAICacheRestoreTest:converterOffLeavesIncludeAsTextAndKeepsTheBranchKey() => java.lang.IllegalStateException: Could not read include target: /tmp/junit-9881416022826147835/missing.md @ PathIncludeCommand.java:41
        Full details: /tmp/junit-test-dump-20261226-113101.log
```
/answer a47e-98-97 allow
Text:
 Ein Test schlägt fehl. Er prüft ausdrücklich das alte Verhalten, bei dem ein Include im Nicht-Converter-Modus als Text stehen bleibt. Ich sehe ihn mir an.
ReasoningToken: 58
Control Request:
```yaml
id: a47e-99-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
    name: converterOffLeavesIncludeAsTextAndKeepsTheBranchKey
  reason: Inspect the failing test that encodes the old converter-off behavior
```
/answer a47e-99-0 allow
Control Request:
```yaml
id: a47e-9a-99
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
        nodes:
        - id: OpenAICacheRestoreTest.converterOffLeavesIncludeAsTextAndKeepsTheBranchKey
          code: |2
              @Test
              void converterOffLeavesIncludeAsTextAndKeepsTheBranchKey() throws IOException {
                String input = include(dir.resolve("missing.md"));
                Prompt prompt = prompt(dir.resolve("branch.md"), input, false, false, config(100L));
                OpenAIRequest request = request(prompt);
                assertCacheKey(prompt.sessionId(), request);
                assertEquals(input, request.request.node().path("input").path(0).path("content").asText());
              }
```
/answer a47e-9a-99 allow
ReasoningToken: 206
Control Request:
```yaml
id: a47e-9b-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: runBuild
  reason: Verify the main workbench sources still compile against the changed FrozenConfig
```
/answer a47e-9b-0 allow
Control Request:
```yaml
id: a47e-9c-9b
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (471 classes in /home/user/xyan/xy.ai.workbench/.bin)
```
/answer a47e-9c-9b allow
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 169942, in: 60, out: 44610, read: 2250664, write: 125272, start: 1798281075757, end: 1798281084971, time: 9155, total: 372879, control: 59, recv: 251
Die Include-Verarbeitung im Systemprompt und im Selection-Input ist umgesetzt. Der Build läuft durch. Beim Connector-Testlauf schlägt 1 von 138 Tests fehl, die anderen 137 laufen durch.

## Fehlgeschlagener Test
`OpenAICacheRestoreTest.converterOffLeavesIncludeAsTextAndKeepsTheBranchKey` prüft genau das alte Verhalten. Er erwartet, dass ein Include bei ausgeschaltetem Converter als Text stehen bleibt. Jetzt wird er aufgelöst, und `missing.md` bricht wie gewünscht mit einem Fehler ab.

Den Test habe ich nicht angefasst, weil du Tests nur auf Aufforderung änderst. Ich würde ihn so umschreiben, dass er Folgendes prüft:
- Der Include wird im Nicht-Converter-Modus expandiert, mit einer existierenden Datei.
- Der Cache-Key bleibt der Branch-Key.
- Ein fehlender Pfad bricht ab.

Soll ich das tun?

## Umsetzung
- **`FrozenConfig`:** Der Systemprompt besteht aus den Listeneinträgen (`systemPrompt`, `List<String>`) und dem Freitext (`systemFreeText`), ohne Präfix und ohne Include-Wissen. Nur der Hash arbeitet darauf. `null` bedeutet, dass der Systemprompt-Input deaktiviert ist.
- **`rawSystemPrompt()`:** Daraus entsteht ein unaufgelöster String für die Session-Identität. Er wird für `SessionParameters.equalsConfig`, Claude-Code-Sessions und `MCPRequest` verwendet.
- **`hasSystemPrompt()`:** Ersetzt den Blank-Check in `PromptInputHandler`.
- **`IncludeResolver`:**
  - Er löst Include-Zeilen rekursiv über den `IncludeProcessor` auf.
  - Rollen-Marker und Commands bleiben Klartext.
  - Ohne Include-Zeile kommt der Text unverändert zurück.
- **`SystemPromptRenderer`:**
  - Listeneinträge bekommen `- `. Include-Zeilen werden stattdessen expandiert.
  - Der Freitext wird unverändert übernommen, du setzt das `-` also selbst. Vor ihm steht weiterhin eine Leerzeile.
- **Selection-Input:** `SessionProcessor.process(...)` löst im Zweig „Converter aus“ jetzt Includes auf und liefert weiter eine einzige User-Message. Der Converter-Modus ist unverändert.
- **Connectors:** Claude, OpenAI, DeepSeek und Gemini rufen `sessionProcessor.renderSystemPrompt(fc)` in `createRequest` auf. Fehler brechen den Request ab.
- **Claude Code:**
  - Der `CCConnector` hat einen eigenen Renderer.
  - `CCSessionParameters` behält den Rohstring für Hash und `equals`.
  - Gerendert wird erst in `buildBaseCommand()`, also nur beim Prozessstart, und ohne `Supplier`.
- **`InputStats`:** unverändert.

Das Format des Systemprompts bleibt bei reinen Listeneinträgen identisch. Wenn ein Freitext gesetzt ist, entfällt sein bisheriges `- `. Dadurch ändert sich einmalig der Provider-Cache.

Neue Tests für `IncludeResolver` und `SystemPromptRenderer` habe ich nicht angelegt. Das mache ich nur auf Aufforderung.

Es ist nicht sinnvoll das CCSessionParameters als reines DTO diese Instanzen hält:
  private FrozenConfig promptSource;
  private SystemPromptRenderer promptRenderer;
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Verstanden. Die Parameter sollen reine Daten bleiben. Ich sehe mir an, wo `buildBaseCommand()` aufgerufen wird und wo der Prozess startet. So finde ich den passenden Ort für das Rendern.
ReasoningToken: 216
Control Request:
```yaml
id: a47e-9d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/test
    pattern: buildBaseCommand|buildEvironment|new CCSession\(|new CCSessionManager|setSystemPromptSource
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: Find callers of buildBaseCommand and the process start path to place rendering outside the DTO
```
/answer a47e-9d-0 allow
Control Request:
```yaml
id: a47e-9e-9d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/test
        matches:
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - "params.setSystemPromptSource(fc, systemPromptRenderer);"
        - path: xy/ai/conscious/connector/claudecode/CCSession.java
          matches:
          - List<String> cmd = parameters.buildBaseCommand();
          - parameters.buildEvironment(pb);
        - path: xy/ai/conscious/connector/claudecode/CCSessionManager.java
          matches:
          - "session = addSession(new CCSession(this, params));"
          - "return addSession(new CCSession(uuid, this, params));"
        - path: xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          matches:
          - "public List<String> buildBaseCommand() {"
          - "public void buildEvironment(ProcessBuilder pb) {"
          - "public void setSystemPromptSource(FrozenConfig source, SystemPromptRenderer renderer) {"
        - path: xy/ai/workbench/Activator.java
          matches:
          - ccSessionManager = new CCSessionManager();
        - path: xy/ai/workbench/view/ClaudeCodeSessionView.java
          matches:
          - "private static final CCSession CNEW_LAUDE_CODE_SESSION = new CCSession(CCSessionManager.CREATE_NEW_MARKER, null, new CCSessionParameters(Path.of(\"\", \"\"), \"\", null, Model.NONE, Reasoning.Disabled, AgentProfile.basic, \"\", CacheMode.Default, \"none\") {"
```
/answer a47e-9e-9d allow
Control Request:
```yaml
id: a47e-9f-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    regexp: buildBaseCommand|void prepare|private void start|void terminate
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    name: prepare
  reason: Read CCSession process start and CCConnector flow where session.prepare() is called
```
/answer a47e-9f-0 allow
Control Request:
```yaml
id: a47e-a0-9f
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
        nodes:
        - id: CCSession.start
          code: |2
              private synchronized void start() throws IOException {
                if (process != null) {
                  if (process.isAlive())
                    return;
                  terminate();
                }
                List<String> cmd = parameters.buildBaseCommand();
                if (resume)
                  cmd.add("--resume");
                else
                  cmd.add("--session-id");
                cmd.add(uuid);
                ProcessBuilder pb = new ProcessBuilder(cmd);
                parameters.buildEvironment(pb);
                pb.environment().put("MCPC_SESSION_ID", uuid);
                pb.redirectErrorStream(false);
                process = pb.start();
                stdin = JsonUtil.newWriter(process.getOutputStream());
                stdout = new TimedLineReader(JsonUtil.newReader(process.getInputStream()));
                stderr = new TimedLineReader(JsonUtil.newReader(process.getErrorStream()));
                startedAt = Instant.now();
                // after first start use resume
                resume = true;
                LOG.info("CLI started, uuid=" + uuid + ", workDir=" + parameters.cwd);
                notifyChanged();
              }
        - id: CCSession.terminate
          code: |2
              public synchronized void terminate() {
                if (process != null) {
                  try {
                    if (stdin != null)
                      stdin.close();
                  } catch (Exception ignored) {
                  }
                  process.destroy();
                  process = null;
                  stdin = null;
                  stdout = null;
                  stderr = null;
                  if (mirror != null)
                    try {
                      mirror.close();
                    } catch (IOException ignored) {
                    } finally {
                      mirror = null;
                    }
                  LOG.info("Terminated, uuid=" + uuid);
                  notifyChanged();
                }
              }
        - id: CCSession.prepare
          code: |2
              public synchronized void prepare() throws IOException {
                if (lastSentAt != null && isExpired()) {
                  if (isProcessAlive())
                    terminate();
                  throw new IllegalStateException("Session has expired and can no longer be used");
                }
                // idempotent
                start();
                if (stdin == null)
                  throw new IllegalStateException("STDIN unavailable after start(); process=" + process + ", uuid=" + uuid);
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
        nodes:
        - id: CCSession.prepare
          code: |2
              public synchronized void prepare() throws IOException {
                if (lastSentAt != null && isExpired()) {
                  if (isProcessAlive())
                    terminate();
                  throw new IllegalStateException("Session has expired and can no longer be used");
                }
                // idempotent
                start();
                if (stdin == null)
                  throw new IllegalStateException("STDIN unavailable after start(); process=" + process + ", uuid=" + uuid);
              }
```
/answer a47e-a0-9f allow
ReasoningToken: 639
Control Request:
```yaml
id: a47e-a1-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    - /home/user/xyan/xy.ai.workbench/connector/test
    - /home/user/xyan/xy.ai.workbench/test
    pattern: "\\.prepare\\(|[^a-zA-Z.]start\\(\\)|isProcessAlive"
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: Find all callers of session prepare/start and tests touching them
```
/answer a47e-a1-0 allow
Control Request:
```yaml
id: a47e-a2-a1
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        - /home/user/xyan/xy.ai.workbench/connector/test
        - /home/user/xyan/xy.ai.workbench/test
        matches:
        - path: xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - session.prepare();
        - path: xy/ai/conscious/connector/claudecode/CCSession.java
          matches:
          - if (isProcessAlive())
          - "private synchronized void start() throws IOException {"
          - start();
          - "throw new IllegalStateException(\"STDIN unavailable after start(); process=\" + process + \", uuid=\" + uuid);"
          - "throw new IllegalStateException(\"Cannot read \" + channel + \": the CLI process is not started\" + \" (uuid=\" + uuid + \", processAlive=\" + isProcessAlive() + \").\" + \" A prompt must be sent (writeLine) before reading.\");"
          - "private boolean isProcessAlive() {"
        - path: xy/ai/conscious/model/TimeStats.java
          matches:
          - "public void start() {"
```
/answer a47e-a2-a1 allow
Thinking:
`CCSession` besitzt den Prozess und hat nur einen Aufrufer, `CCConnector`, also gehört das Rendern dorthin. Konfiguration und Renderer werden an `prepare` übergeben statt gehalten, sodass `CCSessionParameters` ein reines DTO bleibt.


ReasoningToken: 334
Control Request:
```yaml
id: a47e-a3-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.Fvd2CU|ovZbuC
    old_text: "private String hash;\n\tprivate FrozenConfig promptSource;\n\tprivate SystemPromptRenderer promptRenderer;"
    new_text: private String hash;
    removeImport:
    - import xy.ai.conscious.harness.SystemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.buildBaseCommand
    old_text: "public List<String> buildBaseCommand() {"
    new_text: "public List<String> buildBaseCommand(String launchSystemPrompt) {"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.buildBaseCommand
    old_text: cmd.add(launchSystemPrompt());
    new_text: "cmd.add(launchSystemPrompt != null ? launchSystemPrompt : \"\");"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    id: CCSession.prepare
    old_text: "public synchronized void prepare() throws IOException {"
    new_text: "public synchronized void prepare(FrozenConfig config, SystemPromptRenderer renderer) throws IOException {"
    addImport:
    - import xy.ai.conscious.harness.FrozenConfig;
    - import xy.ai.conscious.harness.SystemPromptRenderer;
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    id: CCSession.prepare
    old_text: |2-
          start();
          if (stdin == null)
    new_text: |2-
          start(config, renderer);
          if (stdin == null)
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    id: CCSession.start
    old_text: "private synchronized void start() throws IOException {"
    new_text: "private synchronized void start(FrozenConfig config, SystemPromptRenderer renderer) throws IOException {"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSession.java
    id: CCSession.start
    old_text: parameters.buildBaseCommand();
    new_text: parameters.buildBaseCommand(renderer.render(config));
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: |2
          params.setSystemPromptSource(fc, systemPromptRenderer);
    new_text: ""
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
    id: CCConnector.executeRequest
    old_text: session.prepare();
    new_text: "session.prepare(fc, systemPromptRenderer);"
  delete:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.setSystemPromptSource
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
    id: CCSessionParameters.launchSystemPrompt
  reason: Move system prompt rendering from the DTO CCSessionParameters to process start in CCSession
```
/answer a47e-a3-0 allow
Control Request:
```yaml
id: a47e-a4-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    id: runBuild
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Rebuild and rerun connector tests after moving rendering out of the DTO
```
/answer a47e-a4-0 allow
Control Request:
```yaml
id: a47e-a5-a4
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (471 classes in /home/user/xyan/xy.ai.workbench/.bin)
    - index: 1
      exit_code: 1
      stdout: |
        FAIL (exit 1): 1 failed, 137 passed - 0 errors, 0 warnings
        Failed tests:
          OpenAICacheRestoreTest:converterOffLeavesIncludeAsTextAndKeepsTheBranchKey() => java.lang.IllegalStateException: Could not read include target: /tmp/junit-10062704156665323755/missing.md @ PathIncludeCommand.java:41
        Full details: /tmp/junit-test-dump-20261226-113615.log
```
/answer a47e-a5-a4 allow
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 183380, in: 72, out: 49283, read: 3024337, write: 134025, start: 1798281376178, end: 1798281381051, time: 4825, total: 453353, control: 48, recv: 125
`CCSessionParameters` ist wieder ein reines DTO und hält keine `FrozenConfig` und keinen Renderer mehr. Der Build läuft durch. Bei den Connector-Tests schlägt weiterhin derselbe eine Test fehl, 137 von 138 laufen durch.

## Änderung
- **`CCSessionParameters`:** Setter, die beiden Felder und `launchSystemPrompt()` sind entfernt. `buildBaseCommand(String launchSystemPrompt)` bekommt den fertigen Prompt als Argument.
- **`CCSession`:** Der Prozessstart sitzt hier. `prepare(FrozenConfig, SystemPromptRenderer)` reicht beide an `start(...)` durch, ohne sie zu speichern. Gerendert wird erst, wenn wirklich ein Prozess gestartet wird: `parameters.buildBaseCommand(renderer.render(config))`. `prepare` ist idempotent, bei einem laufenden Prozess werden also keine Dateien gelesen.
- **`CCConnector`:** Er ruft `session.prepare(fc, systemPromptRenderer)` auf. `setSystemPromptSource` entfällt. Der Rohstring (`fc.rawSystemPrompt()`) bleibt für Hash und Session-Zuordnung in den Parametern.

## Offener Test
Der Testfehler ist derselbe wie vorher: `OpenAICacheRestoreTest.converterOffLeavesIncludeAsTextAndKeepsTheBranchKey` erwartet das alte Verhalten, bei dem ein Include im Nicht-Converter-Modus als Text stehen bleibt. Soll ich ihn auf das neue Verhalten umschreiben? Er würde dann prüfen, dass ein Include bei ausgeschaltetem Converter expandiert wird, dass der Cache-Key der Branch-Key bleibt und dass ein fehlender Pfad abbricht.
Korrigiere den Test und schreibe neue. 
SystemInit:  id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Zuerst sehe ich mir den bestehenden Test samt Hilfsmethoden und die Test-Konventionen an.
ReasoningToken: 66
Control Request:
```yaml
id: a47e-a6-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
    regexp: .*
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/test
    pattern: IIncludeAdapter|class .*Fixture|new IncludeProcessor|SessionProcessor<
    file_include_mask:
    - '*.java'
    intent: find_examples_or_conventions
    limit: 30
  reason: Read the existing OpenAI test with its helpers and look for sibling harness tests/fixtures
```
/answer a47e-a6-0 allow
Control Request:
```yaml
id: a47e-a7-a6
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/test
        matches:
        - path: xy/ai/conscious/commands/include/CursorIncludeCommandTest.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter.EditorState;
        - path: xy/ai/conscious/commands/include/EditorIncludeCommandTest.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter.EditorState;
        - path: xy/ai/conscious/commands/include/EditorIncludeSupport.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "static List<String> run(Function<IIncludeAdapter, IIncludeCommand<String>> factory, IIncludeAdapter.EditorState state, String arg) {"
          - "private record StateAdapter(IIncludeAdapter.EditorState state) implements IIncludeAdapter {"
          - "public IIncludeAdapter.EditorState activeEditor() {"
        - path: xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
          matches:
          - "private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);"
        - path: xy/ai/conscious/harness/FileIncludeByteRangeTest.java
          matches:
          - private final IIncludeAdapter adapter = new TestIncludeAdapter();
          - private final SessionProcessor<ToolResult> processor = new SessionProcessor<>(adapter);
          - IncludeProcessor<ToolResult> includes = new IncludeProcessor<>(adapter);
          - SessionProcessor<String> requestProcessor = new SessionProcessor<>(adapter);
          - "private static final class TestIncludeAdapter implements IIncludeAdapter {"
        - path: xy/ai/conscious/harness/PathIncludeByteRangeTest.java
          matches:
          - private final SessionProcessor<String> processor = new SessionProcessor<>(null);
        - path: xy/ai/conscious/harness/PromptInputHandlerTest.java
          matches:
          - "var connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);"
        - path: xy/ai/conscious/harness/PromptValidationTest.java
          matches:
          - "return new OpenAIConnector(null, null, new SessionProcessor<>(null), null).createRequest(prompt, new IProgress() {"
        - path: xy/ai/conscious/harness/SessionFixture.java
          matches:
          - "public final class SessionFixture {"
        - path: xy/ai/conscious/harness/SessionProcessorPromptTest.java
          matches:
          - "new SessionProcessor<String>(null).process(input, enabled, null, (role, text) -> {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
        nodes:
        - id: nDzeL7|CHvgyO
          code: |
            import static org.junit.jupiter.api.Assertions.assertEquals;
            import static org.junit.jupiter.api.Assertions.assertNotEquals;
            import static org.junit.jupiter.api.Assertions.assertTrue;
            import java.io.IOException;
            import java.nio.file.Files;
            import java.nio.file.Path;
            import java.util.List;
            import org.junit.jupiter.api.Test;
            import org.junit.jupiter.api.io.TempDir;
            import com.fasterxml.jackson.databind.JsonNode;
            import xy.ai.conscious.api.IExecutor.IProgress;
            import xy.ai.conscious.connector.mcp.MCPClient;
            import xy.ai.conscious.core.ConfigManager;
            import xy.ai.conscious.core.SessionConfig;
            import xy.ai.conscious.harness.FrozenConfig;
            import xy.ai.conscious.harness.Prompt;
            import xy.ai.conscious.harness.PromptArguments;
            import xy.ai.conscious.harness.SessionProcessor;
            import xy.ai.conscious.harness.SessionRenderer;
            import xy.ai.conscious.harness.ToolCall;
            import xy.ai.conscious.harness.ToolResult;
            import xy.ai.conscious.model.Capabilities;
            import xy.ai.conscious.model.Model;
        - id: 614WhJ|4inR6F
          code: |
            import java.io.File;
            import xy.ai.conscious.api.ext.IFileCache;
        - id: OpenAICacheRestoreTest
          excert: "class OpenAICacheRestoreTest {"
          children:
          - id: OpenAICacheRestoreTest.u7uptd|kgrVRt
            code: |2
                @TempDir
                Path dir;
                private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);
                private final IProgress progress = new IProgress() {
                };
          - id: OpenAICacheRestoreTest.reusesSourceKeyForByteRangeWithoutChangingBranchIdentity
            code: |2
                @Test
                void reusesSourceKeyForByteRangeWithoutChangingBranchIdentity() throws IOException {
                  Path source = write("source.md", "\uFEFFshared\nnot included");
                  Path branch = dir.resolve("branch.md");
                  FrozenConfig config = config(100L);
                  Prompt original = prompt(source, "shared", true, false, config);
                  Prompt fork = prompt(branch, "\n[include](" + source + ":3-9)\n\nbranch text", true, false, config);
                  String forkId = fork.sessionId();
                  OpenAIRequest request = request(fork);
                  assertCacheKey(original.sessionId(), request);
                  assertNotEquals(original.sessionId(), forkId);
                  assertEquals(forkId, fork.sessionId());
                  assertEquals(branch.toString(), fork.arg.absoluteFilePath);
                  JsonNode items = request.request.node().path("input");
                  assertEquals(2, items.size());
                  assertEquals("shared", items.path(0).path("content").asText());
                  assertEquals("branch text", items.path(1).path("content").asText());
                }
          - id: OpenAICacheRestoreTest.fullFileIncludesRestoreTheFurthestSourceBeforeContent
            code: |2
                @Test
                void fullFileIncludesRestoreTheFurthestSourceBeforeContent() throws IOException {
                  Path source = write("source.md", "oldest text");
                  Path parent = write("parent.md", include(source) + "\n\nparent text");
                  FrozenConfig config = config(100L);
                  config.keys = "oaiapp_test";
                  Prompt branch = prompt(dir.resolve("branch.md"), include(parent), true, false, config);
                  OpenAIRequest request = request(branch);
                  assertCacheKey(prompt(source, "oldest text", true, false, config).sessionId(), request);
                  assertTrue(request.request.node().path("stream").asBoolean());
                  JsonNode items = request.request.node().path("input");
                  assertEquals(2, items.size());
                  assertEquals("oldest text", items.path(0).path("content").asText());
                  assertEquals("parent text", items.path(1).path("content").asText());
                }
          - id: OpenAICacheRestoreTest.lastLeadingSiblingWinsEvenOnTheSameLine
            code: |2
                @Test
                void lastLeadingSiblingWinsEvenOnTheSameLine() throws IOException {
                  Path empty = write("empty.md", "\n");
                  Path firstContent = write("first.md", "first content");
                  Path later = write("later.md", "later content");
                  FrozenConfig config = config(100L);
                  Prompt branch = prompt(dir.resolve("branch.md"), include(empty) + " " + include(firstContent) + " " + include(later), true, false, config);
                  OpenAIRequest request = request(branch);
                  assertCacheKey(prompt(firstContent, "first content", true, false, config).sessionId(), request);
                  assertEquals(2, request.request.node().path("input").size());
                }
          - id: OpenAICacheRestoreTest.restoredKeyUsesCurrentBatchAndConfiguration
            code: |2
                @Test
                void restoredKeyUsesCurrentBatchAndConfiguration() throws IOException {
                  Path source = write("source.md", "shared");
                  Path branch = dir.resolve("branch.md");
                  FrozenConfig initial = config(100L);
                  FrozenConfig changed = config(200L);
                  String originalKey = prompt(source, "shared", true, false, initial).sessionId();
                  String batchKey = prompt(source, "shared", true, true, initial).sessionId();
                  String changedKey = prompt(source, "shared", true, false, changed).sessionId();
                  assertNotEquals(originalKey, batchKey);
                  assertNotEquals(originalKey, changedKey);
                  assertCacheKey(batchKey, request(prompt(branch, include(source), true, true, initial)));
                  assertCacheKey(changedKey, request(prompt(branch, include(source), true, false, changed)));
                }
          - id: OpenAICacheRestoreTest.textBeforeIncludeKeepsTheBranchKey
            code: |2
                @Test
                void textBeforeIncludeKeepsTheBranchKey() throws IOException {
                  Path source = write("source.md", "included");
                  Prompt prompt = prompt(dir.resolve("branch.md"), "already started\n" + include(source), true, false, config(100L));
                  OpenAIRequest request = request(prompt);
                  assertCacheKey(prompt.sessionId(), request);
                  assertEquals("included", request.request.node().path("input").path(1).path("content").asText());
                }
          - id: OpenAICacheRestoreTest.reasoningItemBeforeIncludeKeepsTheBranchKey
            code: |2
                @Test
                void reasoningItemBeforeIncludeKeepsTheBranchKey() throws IOException {
                  Path source = write("source.md", "included");
                  String reasoning = SessionRenderer.reasoning(List.of("summary"), "{\"type\":\"reasoning\"}");
                  Prompt prompt = prompt(dir.resolve("branch.md"), reasoning + "\n" + include(source), true, false, config(100L));
                  OpenAIRequest request = request(prompt);
                  assertCacheKey(prompt.sessionId(), request);
                  assertEquals("reasoning", request.request.node().path("input").path(0).path("type").asText());
                }
          - id: OpenAICacheRestoreTest.toolCallBeforeIncludeKeepsTheBranchKey
            code: |2
                @Test
                void toolCallBeforeIncludeKeepsTheBranchKey() throws IOException {
                  String id = "call_example";
                  Path result = write("result.md", SessionRenderer.toolResult(new ToolResult(id, "result")));
                  String call = SessionRenderer.toolCall(new ToolCall(id, "example", null));
                  Prompt prompt = prompt(dir.resolve("branch.md"), call + "\n" + include(result), true, false, config(100L));
                  OpenAIRequest request = request(prompt);
                  assertCacheKey(prompt.sessionId(), request);
                  JsonNode items = request.request.node().path("input");
                  assertEquals("function_call", items.path(0).path("type").asText());
                  assertEquals("function_call_output", items.path(1).path("type").asText());
                }
          - id: OpenAICacheRestoreTest.converterOffLeavesIncludeAsTextAndKeepsTheBranchKey
            code: |2
                @Test
                void converterOffLeavesIncludeAsTextAndKeepsTheBranchKey() throws IOException {
                  String input = include(dir.resolve("missing.md"));
                  Prompt prompt = prompt(dir.resolve("branch.md"), input, false, false, config(100L));
                  OpenAIRequest request = request(prompt);
                  assertCacheKey(prompt.sessionId(), request);
                  assertEquals(input, request.request.node().path("input").path(0).path("content").asText());
                }
          - id: OpenAICacheRestoreTest.typedDirectoryIncludeDoesNotRestoreItsFilesAsSources
            code: |2
                @Test
                void typedDirectoryIncludeDoesNotRestoreItsFilesAsSources() throws IOException {
                  Path directory = Files.createDirectory(dir.resolve("snippets"));
                  Files.writeString(directory.resolve("snippet.md"), "snippet");
                  Prompt prompt = prompt(dir.resolve("branch.md"), "[include directory](" + directory + ")", true, false, config(100L));
                  OpenAIRequest request = request(prompt);
                  assertCacheKey(prompt.sessionId(), request);
                  assertEquals("snippet", request.request.node().path("input").path(0).path("content").asText());
                }
          - id: OpenAICacheRestoreTest.request
            code: |2
                private OpenAIRequest request(Prompt prompt) {
                  return connector.createRequest(prompt, progress);
                }
          - id: OpenAICacheRestoreTest.assertCacheKey
            code: |2
                private static void assertCacheKey(String expected, OpenAIRequest request) {
                  assertEquals(expected, request.request.node().path("prompt_cache_key").asText());
                  assertEquals(expected, request.cacheKey);
                }
          - id: OpenAICacheRestoreTest.prompt
            code: |2
                private Prompt prompt(Path path, String input, boolean converter, boolean batch, FrozenConfig config) {
                  PromptArguments args = new PromptArguments();
                  args.absoluteFilePath = path.toString();
                  args.project = dir;
                  args.processorEnabled = converter;
                  return new Prompt(List.of(input), batch, config, args);
                }
          - id: OpenAICacheRestoreTest.config
            code: |2
                private FrozenConfig config(long maxOutputTokens) throws IOException {
                  Files.writeString(dir.resolve("models-dev-cache.json"), "{}");
                  ConfigManager manager = new ConfigManager(new MCPClient(), new IFileCache() {

                    @Override
                    public File getFile(String fileName) {
                      return dir.resolve(fileName).toFile();
                    }
                  });
                  SessionConfig session = new SessionConfig();
                  manager.applyConfig(session);
                  session.setModel(new Model("gpt-test", new Capabilities().key(Model.KeyPattern.OpenAI)));
                  session.setMaxOutputTokens(maxOutputTokens);
                  return FrozenConfig.from(manager);
                }
          - id: OpenAICacheRestoreTest.write
            code: |2
                private Path write(String name, String content) throws IOException {
                  return Files.writeString(dir.resolve(name), content);
                }
          - id: OpenAICacheRestoreTest.include
            code: |2
                private static String include(Path path) {
                  return "[include](" + path + ")";
                }
```
/answer a47e-a7-a6 allow
ReasoningToken: 1009
Control Request:
```yaml
id: a47e-a8-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core
    pattern: public .* (setFreeText|setSystemPrompt|setInputEnabled|isInputEnabled|setInputMode|getFreeText)\(
    file_include_mask:
    - ConfigManager.java
    - SessionConfig.java
    intent: retrieve_context
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/SessionProcessorPromptTest.java
    regexp: .*
  reason: Check ConfigManager setters for system prompt/free text/input modes and an existing processor test for style
```
/answer a47e-a8-0 allow
Control Request:
```yaml
id: a47e-a9-a8
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/core
        matches:
        - path: ConfigManager.java
          nodes:
          - id: ConfigManager.setSystemPrompt
            matches:
            - "public void setSystemPrompt(String[] systemPrompt) {"
          - id: ConfigManager.setInputMode
            matches:
            - "public void setInputMode(InputMode mode, boolean enable) {"
          - id: ConfigManager.getFreeText
            matches:
            - "public String getFreeText() {"
          - id: ConfigManager.isInputEnabled
            matches:
            - "public boolean isInputEnabled(InputMode mode) {"
        - path: SessionConfig.java
          nodes:
          - id: SessionConfig.setSystemPrompt
            matches:
            - "public void setSystemPrompt(String[] systemPrompt) {"
          - id: SessionConfig.isInputEnabled
            matches:
            - "public boolean isInputEnabled(InputMode mode) {"
          - id: SessionConfig.setInputMode
            matches:
            - "public void setInputMode(InputMode mode, boolean enable) {"
          - id: SessionConfig.setFreeText
            matches:
            - "public void setFreeText(String freeText) {"
          - id: SessionConfig.getFreeText
            matches:
            - "public String getFreeText() {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/SessionProcessorPromptTest.java
        nodes:
        - id: BUE99p|MaMi3O
          code: |
            import static org.junit.jupiter.api.Assertions.assertEquals;

            import java.util.ArrayList;
            import java.util.List;
            import org.junit.jupiter.api.Test;
        - id: SessionProcessorPromptTest
          excert: "class SessionProcessorPromptTest {"
          children:
          - id: SessionProcessorPromptTest.process
            code: "\tprivate static List<String> process(String input, boolean enabled) {\n\t\tList<String> messages = new ArrayList<>();\n\t\tnew SessionProcessor<String>(null).process(input, enabled, null, (role, text) -> {\n\t\t\tmessages.add(text);\n\t\t\treturn text;\n\t\t});\n\t\treturn messages;\n\t}\n"
          - id: SessionProcessorPromptTest.enabledProcessorRemovesThePromptLine
            code: "\t@Test\n\tvoid enabledProcessorRemovesThePromptLine() {\n\t\tassertEquals(List.of(\"Hello\"), process(\"Hello\\n/prompt\", true));\n\t}\n"
          - id: SessionProcessorPromptTest.promptLineAloneLeavesNoMessage
            code: "\t@Test\n\tvoid promptLineAloneLeavesNoMessage() {\n\t\tassertEquals(List.of(), process(\"/prompt\", true));\n\t}\n"
          - id: SessionProcessorPromptTest.disabledProcessorLeavesTheTextUntouched
            code: "\t@Test\n\tvoid disabledProcessorLeavesTheTextUntouched() {\n\t\tassertEquals(List.of(\"Hello\\n/prompt\"), process(\"Hello\\n/prompt\", false));\n\t}\n"
```
/answer a47e-a9-a8 allow
Text:
 Ich schreibe jetzt die Tests: korrigiert wird der bestehende, dazu kommen vier neue Testklassen.
ReasoningToken: 2160
Control Request:
```yaml
id: a47e-aa-0
tool: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAICacheRestoreTest.java
    id: OpenAICacheRestoreTest.converterOffLeavesIncludeAsTextAndKeepsTheBranchKey
    source: |2
        @Test
        void converterOffExpandsIncludeAndKeepsTheBranchKey() throws IOException {
          Path source = write("source.md", "included");
          Prompt prompt = prompt(dir.resolve("branch.md"), "before\n" + include(source) + "\nafter", false, false, config(100L));
          OpenAIRequest request = request(prompt);
          assertCacheKey(prompt.sessionId(), request);
          JsonNode items = request.request.node().path("input");
          assertEquals(1, items.size());
          assertEquals("before\nincluded\nafter", items.path(0).path("content").asText());
        }

        @Test
        void converterOffAbortsOnMissingInclude() throws IOException {
          Prompt prompt = prompt(dir.resolve("branch.md"), include(dir.resolve("missing.md")), false, false, config(100L));
          assertThrows(IllegalStateException.class, () -> request(prompt));
        }
    addImport:
    - import static org.junit.jupiter.api.Assertions.assertThrows;
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/IncludeResolverTest.java
    source: |
      package xy.ai.conscious.harness;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertFalse;
      import static org.junit.jupiter.api.Assertions.assertSame;
      import static org.junit.jupiter.api.Assertions.assertThrows;
      import static org.junit.jupiter.api.Assertions.assertTrue;
      import java.io.IOException;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;
      import xy.ai.conscious.core.IEditorInterface;

      class IncludeResolverTest {

        @TempDir
        Path dir;
        private final IncludeResolver resolver = new IncludeResolver(null);

        @Test
        void textWithoutIncludeIsReturnedUnchanged() {
          String text = "- one\n- two\n";
          assertSame(text, resolver.resolve(text));
          assertEquals(null, resolver.resolve(null));
        }

        @Test
        void tagInsideALineIsNotAnInclude() {
          String text = "see [include](missing.md) here\n- [include](missing.md)";
          assertFalse(resolver.hasInclude(text));
          assertSame(text, resolver.resolve(text));
        }

        @Test
        void expandsIncludeOnItsOwnLineBetweenText() throws IOException {
          Path source = write("source.md", "included");
          assertEquals("before\nincluded\nafter", resolver.resolve("before\n" + include(source) + "\nafter"));
        }

        @Test
        void expandsNestedIncludesRecursively() throws IOException {
          Path leaf = write("leaf.md", "leaf");
          Path middle = write("middle.md", "middle\n" + include(leaf));
          assertEquals("middle\nleaf", resolver.resolve(include(middle)));
        }

        @Test
        void sessionMarkersInIncludedTextStayPlain() throws IOException {
          Path source = write("source.md", IEditorInterface.AGENT + "\nanswer");
          assertEquals(IEditorInterface.AGENT + "\nanswer", resolver.resolve(include(source)));
        }

        @Test
        void includeCycleAborts() throws IOException {
          Path a = dir.resolve("a.md");
          Path b = dir.resolve("b.md");
          Files.writeString(a, include(b));
          Files.writeString(b, include(a));
          assertThrows(IncludeCycleException.class, () -> resolver.resolve(include(a)));
        }

        @Test
        void missingTargetAborts() {
          assertThrows(IllegalStateException.class, () -> resolver.resolve(include(dir.resolve("missing.md"))));
        }

        @Test
        void detectsIncludeLines() {
          assertTrue(resolver.hasInclude("text\n  [include](x.md)  "));
          assertFalse(resolver.hasInclude(null));
        }

        private Path write(String name, String content) throws IOException {
          return Files.writeString(dir.resolve(name), content);
        }

        private static String include(Path path) {
          return "[include](" + path + ")";
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/SystemPromptRendererTest.java
    source: |
      package xy.ai.conscious.harness;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertNull;
      import static org.junit.jupiter.api.Assertions.assertThrows;
      import java.io.IOException;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;

      class SystemPromptRendererTest {

        @TempDir
        Path dir;
        private final SystemPromptRenderer renderer = new SystemPromptRenderer(new IncludeResolver(null));

        @Test
        void bulletsEveryEntry() {
          assertEquals("- a\n- b\n", renderer.render(List.of("a", "b"), null));
        }

        @Test
        void disabledPromptRendersNull() {
          assertNull(renderer.render(null, "free"));
        }

        @Test
        void emptyEntriesRenderEmpty() {
          assertEquals("", renderer.render(List.of(), "  "));
        }

        @Test
        void includeEntryIsExpandedWithoutBullet() throws IOException {
          Path source = write("source.md", "included\nsecond line");
          assertEquals("- a\nincluded\nsecond line\n- b\n", renderer.render(List.of("a", include(source), "b"), null));
        }

        @Test
        void entryWithInlineTagStaysBulleted() {
          assertEquals("- see [include](x.md)\n", renderer.render(List.of("see [include](x.md)"), null));
        }

        @Test
        void freeTextIsAppendedAfterBlankLineWithoutPrefix() {
          assertEquals("- a\n\nfree\n- own bullet\n", renderer.render(List.of("a"), "free\n- own bullet"));
        }

        @Test
        void freeTextIncludesAreExpanded() throws IOException {
          Path source = write("source.md", "included");
          assertEquals("- a\n\nintro\nincluded\noutro\n", renderer.render(List.of("a"), "intro\n" + include(source) + "\noutro"));
        }

        @Test
        void missingIncludeAborts() {
          assertThrows(IllegalStateException.class, () -> renderer.render(List.of(include(dir.resolve("missing.md"))), null));
          assertThrows(IllegalStateException.class, () -> renderer.render(List.of("a"), include(dir.resolve("missing.md"))));
        }

        private Path write(String name, String content) throws IOException {
          return Files.writeString(dir.resolve(name), content);
        }

        private static String include(Path path) {
          return "[include](" + path + ")";
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/FrozenConfigSystemPromptTest.java
    source: |
      package xy.ai.conscious.harness;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertFalse;
      import static org.junit.jupiter.api.Assertions.assertNotEquals;
      import static org.junit.jupiter.api.Assertions.assertNull;
      import static org.junit.jupiter.api.Assertions.assertTrue;
      import java.io.File;
      import java.io.IOException;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;
      import xy.ai.conscious.api.ext.IFileCache;
      import xy.ai.conscious.connector.mcp.MCPClient;
      import xy.ai.conscious.core.ConfigManager;
      import xy.ai.conscious.core.InputMode;
      import xy.ai.conscious.core.SessionConfig;
      import xy.ai.conscious.model.Capabilities;
      import xy.ai.conscious.model.Model;

      class FrozenConfigSystemPromptTest {

        @TempDir
        Path dir;

        @Test
        void keepsEntriesAndFreeTextRawAndSeparate() throws IOException {
          FrozenConfig config = frozen(new String[] { "a", "# disabled", "[include](x.md)" }, "free", true);
          assertEquals(List.of("a", "[include](x.md)"), config.systemPrompt);
          assertEquals("free", config.systemFreeText);
          assertEquals("a\n[include](x.md)\n\nfree", config.rawSystemPrompt());
          assertTrue(config.hasSystemPrompt());
        }

        @Test
        void blankFreeTextIsDropped() throws IOException {
          FrozenConfig config = frozen(new String[] { "a" }, "  ", true);
          assertNull(config.systemFreeText);
          assertEquals("a", config.rawSystemPrompt());
        }

        @Test
        void disabledInputHasNoSystemPrompt() throws IOException {
          FrozenConfig config = frozen(new String[] { "a" }, "free", false);
          assertNull(config.systemPrompt);
          assertNull(config.systemFreeText);
          assertNull(config.rawSystemPrompt());
          assertFalse(config.hasSystemPrompt());
        }

        @Test
        void emptyPromptIsNotASystemPrompt() throws IOException {
          assertFalse(frozen(new String[] { "# only comment" }, null, true).hasSystemPrompt());
          assertFalse(frozen(new String[0], "", true).hasSystemPrompt());
          assertTrue(frozen(new String[0], "free", true).hasSystemPrompt());
        }

        @Test
        void hashCoversEntriesAndFreeText() throws IOException {
          String base = frozen(new String[] { "a" }, "free", true).getHash();
          assertEquals(base, frozen(new String[] { "a" }, "free", true).getHash());
          assertNotEquals(base, frozen(new String[] { "b" }, "free", true).getHash());
          assertNotEquals(base, frozen(new String[] { "a" }, "other", true).getHash());
        }

        private FrozenConfig frozen(String[] entries, String freeText, boolean enabled) throws IOException {
          Files.writeString(dir.resolve("models-dev-cache.json"), "{}");
          ConfigManager manager = new ConfigManager(new MCPClient(), new IFileCache() {

            @Override
            public File getFile(String fileName) {
              return dir.resolve(fileName).toFile();
            }
          });
          SessionConfig session = new SessionConfig();
          session.setModel(new Model("gpt-test", new Capabilities().key(Model.KeyPattern.OpenAI)));
          session.setSystemPrompt(entries);
          session.setFreeText(freeText);
          session.setInputMode(InputMode.SystemPrompt, enabled);
          manager.applyConfig(session);
          return FrozenConfig.from(manager);
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/SessionProcessorIncludeTest.java
    source: |
      package xy.ai.conscious.harness;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertThrows;
      import java.io.IOException;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import java.util.ArrayList;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;
      import xy.ai.conscious.core.IEditorInterface;

      class SessionProcessorIncludeTest {

        @TempDir
        Path dir;
        private final SessionProcessor<String> processor = new SessionProcessor<>(null);

        @Test
        void disabledProcessorExpandsIncludesIntoOneMessage() throws IOException {
          Path source = write("source.md", "included");
          assertEquals(List.of("before\nincluded\nafter"), run("before\n" + include(source) + "\nafter", false));
        }

        @Test
        void disabledProcessorExpandsIncludesOfAllInputs() throws IOException {
          Path source = write("source.md", "included");
          List<String> messages = new ArrayList<>();
          processor.process(List.of("first", include(source)), false, callbacks(messages));
          assertEquals(List.of("first\nincluded"), messages);
        }

        @Test
        void disabledProcessorKeepsSessionMarkersOfIncludedTextPlain() throws IOException {
          Path source = write("source.md", IEditorInterface.AGENT + "\nanswer");
          assertEquals(List.of(IEditorInterface.AGENT + "\nanswer"), run(include(source), false));
        }

        @Test
        void disabledProcessorAbortsOnMissingInclude() {
          assertThrows(IllegalStateException.class, () -> run(include(dir.resolve("missing.md")), false));
        }

        @Test
        void disabledProcessorWithoutIncludeKeepsTextUntouched() {
          assertEquals(List.of("a\n\n b "), run("a\n\n b ", false));
        }

        private List<String> run(String input, boolean enabled) {
          List<String> messages = new ArrayList<>();
          processor.process(input, enabled, null, callbacks(messages));
          return messages;
        }

        private static SessionCallbacks<String> callbacks(List<String> messages) {
          return (role, text) -> {
            messages.add(text);
            return text;
          };
        }

        private Path write(String name, String content) throws IOException {
          return Files.writeString(dir.resolve(name), content);
        }

        private static String include(Path path) {
          return "[include](" + path + ")";
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/connector/openai/OpenAISystemPromptTest.java
    source: |
      package xy.ai.conscious.connector.openai;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertThrows;
      import static org.junit.jupiter.api.Assertions.assertTrue;
      import java.io.File;
      import java.io.IOException;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import org.junit.jupiter.api.io.TempDir;
      import xy.ai.conscious.api.IExecutor.IProgress;
      import xy.ai.conscious.api.ext.IFileCache;
      import xy.ai.conscious.connector.mcp.MCPClient;
      import xy.ai.conscious.core.ConfigManager;
      import xy.ai.conscious.core.SessionConfig;
      import xy.ai.conscious.harness.FrozenConfig;
      import xy.ai.conscious.harness.Prompt;
      import xy.ai.conscious.harness.PromptArguments;
      import xy.ai.conscious.harness.SessionProcessor;
      import xy.ai.conscious.model.Capabilities;
      import xy.ai.conscious.model.Model;

      class OpenAISystemPromptTest {

        @TempDir
        Path dir;
        private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);
        private final IProgress progress = new IProgress() {
        };

        @Test
        void instructionsExpandIncludesInEntriesAndFreeText() throws IOException {
          Path entry = write("entry.md", "entry text");
          Path free = write("free.md", "free text");
          FrozenConfig config = config(new String[] { "be brief", include(entry) }, "- own\n" + include(free));
          assertEquals("- be brief\nentry text\n\n- own\nfree text\n", instructions(request(config)));
        }

        @Test
        void instructionsWithoutIncludeKeepTheBulletFormat() throws IOException {
          assertEquals("- a\n- b\n", instructions(request(config(new String[] { "a", "b" }, null))));
        }

        @Test
        void changedIncludeContentKeepsTheSessionIdentity() throws IOException {
          Path source = write("source.md", "first");
          FrozenConfig config = config(new String[] { include(source) }, null);
          Prompt prompt = prompt(config);
          OpenAIRequest before = connector.createRequest(prompt, progress);
          write("source.md", "second");
          OpenAIRequest after = connector.createRequest(prompt, progress);
          assertEquals("first\n", instructions(before));
          assertEquals("second\n", instructions(after));
          assertEquals(before.cacheKey, after.cacheKey);
          assertTrue(before.cacheKey.equals(prompt.sessionId()));
        }

        @Test
        void missingIncludeAbortsTheRequest() throws IOException {
          FrozenConfig config = config(new String[] { include(dir.resolve("missing.md")) }, null);
          assertThrows(IllegalStateException.class, () -> request(config));
        }

        private OpenAIRequest request(FrozenConfig config) {
          return connector.createRequest(prompt(config), progress);
        }

        private static String instructions(OpenAIRequest request) {
          return request.request.node().path("instructions").asText();
        }

        private Prompt prompt(FrozenConfig config) {
          PromptArguments args = new PromptArguments();
          args.absoluteFilePath = dir.resolve("branch.md").toString();
          args.project = dir;
          return new Prompt(List.of("input"), false, config, args);
        }

        private FrozenConfig config(String[] entries, String freeText) throws IOException {
          write("models-dev-cache.json", "{}");
          ConfigManager manager = new ConfigManager(new MCPClient(), new IFileCache() {

            @Override
            public File getFile(String fileName) {
              return dir.resolve(fileName).toFile();
            }
          });
          SessionConfig session = new SessionConfig();
          session.setModel(new Model("gpt-test", new Capabilities().key(Model.KeyPattern.OpenAI)));
          session.setSystemPrompt(entries);
          session.setFreeText(freeText);
          manager.applyConfig(session);
          return FrozenConfig.from(manager);
        }

        private Path write(String name, String content) throws IOException {
          return Files.writeString(dir.resolve(name), content);
        }

        private static String include(Path path) {
          return "[include](" + path + ")";
        }
      }
  reason: "Fix the obsolete converter-off test and add tests for IncludeResolver, SystemPromptRenderer, FrozenConfig system prompt, SessionProcessor selection includes and the OpenAI system prompt"
```
/answer a47e-aa-0 allow
Control Request:
```yaml
id: a47e-ab-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Run the connector tests including the new and corrected ones
```
/answer a47e-ab-0 allow
Control Request:
```yaml
id: a47e-ac-ab
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 169 tests passed
```
/answer a47e-ac-ab allow
Result Stats: id=f5c97a19-0901-4db8-886c-e2c0cb31ba38, total: 217229, in: 82, out: 62640, read: 3731985, write: 154507, start: 1798281637995, end: 1798281646144, time: 8096, total: 577287, control: 53, recv: 223
Der Test ist korrigiert, die neuen Tests sind geschrieben, und alle 169 Connector-Tests laufen durch.

## Korrigierter Test
In `OpenAICacheRestoreTest` heißt `converterOffLeavesIncludeAsTextAndKeepsTheBranchKey` jetzt `converterOffExpandsIncludeAndKeepsTheBranchKey`. Er prüft, dass der Include bei ausgeschaltetem Converter expandiert wird und eine einzige Message `before\nincluded\nafter` entsteht. Der Cache-Key bleibt der Branch-Key. Neu ist `converterOffAbortsOnMissingInclude`: Ein fehlender Pfad wirft eine `IllegalStateException`.

## Neue Tests
- **`IncludeResolverTest`** (8 Tests):
  - Text ohne Include kommt unverändert zurück.
  - Ein Tag mitten in der Zeile oder mit `- `-Präfix ist kein Include.
  - Ein Include wird zwischen Text expandiert.
  - Verschachtelte Includes werden rekursiv aufgelöst.
  - Rollen-Marker im inkludierten Text bleiben Klartext.
  - Ein Zyklus wirft eine `IncludeCycleException`.
  - Ein fehlendes Ziel bricht ab.
- **`SystemPromptRendererTest`** (8 Tests):
  - Listeneinträge bekommen `- `, Include-Einträge werden ohne Präfix expandiert.
  - Der Freitext hat keinen Präfix und steht hinter einer Leerzeile. Includes darin werden expandiert.
  - `null` bei deaktiviertem Input, leere Liste bei leerem Inhalt.
  - Fehlende Includes in Liste und Freitext brechen ab.
- **`FrozenConfigSystemPromptTest`** (5 Tests):
  - Einträge und Freitext bleiben roh und getrennt, `#`-Einträge werden gefiltert.
  - `rawSystemPrompt()` und `hasSystemPrompt()` liefern die erwarteten Werte.
  - Bei deaktiviertem Input ist alles `null`.
  - Der Hash deckt Einträge und Freitext ab.
- **`SessionProcessorIncludeTest`** (5 Tests):
  - Der Selection-Zweig liefert eine einzige Message und expandiert Includes in beiden `process`-Überladungen.
  - Rollen-Marker bleiben Klartext.
  - Ein fehlender Include bricht ab.
  - Text ohne Include bleibt unverändert.
- **`OpenAISystemPromptTest`** (4 Tests):
  - `instructions` enthalten expandierte Includes aus Liste und Freitext.
  - Ohne Include bleibt das Bullet-Format.
  - Ändert sich der Dateiinhalt, ändert sich `instructions`, während Cache-Key und `sessionId` gleich bleiben.
  - Ein fehlender Include bricht den Request ab.

Nicht abgedeckt sind die Connectors für Claude, DeepSeek und Gemini sowie der Claude-Code-Pfad (`CCSession.start`, `buildBaseCommand`). Sie nutzen denselben `renderSystemPrompt`-Aufruf. Der Claude-Code-Prozessstart lässt sich ohne laufende CLI nicht sinnvoll testen. Wenn du für einen davon einen Test willst, sag Bescheid.
