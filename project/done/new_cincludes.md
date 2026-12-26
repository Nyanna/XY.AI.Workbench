Ich benötige zwei neue Include Commands analog zu `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java`.

1. "[indlude editor]()"
	- Gibt Metainformationen und den Inhalt der im aktive Editor geöffneten Datei aus 
	- Der Dateiinhalt wird in einem Mardown Script Block ausgegben "```" ohne Vorangestellte Zeilennummer
	- Metainforamtionen vor dem Script Block:
		- Absoluter Dateiname
		- Dateigröße, Anzahl Zeilen
2. "[include cursor](500)"
	- Der Tag inkludiert Formatierte Informationen und Inhalt zur aktuellen Cursorposition oder Selektion im aktuell geöffneten Editor
	- Kann einen optionalen Parameter für die Kontextlänge verarbeiten ("500")
		- Ist der Parameter angegeben werden Prefix/Postfix Blöcke erzeugt sonst nicht
		- Der wert gibt die größe des Blocks an also 500 sind jeweile 500 Zeichen Prefix und Postfix
	- Gib drei blöcke aus:
		1. einen optional Prefix Kontext-Block der Dateinhalt vor der Cursorposition oder Selektion ausgibt(wenn Parameter für die Kontextlänge angeben; maximal bis zum Dateinangan)
			- Zusätzliche Metainformation: Zeilennummer des Beginn und Zeichenoffset der Datei des ersten Prefix Zeichens
		2. immer einen Block für die aktuelle Cursorposition (aktuelle Zeile komplett) oder alternativ Selektion (Alle Zeilen der Selektion mit vorangestellert Zeilennummer "234: Inhalt der Zeile")
			- Gibt es eine Selektion werden die Selektierten Zeilen ausgegeben, gibt es keine die aktuelle Cursorzeile
			- Als zusätzlich Metainforationen:
				- keine Selektion: Zeilennummer und Character Offset des Cursors und die Absolute Cursopossition im Dokument
				- wenn Selektion: Zeilennummer und Character Offset der ersten Zeile der Selektion, Zeilennummer und Character Offset der letzten Zeile der Selektion; zusätzlich Character Offsets von Beginn und Ende der Selektion ind er ganzen Datei
		3. einen optional Postfix Kontext-Block der Dateinhalt nach der Cursorposition oder Selektion ausgibt(wenn Parameter für die Kontextlänge angeben; maximal bis zum Dateiende)
			- Zusätzliche Metainformation: Zeilennummer des Endes und Zeichenoffset der Datei des letzten Postfix Zeichens
	- Dateiauszüge stehen als Markdown Scriptblock "```"; Jeder Zeile steht die Zeilennummer vorran "523: Inhalt der Zeile"
	- Alle Drei Blücke geben vor dem Beginn des Script-Blocks Metainforamationen an:
		- Absoluter Dateiname der Datei
	
Für beide gilt:
- Bei includes werden vom Processor zu den Connector typischen User Messages verarbeitet, nicht zu Tool Results

[include](/home/user/xyan/xy.ai.workbench/project/index.md)
SystemInit:  id=e07ec6a7-fa94-4ff7-992c-8121fec63c93, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich sehe mir zuerst die bestehende `FileIncludeCommand` und ihr Umfeld an.
ReasoningToken: 31
Control Request:
```yaml
id: a47e-3-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    pattern: FileIncludeCommand
    file_include_mask:
    - '*.java'
    - '*.xml'
    - '*.MF'
    - '*.properties'
    intent: survey
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include
    pattern: class |interface
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 50
  reason: Bestehende FileIncludeCommand und Umfeld (Include-Commands) lesen
```
/answer a47e-3-0 allow
Control Request:
```yaml
id: a47e-4-3
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        matches:
        - path: xy/ai/conscious/commands/include/FileIncludeCommand.java
          matches:
          - "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          - "public FileIncludeCommand(IIncludeAdapter adapter) {"
        - path: xy/ai/conscious/commands/include/IncludeCommandRegistry.java
          matches:
          - register(new FileIncludeCommand<>(adapter));
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include
        matches:
        - path: AdapterIncludeCommand.java
          matches:
          - "abstract class AdapterIncludeCommand<M> implements IIncludeCommand<M> {"
        - path: ContextPromptIncludeCommand.java
          matches:
          - "public class ContextPromptIncludeCommand<M> extends AdapterIncludeCommand<M> {"
        - path: DirectoryIncludeCommand.java
          matches:
          - "public class DirectoryIncludeCommand<M> extends AdapterIncludeCommand<M> {"
        - path: FileIncludeCommand.java
          matches:
          - "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
        - path: FilesIncludeCommand.java
          matches:
          - "public class FilesIncludeCommand<M> extends AdapterIncludeCommand<M> {"
        - path: IIncludeCommand.java
          matches:
          - "public interface IIncludeCommand<M> {"
        - path: IncludeArgs.java
          matches:
          - "class IncludeArgs {"
        - path: IncludeCommandRegistry.java
          matches:
          - "public class IncludeCommandRegistry<M> {"
        - path: PathIncludeCommand.java
          matches:
          - "public class PathIncludeCommand<M> implements IIncludeCommand<M> {"
        - path: SearchIncludeCommand.java
          matches:
          - "public class SearchIncludeCommand<M> extends AdapterIncludeCommand<M> {"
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
/answer a47e-4-3 allow
Control Request:
```yaml
id: a47e-5-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IIncludeCommand.java
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeArgs.java
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
  reason: "Quelltext der Include-Command-Basisklassen, Registry und eines Beispiels lesen"
```
/answer a47e-5-0 allow
Control Request:
```yaml
id: a47e-6-5
result:
  structuredContent:
    read:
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
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java instead."
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java
        nodes:
        - id: 3W0OqZ|mFQt5M
          excert: import xy.ai.conscious.harness.IIncludeAdapter;
        - id: AdapterIncludeCommand
          excert: "abstract class AdapterIncludeCommand<M> implements IIncludeCommand<M> {"
          children:
          - id: AdapterIncludeCommand.8yP4Gh|zAFazV
            excert: private final IIncludeAdapter adapter;
          - id: AdapterIncludeCommand.AdapterIncludeCommand
            excert: protected AdapterIncludeCommand(IIncludeAdapter adapter)
          - id: AdapterIncludeCommand.requireAdapter
            excert: protected IIncludeAdapter requireAdapter()
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java instead."
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IIncludeCommand.java
        nodes:
        - id: Gwqkgi|WgGku6
          excert: import java.nio.file.Path;
        - id: IIncludeCommand
          excert: "public interface IIncludeCommand<M> {"
          children:
          - id: IIncludeCommand.kind
            excert: abstract String kind()
            docstring: "Kind in {@code [include kind](arg)}; {@code null} for the kind-less path includ…"
          - id: IIncludeCommand.execute
            excert: "abstract void execute(String arg, List<Path> chain, SessionCallbacks<M> call, L…"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IIncludeCommand.java instead."
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
        nodes:
        - id: pWkEcb|UEKlsM
          excert: import java.nio.file.Path;
        - id: IncludeCommandRegistry
          excert: "public class IncludeCommandRegistry<M> {"
          children:
          - id: IncludeCommandRegistry.PUkHFX|YeJZ6z
            excert: "private final Map<String, IIncludeCommand<M>> commands = new HashMap<>();"
          - id: IncludeCommandRegistry.IncludeCommandRegistry
            excert: public IncludeCommandRegistry(IIncludeAdapter adapter)
          - id: IncludeCommandRegistry.register
            excert: public final void register(IIncludeCommand<M> command)
          - id: IncludeCommandRegistry.kinds
            excert: public Set<String> kinds()
            docstring: "Registered kinds in alphabetical order, without the kind-less path command."
          - id: IncludeCommandRegistry.execute
            excert: "public void execute(String kind, String arg, List<Path> chain, SessionCallbacks…"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java instead."
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeArgs.java
        nodes:
        - id: uUL6Qs|J3MY6H
          excert: import java.util.regex.Matcher;
        - id: IncludeArgs
          excert: "class IncludeArgs {"
          children:
          - id: IncludeArgs.path
            excert: static String path(String arg)
            docstring: "Removes surrounding whitespace and a leading and trailing backtick, e.g. {@code…"
          - id: IncludeArgs.4siUXh|05Rcpk
            excert: "private static final Pattern BYTE_RANGE = Pattern.compile(\"(.*):(-?[0-9]+)-(-?[…"
          - id: IncludeArgs.FileTarget
            excert: "record FileTarget(String path, ByteRange range) {"
          - id: IncludeArgs.ByteRange
            excert: "record ByteRange(long start, int length) {"
          - id: IncludeArgs.fileTarget
            excert: static FileTarget fileTarget(String arg)
            docstring: "Parses {@code path[:start-end]} with a zero-based, end-exclusive byte range."
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeArgs.java instead."
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
        nodes:
        - id: Gwqkgi|ZNTkV4
          excert: import java.nio.file.Path;
        - id: ContextPromptIncludeCommand
          excert: "public class ContextPromptIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: ContextPromptIncludeCommand.ContextPromptIncludeCommand
            excert: public ContextPromptIncludeCommand(IIncludeAdapter adapter)
          - id: ContextPromptIncludeCommand.kind
            excert: public String kind()
          - id: ContextPromptIncludeCommand.execute
            excert: "public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, Lis…"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java instead."
```
/answer a47e-6-5 allow
Control Request:
```yaml
id: a47e-7-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
    ids:
    - g88odJ|vjpE2Y
    - FileIncludeCommand
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java
    ids:
    - AdapterIncludeCommand
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IIncludeCommand.java
    ids:
    - IIncludeCommand
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
    ids:
    - IncludeCommandRegistry
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
    ids:
    - ContextPromptIncludeCommand
  reason: Vollständigen Quelltext der Klassen per Node-ID lesen
```
/answer a47e-7-0 allow
Control Request:
```yaml
id: a47e-8-7
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
        nodes:
        - id: g88odJ|vjpE2Y
          type: ImportGroup
          code: |
            import java.nio.file.Path;
            import java.util.List;
            import xy.ai.conscious.harness.IIncludeAdapter;
            import xy.ai.conscious.harness.ISessionIncludeProcessor;
            import xy.ai.conscious.harness.SessionCallbacks;
            import xy.ai.conscious.harness.ToolResult;
        - id: FileIncludeCommand
          type: ClassOrInterfaceDeclaration
          excert: "public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: FileIncludeCommand.FileIncludeCommand
            type: ConstructorDeclaration
            code: |2
                public FileIncludeCommand(IIncludeAdapter adapter) {
                  super(adapter);
                }
          - id: FileIncludeCommand.kind
            type: MethodDeclaration
            code: |2
                @Override
                public String kind() {
                  return "file";
                }
          - id: FileIncludeCommand.execute
            type: MethodDeclaration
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
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java
        nodes:
        - id: AdapterIncludeCommand
          type: ClassOrInterfaceDeclaration
          excert: "abstract class AdapterIncludeCommand<M> implements IIncludeCommand<M> {"
          children:
          - id: AdapterIncludeCommand.8yP4Gh|zAFazV
            type: StatementGroup
            code: |2
                private final IIncludeAdapter adapter;
          - id: AdapterIncludeCommand.AdapterIncludeCommand
            type: ConstructorDeclaration
            code: |2
                protected AdapterIncludeCommand(IIncludeAdapter adapter) {
                  this.adapter = adapter;
                }
          - id: AdapterIncludeCommand.requireAdapter
            type: MethodDeclaration
            code: |2
                protected IIncludeAdapter requireAdapter() {
                  if (adapter == null)
                    throw new IllegalStateException("No IIncludeAdapter configured for this SessionProcessor");
                  return adapter;
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IIncludeCommand.java
        nodes:
        - id: IIncludeCommand
          type: ClassOrInterfaceDeclaration
          excert: "public interface IIncludeCommand<M> {"
          children:
          - id: IIncludeCommand.kind
            type: MethodDeclaration
            code: |2
                String kind();
          - id: IIncludeCommand.execute
            type: MethodDeclaration
            code: |2
                void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv);
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
        nodes:
        - id: IncludeCommandRegistry
          type: ClassOrInterfaceDeclaration
          excert: "public class IncludeCommandRegistry<M> {"
          children:
          - id: IncludeCommandRegistry.PUkHFX|YeJZ6z
            type: StatementGroup
            code: |2
                private final Map<String, IIncludeCommand<M>> commands = new HashMap<>();
          - id: IncludeCommandRegistry.IncludeCommandRegistry
            type: ConstructorDeclaration
            code: |2
                public IncludeCommandRegistry(IIncludeAdapter adapter) {
                  PathIncludeCommand<M> path = new PathIncludeCommand<>();
                  register(path);
                  register(new DirectoryIncludeCommand<>(adapter, path));
                  register(new ContextPromptIncludeCommand<>(adapter));
                  register(new FilesIncludeCommand<>(adapter));
                  register(new FileIncludeCommand<>(adapter));
                  register(new SearchIncludeCommand<>(adapter));
                }
          - id: IncludeCommandRegistry.register
            type: MethodDeclaration
            code: |2
                public final void register(IIncludeCommand<M> command) {
                  commands.put(command.kind(), command);
                }
          - id: IncludeCommandRegistry.kinds
            type: MethodDeclaration
            code: |2
                public Set<String> kinds() {
                  Set<String> kinds = new TreeSet<>();
                  for (String kind : commands.keySet()) if (kind != null)
                    kinds.add(kind);
                  return kinds;
                }
          - id: IncludeCommandRegistry.execute
            type: MethodDeclaration
            code: |2
                public void execute(String kind, String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  IIncludeCommand<M> command = commands.get(kind);
                  if (command == null)
                    throw new IllegalStateException("Unknown include kind: " + kind);
                  command.execute(arg, chain, call, out, recursiv);
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
        nodes:
        - id: ContextPromptIncludeCommand
          type: ClassOrInterfaceDeclaration
          excert: "public class ContextPromptIncludeCommand<M> extends AdapterIncludeCommand<M> {"
          children:
          - id: ContextPromptIncludeCommand.ContextPromptIncludeCommand
            type: ConstructorDeclaration
            code: |2
                public ContextPromptIncludeCommand(IIncludeAdapter adapter) {
                  super(adapter);
                }
          - id: ContextPromptIncludeCommand.kind
            type: MethodDeclaration
            code: |2
                @Override
                public String kind() {
                  return "contextprompt";
                }
          - id: ContextPromptIncludeCommand.execute
            type: MethodDeclaration
            code: |2
                @Override
                public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
                  String text = requireAdapter().contextPrompt(arg);
                  if (text != null && !text.isBlank())
                    out.add(call.message(Role.User, text.strip()));
                }
```
/answer a47e-8-7 allow
ReasoningToken: 28
Control Request:
```yaml
id: a47e-9-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: IIncludeAdapter
    file_include_mask:
    - '*.java'
    dir_exclude_mask:
    - build
    - bin
    - target
    - .git
    intent: survey
    limit: 50
  reason: Adapter-Interface und Implementierungen finden
```
/answer a47e-9-0 allow
Control Request:
```yaml
id: a47e-a-9
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/commands/include/AdapterIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - private final IIncludeAdapter adapter;
          - "protected AdapterIncludeCommand(IIncludeAdapter adapter) {"
          - "protected IIncludeAdapter requireAdapter() {"
          - throw new IllegalStateException("No IIncludeAdapter configured for this SessionProcessor");
        - path: connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public ContextPromptIncludeCommand(IIncludeAdapter adapter) {"
        - path: connector/src/xy/ai/conscious/commands/include/DirectoryIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public DirectoryIncludeCommand(IIncludeAdapter adapter, PathIncludeCommand<M> pathCommand) {"
          - "for (IIncludeAdapter.Entry entry : requireAdapter().selectedDirectories()) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
        - path: connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public FileIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter adapter = requireAdapter();
        - path: connector/src/xy/ai/conscious/commands/include/FilesIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public FilesIncludeCommand(IIncludeAdapter adapter) {"
          - "for (IIncludeAdapter.Entry entry : requireAdapter().files(IncludeArgs.path(arg))) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
        - path: connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public IncludeCommandRegistry(IIncludeAdapter adapter) {"
        - path: connector/src/xy/ai/conscious/commands/include/SearchIncludeCommand.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public SearchIncludeCommand(IIncludeAdapter adapter) {"
          - IIncludeAdapter a = requireAdapter();
          - "for (IIncludeAdapter.Entry entry : a.searchFiles()) out.add(call.toolResult(new ToolResult(entry.id, entry.content)));"
          - List<IIncludeAdapter.Match> matches = a.searchMatches();
          - "private String renderMatches(List<IIncludeAdapter.Match> matches) {"
          - "for (IIncludeAdapter.Match match : matches) {"
        - path: connector/src/xy/ai/conscious/connector/AdaptingConnector.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public AdaptingConnector(ConfigManager cfg, CCSessionManager sessionManager, MCPClient mcpClient, IIncludeAdapter includeAdapter, IMCPCLauncher mcpc) {"
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCConnector.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdapter, MCPCEndpoint mcpc) {"
        - path: connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
          matches:
          - "public interface IIncludeAdapter {"
        - path: connector/src/xy/ai/conscious/harness/IncludeProcessor.java
          matches:
          - "public IncludeProcessor(IIncludeAdapter adapter) {"
        - path: connector/src/xy/ai/conscious/harness/SessionProcessor.java
          matches:
          - "* kinds delegate to an injected {@link IIncludeAdapter}, keeping this class"
          - "* stateless besides the injected {@link IIncludeAdapter}."
          - "public SessionProcessor(IIncludeAdapter adapter) {"
        - path: connector/test/xy/ai/conscious/harness/FileIncludeByteRangeTest.java
          matches:
          - private final IIncludeAdapter adapter = new TestIncludeAdapter();
          - "private static final class TestIncludeAdapter implements IIncludeAdapter {"
        - path: src/xy/ai/workbench/IncludeAdapter.java
          matches:
          - import xy.ai.conscious.harness.IIncludeAdapter;
          - "public class IncludeAdapter implements IIncludeAdapter {"
```
/answer a47e-a-9 allow
Control Request:
```yaml
id: a47e-b-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
  - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionCallbacks.java
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/ToolResult.java
  reason: "IIncludeAdapter, IncludeAdapter, SessionCallbacks, Include-Parsing lesen"
```
/answer a47e-b-0 allow
Control Request:
```yaml
id: a47e-c-b
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
        nodes:
        - id: ojcunX|n42Lxb
          excert: import java.util.List;
        - id: IIncludeAdapter
          excert: "/**  * Resolves the non-generic include kinds ({"
          docstring: "Resolves the non-generic include kinds ({@code contextprompt}, {@code files},"
          children:
          - id: IIncludeAdapter.contextPrompt
            excert: abstract String contextPrompt(String dir)
            docstring: "{@code [include contextprompt](dir)}: the context-prompt text found in"
          - id: IIncludeAdapter.files
            excert: abstract List<Entry> files(String arg)
            docstring: "{@code [include files](selected|dir)}: the resolved entries, in the order"
          - id: IIncludeAdapter.selectedDirectories
            excert: abstract List<Entry> selectedDirectories()
            docstring: "{@code [include directory]()}: the files of all directories currently"
          - id: IIncludeAdapter.file
            excert: abstract String file(String path)
            docstring: "{@code [include file](path)}: the content of a single file, or {@code null}."
          - id: IIncludeAdapter.file_2
            excert: "String file(String path, long start, int length)"
            docstring: "Reads at most {@code length} bytes from the zero-based offset {@code start}."
          - id: IIncludeAdapter.searchFiles
            excert: abstract List<Entry> searchFiles()
            docstring: "{@code [include search](files)}: the files matched by the current search, as"
          - id: IIncludeAdapter.searchMatches
            excert: abstract List<Match> searchMatches()
            docstring: "{@code [include search](matches)}: the typed matches of the current search."
          - id: IIncludeAdapter.Entry
            excert: "/**  * A single resolved file: {"
            docstring: "A single resolved file: {@code id} (path/name, used as the {@link ToolResult}"
            children:
            - id: IIncludeAdapter.Entry.ipv24q|vttbiB
              excert: public final String id;
            - id: IIncludeAdapter.Entry.Entry
              excert: "public Entry(String id, String content)"
          - id: IIncludeAdapter.Match
            excert: "/**  * A single typed search match.  */ public class Match {"
            docstring: A single typed search match.
            children:
            - id: IIncludeAdapter.Match.3cIT7S|F80lFo
              excert: public final String file;
            - id: IIncludeAdapter.Match.Match
              excert: "public Match(String file, int line, String text)"
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
        nodes:
        - id: xE3Mk4|ATZqE5
          excert: import java.io.IOException;
        - id: TLuuHc|f0QrXX
          excert: import org.eclipse.search.ui.text.AbstractTextSearchResult;
        - id: IncludeAdapter
          excert: "public class IncludeAdapter implements IIncludeAdapter {"
          children:
          - id: IncludeAdapter.aIvnkl|EY0Rxl
            excert: public static final String CONTEXT_PROMPT_TXT = "context.prompt.txt";
          - id: IncludeAdapter.IncludeAdapter
            excert: public IncludeAdapter(ActiveEditorListener editorListener)
          - id: IncludeAdapter.contextPrompt
            excert: public String contextPrompt(String dir)
          - id: IncludeAdapter.files
            excert: public List<Entry> files(String arg)
          - id: IncludeAdapter.selectedDirectories
            excert: public List<Entry> selectedDirectories()
          - id: IncludeAdapter.file
            excert: public String file(String path)
          - id: IncludeAdapter.file_2
            excert: "public String file(String path, long start, int length)"
          - id: IncludeAdapter.searchFiles
            excert: public List<Entry> searchFiles()
          - id: IncludeAdapter.searchMatches
            excert: public List<Match> searchMatches()
          - id: IncludeAdapter.initializeBindings
            excert: public void initializeBindings()
          - id: IncludeAdapter.ISelectionListenerImplementation
            excert: "private class ISelectionListenerImplementation implements ISelectionListener {"
            children:
            - id: IncludeAdapter.ISelectionListenerImplementation.selectionChanged
              excert: "public void selectionChanged(IWorkbenchPart part, ISelection selection)"
          - id: IncludeAdapter.SearchResultListener
            excert: private class SearchResultListener extends AbstractQueryListener implements ISe…
            children:
            - id: IncludeAdapter.SearchResultListener.searchResultChanged
              excert: public void searchResultChanged(SearchResultEvent e)
            - id: IncludeAdapter.SearchResultListener.queryAdded
              excert: public void queryAdded(ISearchQuery query)
          - id: IncludeAdapter.searchResultFiles
            excert: private List<IFile> searchResultFiles()
          - id: IncludeAdapter.containerFiles
            excert: private List<IFile> containerFiles(IContainer container)
          - id: IncludeAdapter.toEntries
            excert: private List<Entry> toEntries(List<IFile> files)
          - id: IncludeAdapter.resolveContainer
            excert: private IContainer resolveContainer(String pathText)
            docstring: "Resolves {@code pathText} - absolute filesystem path or path relative to the"
          - id: IncludeAdapter.resolveFile
            excert: private IFile resolveFile(String pathText)
          - id: IncludeAdapter.toSearchMatch
            excert: private Match toSearchMatch(org.eclipse.search.ui.text.Match match) throws BadL…
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/SessionCallbacks.java
        nodes:
        - id: tVq2dM|YlVHlq
          excert: import java.util.List;
        - id: SessionCallbacks
          excert: "/**  * Connector callback set invoked by {"
          docstring: "Connector callback set invoked by {@link SessionProcessor}, in document"
          children:
          - id: SessionCallbacks.message
            excert: "abstract M message(Role role, String text)"
            docstring: "Plain text turn: normal user input or ordinary agent text."
          - id: SessionCallbacks.restoreCache
            excert: void restoreCache(Path source)
            docstring: Reports an untyped path include before its contents are processed.
          - id: SessionCallbacks.resultLine
            excert: void resultLine(StatusStats status)
            docstring: "Reports a parsed result in traversal order, including results in included sessi…"
          - id: SessionCallbacks.reasoning
            excert: "M reasoning(Role role, List<String> texts, String meta)"
            docstring: "A list of reasoning text entries (typically one) together with opaque,"
          - id: SessionCallbacks.toolCall
            excert: M toolCall(ToolCall call)
            docstring: "A tool invocation, freshly requested or replayed from a previous turn."
          - id: SessionCallbacks.toolResult
            excert: M toolResult(ToolResult result)
            docstring: "The result of executing a {@link ToolCall}."
          - id: SessionCallbacks.includedFile
            excert: M includedFile(ToolResult result)
            docstring: "Content included from a file, not a result of a provider tool call."
          - id: SessionCallbacks.Request
            excert: /**  * Base for provider callbacks that replay a complete session.  */ abstract…
            docstring: Base for provider callbacks that replay a complete session.
            children:
            - id: SessionCallbacks.Request.XZbHip|X4Inkw
              excert: private List<String> openCalls = new ArrayList<>();
            - id: SessionCallbacks.Request.toolCall
              excert: public final M toolCall(ToolCall call)
            - id: SessionCallbacks.Request.toolResult
              excert: public final M toolResult(ToolResult result)
            - id: SessionCallbacks.Request.includedFile
              excert: public final M includedFile(ToolResult result)
            - id: SessionCallbacks.Request.renderToolCall
              excert: protected M renderToolCall(ToolCall call)
            - id: SessionCallbacks.Request.renderToolResult
              excert: protected M renderToolResult(ToolResult result)
            - id: SessionCallbacks.Request.assertFullfilledTool
              excert: public void assertFullfilledTool()
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/ToolResult.java
        nodes:
        - id: ToolResult
          excert: "public final class ToolResult {"
          children:
          - id: ToolResult.6QYY1K|QsPrQz
            excert: public final String id;
          - id: ToolResult.ToolResult
            excert: "public ToolResult(String id, String content)"
          - id: ToolResult.ToolResult_2
            excert: "public ToolResult(String id, String content, com.fasterxml.jackson.databind.Jso…"
```
/answer a47e-c-b allow
ReasoningToken: 142
Control Request:
```yaml
id: a47e-d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: contextprompt|includedFile
    dir_exclude_mask:
    - build
    - bin
    - target
    - .git
    intent: survey
    limit: 50
  reason: Wo werden Include-Kinds geparst/dokumentiert (z.B. "contextprompt")
```
/answer a47e-d-0 allow
Control Request:
```yaml
id: a47e-e-d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
          matches:
          - return "contextprompt";
        - path: connector/src/xy/ai/conscious/commands/include/FileIncludeCommand.java
          matches:
          - "out.add(call.includedFile(new ToolResult(target.path(), content)));"
        - path: connector/src/xy/ai/conscious/connector/google/GeminiConnector.java
          matches:
          - "public OneOfStepsElement includedFile(ToolResult result) {"
        - path: connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
          matches:
          - "* Resolves the non-generic include kinds ({@code contextprompt}, {@code files},"
          - "* {@code [include contextprompt](dir)}: the context-prompt text found in"
        - path: connector/src/xy/ai/conscious/harness/SessionCallbacks.java
          matches:
          - "default M includedFile(ToolResult result) {"
          - "public final M includedFile(ToolResult result) {"
        - path: connector/src/xy/ai/conscious/harness/SessionProcessor.java
          matches:
          - "* {@code [include contextprompt](dir)}, {@code [include files](selected|dir)},"
        - path: src/xy/ai/workbench/editor/suggest/IncludeSyntax.java
          matches:
          - "private static final Map<String, Argument> ARGUMENTS = Map.of(\"file\", Argument.FILE, \"files\", Argument.FILE, \"directory\", Argument.DIRECTORY, \"contextprompt\", Argument.DIRECTORY, \"search\", Argument.FIXED);"
```
/answer a47e-e-d allow
ReasoningToken: 132
Control Request:
```yaml
id: a47e-f-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
    node_type: ClassOrInterfaceDeclaration
    name: IIncludeAdapter
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
    regexp: .
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src
    pattern: class ActiveEditorListener|IncludeSyntax|new IncludeAdapter
    file_include_mask:
    - '*.java'
    intent: survey
  reason: "Quelltexte von IIncludeAdapter, IncludeAdapter, ActiveEditorListener und IncludeSyntax lesen"
```
/answer a47e-f-0 allow
Control Request:
```yaml
id: a47e-10-f
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/workbench/Activator.java
          matches:
          - includeAdapter = new IncludeAdapter(editorListener);
        - path: xy/ai/workbench/ActiveEditorListener.java
          matches:
          - "public class ActiveEditorListener extends PartListener2Adapter implements IPartListener2, IActiveEditor {"
        - path: xy/ai/workbench/IncludeAdapter.java
          matches:
          - "return new IncludeAdapter.Match(file.getFullPath().toString(), lineNumber + 1, doc.get(lineOffset, lineLength));"
        - path: xy/ai/workbench/editor/suggest/IncludeCompletionProcessor.java
          matches:
          - import xy.ai.workbench.editor.suggest.IncludeSyntax.Argument;
          - private final IncludeSyntax syntax = new IncludeSyntax();
        - path: xy/ai/workbench/editor/suggest/IncludeSyntax.java
          matches:
          - "class IncludeSyntax {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
        nodes:
        - id: IIncludeAdapter
          type: ClassOrInterfaceDeclaration
          code: |
            public interface IIncludeAdapter {

              /**
               * {@code [include contextprompt](dir)}: the context-prompt text found in
               * {@code dir}, or {@code null}.
               */
              String contextPrompt(String dir);

              /**
               * {@code [include files](selected|dir)}: the resolved entries, in the order
               * they should appear.
               */
              List<Entry> files(String arg);

              /**
               * {@code [include directory]()}: the files of all directories currently
               * selected in the host, in the order they should appear.
               */
              List<Entry> selectedDirectories();

              /**
               * {@code [include file](path)}: the content of a single file, or {@code null}.
               */
              String file(String path);

              /**
               * Reads at most {@code length} bytes from the zero-based offset {@code start}.
               * Returns an empty string at EOF, or {@code null} if the file cannot be resolved.
               * Text-only adapters default to slicing the UTF-8 representation; adapters with
               * access to the original bytes should slice those before decoding.
               */
              default String file(String path, long start, int length) {
                String content = file(path);
                if (content == null)
                  return null;
                byte[] bytes = content.getBytes(StandardCharsets.UTF_8);
                int offset = (int) Math.min(start, bytes.length);
                return new String(bytes, offset, Math.min(length, bytes.length - offset), StandardCharsets.UTF_8);
              }

              /**
               * {@code [include search](files)}: the files matched by the current search, as
               * entries.
               */
              List<Entry> searchFiles();

              /**
               * {@code [include search](matches)}: the typed matches of the current search.
               */
              List<Match> searchMatches();

              /**
               * A single resolved file: {@code id} (path/name, used as the {@link ToolResult}
               * id) and its raw content.
               */
              public class Entry {
                public final String id;
                public final String content;

                public Entry(String id, String content) {
                  this.id = id;
                  this.content = content;
                }
              }

              /**
               * A single typed search match.
               */
              public class Match {
                public final String file;
                public final int line;
                public final String text;

                public Match(String file, int line, String text) {
                  this.file = file;
                  this.line = line;
                  this.text = text;
                }
              }
            }
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
        nodes:
        - id: xE3Mk4|ATZqE5
          code: |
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
        - id: TLuuHc|f0QrXX
          code: |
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
        - id: IncludeAdapter
          excert: "public class IncludeAdapter implements IIncludeAdapter {"
          children:
          - id: IncludeAdapter.aIvnkl|EY0Rxl
            code: |2
                public static final String CONTEXT_PROMPT_TXT = "context.prompt.txt";
                private ActiveEditorListener editorListener;
                private List<IFile> selectedFiles = List.of();
                private List<IContainer> selectedContainers = List.of();
                private ISelectionListenerImplementation selectionListener = new ISelectionListenerImplementation();
                private SearchResultListener searchListener = new SearchResultListener();
                private ISearchResult result = null;
          - id: IncludeAdapter.IncludeAdapter
            code: |2
                public IncludeAdapter(ActiveEditorListener editorListener) {
                  this.editorListener = editorListener;
                }
          - id: IncludeAdapter.contextPrompt
            code: |2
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
          - id: IncludeAdapter.files
            code: |2
                @Override
                public List<Entry> files(String arg) {
                  if ("selected".equals(arg))
                    return toEntries(selectedFiles);
                  IContainer container = resolveContainer(arg);
                  if (container == null)
                    return List.of();
                  return toEntries(containerFiles(container));
                }
          - id: IncludeAdapter.selectedDirectories
            code: |2
                @Override
                public List<Entry> selectedDirectories() {
                  List<Entry> entries = new ArrayList<>();
                  for (IContainer container : selectedContainers) entries.addAll(toEntries(containerFiles(container)));
                  return entries;
                }
          - id: IncludeAdapter.file
            code: |2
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
          - id: IncludeAdapter.file_2
            code: |2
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
          - id: IncludeAdapter.searchFiles
            code: |2
                @Override
                public List<Entry> searchFiles() {
                  return toEntries(searchResultFiles());
                }
          - id: IncludeAdapter.searchMatches
            code: |2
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
          - id: IncludeAdapter.initializeBindings
            code: |2
                public void initializeBindings() {
                  NewSearchUI.addQueryListener(searchListener);
                  IWorkbenchWindow window = PlatformUI.getWorkbench().getActiveWorkbenchWindow();
                  IWorkbenchPage activePage = window != null ? window.getActivePage() : null;
                  if (activePage != null)
                    activePage.addSelectionListener("org.eclipse.ui.navigator.ProjectExplorer", selectionListener);
                }
          - id: IncludeAdapter.ISelectionListenerImplementation
            excert: "private class ISelectionListenerImplementation implements ISelectionListener {"
            children:
            - id: IncludeAdapter.ISelectionListenerImplementation.selectionChanged
              code: |2
                    @Override
                    public void selectionChanged(IWorkbenchPart part, ISelection selection) {
                      if (selection instanceof TreeSelection) {
                        TreeSelection tree = (TreeSelection) selection;
                        selectedFiles = tree.stream().filter(o -> o instanceof IFile).map(obj -> (IFile) obj).collect(Collectors.toList());
                        selectedContainers = tree.stream().filter(o -> o instanceof IContainer).map(obj -> (IContainer) obj).collect(Collectors.toList());
                      }
                    }
          - id: IncludeAdapter.SearchResultListener
            excert: private class SearchResultListener extends AbstractQueryListener implements ISe…
            children:
            - id: IncludeAdapter.SearchResultListener.searchResultChanged
              code: |2
                    @Override
                    public void searchResultChanged(SearchResultEvent e) {
                      result = e.getSearchResult();
                      // LOG.info("Searchresult changed: " + result.getLabel());
                    }
            - id: IncludeAdapter.SearchResultListener.queryAdded
              code: |2
                    @Override
                    public void queryAdded(ISearchQuery query) {
                      query.getSearchResult().addListener(this);
                    }
          - id: IncludeAdapter.searchResultFiles
            code: |2
                private List<IFile> searchResultFiles() {
                  if (!(result instanceof AbstractTextSearchResult))
                    return List.of();
                  AbstractTextSearchResult textRes = (AbstractTextSearchResult) result;
                  return Arrays.stream(textRes.getElements()).filter(e -> e instanceof IFile).map(e -> (IFile) e).collect(Collectors.toList());
                }
          - id: IncludeAdapter.containerFiles
            code: |2
                private List<IFile> containerFiles(IContainer container) {
                  try {
                    return Arrays.stream(container.members()).filter(m -> m instanceof IFile).map(m -> (IFile) m).collect(Collectors.toList());
                  } catch (CoreException e) {
                    LOG.error(e.getMessage(), e);
                    return List.of();
                  }
                }
          - id: IncludeAdapter.toEntries
            code: |2
                private List<Entry> toEntries(List<IFile> files) {
                  List<Entry> entries = new ArrayList<>();
                  for (IFile file : files) try {
                    entries.add(new Entry(file.getFullPath().toString(), file.readString()));
                  } catch (CoreException e) {
                    LOG.error("Error on reading " + file.getName(), e);
                  }
                  return entries;
                }
          - id: IncludeAdapter.resolveContainer
            code: |2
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
          - id: IncludeAdapter.resolveFile
            code: |2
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
          - id: IncludeAdapter.toSearchMatch
            code: |2
                private Match toSearchMatch(org.eclipse.search.ui.text.Match match) throws BadLocationException, CoreException {
                  IFile file = (IFile) match.getElement();
                  String fileContent = file.readString();
                  IDocument doc = new Document(fileContent);
                  int lineNumber = doc.getLineOfOffset(match.getOffset());
                  int lineOffset = doc.getLineOffset(lineNumber);
                  int lineLength = doc.getLineLength(lineNumber);
                  return new IncludeAdapter.Match(file.getFullPath().toString(), lineNumber + 1, doc.get(lineOffset, lineLength));
                }
```
/answer a47e-10-f allow
Control Request:
```yaml
id: a47e-11-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
    regexp: .
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest/IncludeSyntax.java
    regexp: .
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: interface IActiveEditor
    file_include_mask:
    - '*.java'
    intent: locate_for_edit
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src
    - /home/user/xyan/xy.ai.workbench/src
    pattern: "\\[include|include\\\\s|kinds\\(\\)"
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "ActiveEditorListener, IActiveEditor, IncludeSyntax, SessionProcessor-Include-Parsing lesen"
```
/answer a47e-11-0 allow
Control Request:
```yaml
id: a47e-12-11
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/api/IActiveEditor.java
          nodes:
          - id: IActiveEditor
            matches:
            - "public interface IActiveEditor {"
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src
        - /home/user/xyan/xy.ai.workbench/src
        matches:
        - path: xy/ai/conscious/commands/include/IIncludeCommand.java
          matches:
          - "/** Kind in {@code [include kind](arg)}; {@code null} for the kind-less path include. */"
        - path: xy/ai/conscious/commands/include/IncludeCommandRegistry.java
          matches:
          - "public Set<String> kinds() {"
        - path: xy/ai/conscious/harness/IIncludeAdapter.java
          matches:
          - "* {@code [include contextprompt](dir)}: the context-prompt text found in"
          - "* {@code [include files](selected|dir)}: the resolved entries, in the order"
          - "* {@code [include directory]()}: the files of all directories currently"
          - "* {@code [include file](path)}: the content of a single file, or {@code null}."
          - "* {@code [include search](files)}: the files matched by the current search, as"
          - "* {@code [include search](matches)}: the typed matches of the current search."
        - path: xy/ai/conscious/harness/ISessionIncludeProcessor.java
          matches:
          - "* Processes {@code text} as a flat document: every {@code [include...]} line is"
        - path: xy/ai/conscious/harness/IncludeCycleException.java
          matches:
          - "* Thrown by {@link SessionProcessor} when an {@code [include]} directive would"
          - "super(\"Cyclic [include] detected: \" + path);"
        - path: xy/ai/conscious/harness/IncludeProcessor.java
          matches:
          - "public static final Pattern INCLUDE_LINE = Pattern.compile(\"^(\\\\s*\\\\[include(?:\\\\s+\\\\w+)?\\\\]\\\\([^)]*\\\\)\\\\s*)+$\");"
          - "public static final Pattern INCLUDE_TAG = Pattern.compile(\"\\\\[include(?:\\\\s+(\\\\w+))?\\\\]\\\\(([^)]*)\\\\)\");"
        - path: xy/ai/conscious/harness/SessionProcessor.java
          matches:
          - "* connectors. Recursively resolves {@code [include](path)} directives (removed"
          - "* Besides the generic {@code [include](path)} form, a handful of typed include"
          - "* {@code [include contextprompt](dir)}, {@code [include files](selected|dir)},"
          - "* {@code [include file](path)} and {@code [include search](files|matches)}."
        - path: xy/ai/workbench/editor/drag/IncludeTags.java
          matches:
          - "* Builds include tags for dropped file system entries: {@code [include](path)} for files and"
          - "* {@code [include directory](path)} for directories."
        - path: xy/ai/workbench/editor/navigate/NavigationHyperlinkDetector.java
          matches:
          - "private static final Pattern INCLUDE = Pattern.compile(\"\\\\[include(?:\\\\s+(\\\\w+))?\\\\]\\\\(([^)]*)\\\\)\");"
        - path: xy/ai/workbench/editor/outline/MarkdownOutlinePage.java
          matches:
          - "return \"[include](\" + path + \":\" + start + \"-\" + (start + prefix.length) + \")\";"
        - path: xy/ai/workbench/editor/suggest/IncludeCompletionProcessor.java
          matches:
          - "for (String kind : syntax.kinds()) result.add(tag(context, offset, kind));"
          - "for (String kind : syntax.kinds()) {"
        - path: xy/ai/workbench/editor/suggest/IncludeContext.java
          matches:
          - "* After {@code [include }, while typing the kind."
        - path: xy/ai/workbench/editor/suggest/IncludeContextParser.java
          matches:
          - "private static final Pattern COMPLETE_TAGS = Pattern.compile(\"(?:\\\\s*\\\\[include(?:\\\\s+\\\\w+)?\\\\]\\\\([^)]*\\\\))*\\\\s*\");"
          - "private static final Pattern ARGUMENT = Pattern.compile(\"\\\\[include(?:\\\\s+(\\\\w+))?\\\\]\\\\(([^)]*)\");"
        - path: xy/ai/workbench/editor/suggest/IncludeSyntax.java
          matches:
          - private final Set<String> kinds = new IncludeCommandRegistry<Object>(null).kinds();
          - "Set<String> kinds() {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/ActiveEditorListener.java
        nodes:
        - id: m8E7jQ|sMsvfQ
          code: |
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
        - id: 0W7Ok9|VDnD0V
          code: |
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
        - id: ActiveEditorListener
          excert: public class ActiveEditorListener extends PartListener2Adapter implements IPart…
          children:
          - id: ActiveEditorListener.7MTwkl|a9VMMU
            code: |2
                private final EditorChangeListener editorListener = new EditorChangeListener();
                private boolean initialized;
          - id: ActiveEditorListener.addInputObserver
            code: |2
                public void addInputObserver(Consumer<InputMode> obs) {
                  checkInitBindings();
                  editorListener.addInputObserver(obs);
                }
          - id: ActiveEditorListener.addTextEditorObserver
            code: |2
                public void addTextEditorObserver(Consumer<ITextEditor> obs) {
                  checkInitBindings();
                  editorListener.addTextEditorObserver(obs);
                }
          - id: ActiveEditorListener.removeTextEditorObserver
            code: |2
                public void removeTextEditorObserver(Consumer<ITextEditor> obs) {
                  editorListener.removeTextEditorObserver(obs);
                }
          - id: ActiveEditorListener.checkInitBindings
            code: |2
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
          - id: ActiveEditorListener.getLastTextEditor
            code: |2
                @Override
                public ITextEditor getLastTextEditor() {
                  checkInitBindings();
                  return editorListener.getLastTextEditor();
                }
          - id: ActiveEditorListener.getLastEditorInput
            code: |2
                private IEditorInput getLastEditorInput() {
                  ITextEditor edit = getLastTextEditor();
                  return edit != null ? edit.getEditorInput() : null;
                }
          - id: ActiveEditorListener.getLastEditorSelection
            code: |2
                private ITextSelection getLastEditorSelection() {
                  ITextEditor edit = getLastTextEditor();
                  ISelectionProvider selPrv = edit != null ? edit.getSelectionProvider() : null;
                  ISelection sel = selPrv != null ? selPrv.getSelection() : null;
                  return sel instanceof ITextSelection ? (ITextSelection) sel : null;
                }
          - id: ActiveEditorListener.getLastEditorFile
            code: |2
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
          - id: ActiveEditorListener.getLastContainer
            code: |2
                public IContainer getLastContainer() {
                  IFile file = getLastEditorFile();
                  return file != null ? file.getParent() : ResourcesPlugin.getWorkspace().getRoot();
                }
          - id: ActiveEditorListener.getSelection
            code: |2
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
          - id: ActiveEditorListener.resolveAbsoluteFilePath
            code: |2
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
          - id: ActiveEditorListener.resolveProjectPath
            code: |2
                @Override
                public Path resolveProjectPath() {
                  IFile file = getLastEditorFile();
                  return file != null ? Paths.get(file.getProject().getLocation().toOSString()) : null;
                }
          - id: ActiveEditorListener.getFileContent
            code: |2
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
          - id: ActiveEditorListener.getFileContent_2
            code: |2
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
          - id: ActiveEditorListener.openEditorContent
            code: |2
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
          - id: ActiveEditorListener.pathOf
            code: |2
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
          - id: ActiveEditorListener.partActivated
            code: |2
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
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest/IncludeSyntax.java
        nodes:
        - id: OmJU05|sJd0AP
          code: |
            import java.util.List;
            import java.util.Map;
            import java.util.Set;
            import xy.ai.conscious.commands.include.IncludeCommandRegistry;
        - id: IncludeSyntax
          excert: /**  * What the editor knows about the arguments of each include kind.  */ clas…
          docstring: What the editor knows about the arguments of each include kind.
          children:
          - id: IncludeSyntax.Argument
            code: |2
                enum Argument {

                  FILE, DIRECTORY, FIXED
                }
          - id: IncludeSyntax.ahtQiD|BlRn6b
            code: |2
                private static final Map<String, Argument> ARGUMENTS = Map.of("file", Argument.FILE, "files", Argument.FILE, "directory", Argument.DIRECTORY, "contextprompt", Argument.DIRECTORY, "search", Argument.FIXED);
                private static final Map<String, List<String>> FIXED_VALUES = Map.of("search", List.of("files", "matches"));
                private final Set<String> kinds = new IncludeCommandRegistry<Object>(null).kinds();
          - id: IncludeSyntax.kinds
            code: |2
                Set<String> kinds() {
                  return kinds;
                }
          - id: IncludeSyntax.argument
            code: |2
                Argument argument(String kind) {
                  return kind == null ? Argument.FILE : ARGUMENTS.getOrDefault(kind, Argument.FILE);
                }
          - id: IncludeSyntax.fixedValues
            code: |2
                List<String> fixedValues(String kind) {
                  return kind == null ? List.of() : FIXED_VALUES.getOrDefault(kind, List.of());
                }
```
/answer a47e-12-11 allow
Thinking:
Die Commands erzeugen User Messages über `call.message(Role.User, …)`, und `IncludeAdapter` im Workbench-Plugin hat Zugriff auf den `ActiveEditorListener`. Als Nächstes prüfe ich `IActiveEditor` und die Completion-Syntax.


ReasoningToken: 500
Control Request:
```yaml
id: a47e-13-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/api/IActiveEditor.java
    regexp: .
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
    node_type: ImportGroup
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest
    pattern: Argument\.|argument\(|fixedValues
    file_include_mask:
    - '*.java'
    intent: survey
    limit: 30
  reason: "IActiveEditor, Argument-Verwendung in der Completion und Role-Import prüfen"
```
/answer a47e-13-0 allow
Control Request:
```yaml
id: a47e-14-13
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest
        matches:
        - path: IncludeCompletionProcessor.java
          matches:
          - Argument argument = syntax.argument(kind);
          - "return argument == Argument.FIXED ? fixedProposals(context, offset) : pathProposals(context, offset, argument == Argument.DIRECTORY);"
          - "for (String value : syntax.fixedValues(context.kind())) {"
        - path: IncludeSyntax.java
          matches:
          - "private static final Map<String, Argument> ARGUMENTS = Map.of(\"file\", Argument.FILE, \"files\", Argument.FILE, \"directory\", Argument.DIRECTORY, \"contextprompt\", Argument.DIRECTORY, \"search\", Argument.FIXED);"
          - "Argument argument(String kind) {"
          - "return kind == null ? Argument.FILE : ARGUMENTS.getOrDefault(kind, Argument.FILE);"
          - "List<String> fixedValues(String kind) {"
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/api/IActiveEditor.java
        nodes:
        - id: wMUZob|BtYDUa
          code: |
            import java.nio.file.Path;
            import xy.ai.conscious.core.IEditorInterface;
        - id: IActiveEditor
          excert: "public interface IActiveEditor {"
          children:
          - id: IActiveEditor.getSelection
            code: |2
                Selection getSelection();
          - id: IActiveEditor.getFileContent
            code: |2
                Selection getFileContent();
          - id: IActiveEditor.getFileContent_2
            code: |2
                abstract Selection getFileContent(String absoluteFilePath);
          - id: IActiveEditor.resolveAbsoluteFilePath
            code: |2
                String resolveAbsoluteFilePath();
          - id: IActiveEditor.resolveProjectPath
            code: |2
                Path resolveProjectPath();
          - id: IActiveEditor.getLastTextEditor
            code: |2
                default Object getLastTextEditor() {
                  return null;
                }
          - id: IActiveEditor.removeCommentLines
            code: |2
                public static String removeCommentLines(Selection input) {
                  if (input == null || input.selection() == null)
                    return null;
                  StringBuffer result = new StringBuffer();
                  for (String line : input.selection()) if (!line.trim().startsWith(IEditorInterface.LINE_COMMENT))
                    result.append(line).append(System.lineSeparator());
                  return result.toString();
                }
          - id: IActiveEditor.Selection
            code: |2
                public record Selection(String[] selection, Integer cursorOffset) {
                }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/ContextPromptIncludeCommand.java
        nodes:
        - id: Gwqkgi|ZNTkV4
          type: ImportGroup
          code: |
            import java.nio.file.Path;
            import java.util.List;

            import xy.ai.conscious.harness.IIncludeAdapter;
            import xy.ai.conscious.harness.ISessionIncludeProcessor;
            import xy.ai.conscious.harness.Role;
            import xy.ai.conscious.harness.SessionCallbacks;
```
/answer a47e-14-13 allow
ReasoningToken: 947
Control Request:
```yaml
id: a47e-15-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/EditorChangeListener.java
    regexp: .
  reason: "Prüfen, welcher Editor als \"last text editor\" gilt (schließt er den Session-Editor aus?)"
```
/answer a47e-15-0 allow
Control Request:
```yaml
id: a47e-16-15
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/EditorChangeListener.java
        nodes:
        - id: mizjsd|PXOqFr
          code: |
            import java.lang.ref.WeakReference;
            import java.util.ArrayList;
            import java.util.List;
            import java.util.function.Consumer;
            import org.eclipse.core.runtime.jobs.Job;
            import org.eclipse.jface.text.DocumentEvent;
            import org.eclipse.jface.text.IDocument;
            import org.eclipse.jface.text.IDocumentListener;
            import org.eclipse.jface.text.ITextListener;
            import org.eclipse.jface.text.ITextOperationTarget;
            import org.eclipse.jface.text.ITextViewer;
            import org.eclipse.jface.text.TextEvent;
            import org.eclipse.jface.text.source.ISourceViewer;
            import org.eclipse.jface.viewers.ISelectionChangedListener;
            import org.eclipse.jface.viewers.ISelectionProvider;
            import org.eclipse.jface.viewers.SelectionChangedEvent;
            import org.eclipse.swt.custom.CaretEvent;
            import org.eclipse.swt.custom.CaretListener;
            import org.eclipse.swt.custom.StyledText;
            import org.eclipse.swt.widgets.Display;
            import org.eclipse.ui.texteditor.AbstractTextEditor;
            import org.eclipse.ui.texteditor.IDocumentProvider;
        - id: TIxsdb|xflYpR
          code: |
            import org.eclipse.ui.texteditor.ITextEditor;
            import xy.ai.conscious.core.InputMode;
        - id: EditorChangeListener
          excert: "public class EditorChangeListener {"
          children:
          - id: EditorChangeListener.VK1IU2|FPEM8m
            code: |2
                private SelectionListener selectionListener = new SelectionListener();
                private DocumentListener documentListener = new DocumentListener();
                private TextChangeListener textListener = new TextChangeListener();
                private CaretListener caretListener = new EditorCaretListener();
                private List<Consumer<InputMode>> inputStatObs = new ArrayList<>();
                private List<Consumer<ITextEditor>> editorObs = new ArrayList<>();
                private WeakReference<ITextEditor> lastTextEditor;
                private ITextEditor textEditor;
          - id: EditorChangeListener.addInputObserver
            code: |2
                public void addInputObserver(Consumer<InputMode> obs) {
                  inputStatObs.add(obs);
                }
          - id: EditorChangeListener.addTextEditorObserver
            code: |2
                public void addTextEditorObserver(Consumer<ITextEditor> obs) {
                  editorObs.add(obs);
                }
          - id: EditorChangeListener.removeTextEditorObserver
            code: |2
                public void removeTextEditorObserver(Consumer<ITextEditor> obs) {
                  editorObs.remove(obs);
                }
          - id: EditorChangeListener.getLastTextEditor
            code: |2
                public ITextEditor getLastTextEditor() {
                  return lastTextEditor != null ? lastTextEditor.get() : null;
                }
          - id: EditorChangeListener.setTextEditor
            code: |2
                private void setTextEditor(ITextEditor textEditor) {
                  this.textEditor = textEditor;
                  ITextEditor old = lastTextEditor != null ? lastTextEditor.get() : null;
                  if (textEditor != null && textEditor != old) {
                    lastTextEditor = new WeakReference<>(textEditor);
                    editorObs.forEach(c -> c.accept(textEditor));
                  }
                }
          - id: EditorChangeListener.getTextEditor
            code: |2
                private ITextEditor getTextEditor() {
                  return textEditor;
                }
          - id: EditorChangeListener.editorChanged
            code: |2
                public void editorChanged(ITextEditor editor) {
                  removeListener();
                  Job.create("Update Input Stats", (mon) -> {
                    Display.getDefault().asyncExec(() -> {
                      inputStatObs.forEach(c -> c.accept(InputMode.Selection));
                      inputStatObs.forEach(c -> c.accept(InputMode.Converter));
                    });
                  }).schedule(300);
                  if (editor != null)
                    registerListener(editor);
                }
          - id: EditorChangeListener.registerListener
            code: |2
                private void registerListener(ITextEditor editor) {
                  setTextEditor(editor);
                  editor.getSelectionProvider().addSelectionChangedListener(selectionListener);
                  IDocumentProvider documentProvider = editor.getDocumentProvider();
                  if (documentProvider != null) {
                    IDocument doc = documentProvider.getDocument(editor.getEditorInput());
                    if (doc != null)
                      doc.addDocumentListener(documentListener);
                  }
                  if (editor instanceof AbstractTextEditor) {
                    AbstractTextEditor abstractEditor = (AbstractTextEditor) editor;
                    ITextViewer textViewer = abstractEditor.getAdapter(ITextViewer.class);
                    if (textViewer != null)
                      textViewer.addTextListener(textListener);
                    ISourceViewer sourceViewer = (ISourceViewer) abstractEditor.getAdapter(ITextOperationTarget.class);
                    if (sourceViewer != null) {
                      StyledText textWidget = sourceViewer.getTextWidget();
                      if (textWidget != null)
                        textWidget.addCaretListener(caretListener);
                    }
                  }
                }
          - id: EditorChangeListener.removeListener
            code: |2
                private void removeListener() {
                  ITextEditor editor = getTextEditor();
                  if (editor != null) {
                    ISelectionProvider selectionProvider = editor.getSelectionProvider();
                    if (selectionProvider != null)
                      selectionProvider.removeSelectionChangedListener(selectionListener);
                    IDocumentProvider documentProvider = editor.getDocumentProvider();
                    if (documentProvider != null) {
                      IDocument doc = documentProvider.getDocument(editor.getEditorInput());
                      if (doc != null)
                        doc.removeDocumentListener(documentListener);
                    }
                    if (editor instanceof AbstractTextEditor) {
                      AbstractTextEditor abstractEditor = (AbstractTextEditor) editor;
                      ITextViewer textViewer = abstractEditor.getAdapter(ITextViewer.class);
                      if (textViewer != null)
                        textViewer.removeTextListener(textListener);
                      ISourceViewer sourceViewer = (ISourceViewer) abstractEditor.getAdapter(ITextOperationTarget.class);
                      if (sourceViewer != null) {
                        StyledText textWidget = sourceViewer.getTextWidget();
                        if (textWidget != null)
                          textWidget.removeCaretListener(caretListener);
                      }
                    }
                    setTextEditor(null);
                  }
                }
          - id: EditorChangeListener.EditorCaretListener
            excert: "public class EditorCaretListener implements CaretListener {"
            children:
            - id: EditorChangeListener.EditorCaretListener.caretMoved
              code: |2
                    @Override
                    public void caretMoved(CaretEvent event) {
                      Display.getDefault().asyncExec(() -> {
                        inputStatObs.forEach(c -> c.accept(InputMode.Selection));
                      });
                    }
          - id: EditorChangeListener.DocumentListener
            excert: "public class DocumentListener implements IDocumentListener {"
            children:
            - id: EditorChangeListener.DocumentListener.documentChanged
              code: |2
                    @Override
                    public void documentChanged(DocumentEvent event) {
                      Job.create("Update Input Stats", (mon) -> {
                        Display.getDefault().asyncExec(() -> {
                          inputStatObs.forEach(c -> c.accept(InputMode.Selection));
                          inputStatObs.forEach(c -> c.accept(InputMode.Converter));
                        });
                      }).schedule(1000);
                    }
            - id: EditorChangeListener.DocumentListener.documentAboutToBeChanged
              code: |2
                    @Override
                    public void documentAboutToBeChanged(DocumentEvent event) {
                    }
          - id: EditorChangeListener.SelectionListener
            excert: "public class SelectionListener implements ISelectionChangedListener {"
            children:
            - id: EditorChangeListener.SelectionListener.selectionChanged
              code: |2
                    @Override
                    public void selectionChanged(SelectionChangedEvent event) {
                      Display.getDefault().asyncExec(() -> inputStatObs.forEach(c -> c.accept(InputMode.Selection)));
                    }
          - id: EditorChangeListener.TextChangeListener
            excert: "public class TextChangeListener implements ITextListener {"
            children:
            - id: EditorChangeListener.TextChangeListener.textChanged
              code: |2
                    @Override
                    public void textChanged(TextEvent event) {
                      Display.getDefault().asyncExec(() -> {
                        inputStatObs.forEach(c -> c.accept(InputMode.Selection));
                        inputStatObs.forEach(c -> c.accept(InputMode.Converter));
                      });
                    }
```
/answer a47e-16-15 allow
Thinking:
Die Struktur steht, und als Nächstes lege ich die Adapter-Methode, zwei Commands und zwei Hilfsklassen an.


ReasoningToken: 7448
Control Request:
```yaml
id: a47e-17-0
tool: ast_edit
arguments:
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
    id: IIncludeAdapter.searchMatches
    position: after
    source: |2

        /**
         * {@code [include editor]()} and {@code [include cursor](n)}: a snapshot of the
         * active text editor, or {@code null} if there is none.
         */
        default EditorState activeEditor() {
          return null;
        }

        /**
         * Snapshot of an editor: absolute {@code path} (may be {@code null}), the full
         * {@code content} and the selection as document offset and length (a cursor
         * has length 0).
         */
        record EditorState(String path, String content, int selectionOffset, int selectionLength) {
        }
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
    id: IncludeAdapter.searchMatches
    position: after
    source: |2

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
    addImport:
    - import org.eclipse.jface.text.ITextSelection;
    - import org.eclipse.jface.viewers.ISelectionProvider;
    - import org.eclipse.ui.texteditor.IDocumentProvider;
    - import org.eclipse.ui.texteditor.ITextEditor;
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/TextLines.java
    source: |
      package xy.ai.conscious.commands.include;

      import java.util.Arrays;

      /** Line index of a text; line numbers handed out are 1-based, offsets are 0-based. */
      final class TextLines {
        private final String text;
        private final int[] starts;

        TextLines(String text) {
          this.text = text;
          int count = 1;
          for (int i = 0; i < text.length(); i++) if (endsLine(i))
            count++;
          starts = new int[count];
          int index = 1;
          for (int i = 0; i < text.length(); i++) if (endsLine(i))
            starts[index++] = i + 1;
        }

        private boolean endsLine(int i) {
          char c = text.charAt(i);
          return c == '\n' || (c == '\r' && (i + 1 >= text.length() || text.charAt(i + 1) != '\n'));
        }

        /** Number of lines; a trailing line delimiter does not start another line. */
        int count() {
          if (text.isEmpty())
            return 0;
          return starts.length - (starts[starts.length - 1] == text.length() ? 1 : 0);
        }

        /** Zero-based index of the line containing {@code offset}. */
        int lineOf(int offset) {
          int index = Arrays.binarySearch(starts, offset);
          return index >= 0 ? index : -index - 2;
        }

        int start(int line) {
          return starts[line];
        }

        /** Offset after the line delimiter. */
        int end(int line) {
          return line + 1 < starts.length ? starts[line + 1] : text.length();
        }

        /** Offset of the line delimiter. */
        int contentEnd(int line) {
          int end = end(line);
          if (end > starts[line] && text.charAt(end - 1) == '\n')
            end--;
          if (end > starts[line] && text.charAt(end - 1) == '\r')
            end--;
          return end;
        }

        /** Complete lines {@code first..last} (zero-based, inclusive), each prefixed with its number. */
        String numberedLines(int first, int last) {
          StringBuilder sb = new StringBuilder();
          for (int line = first; line <= last; line++) sb.append(line + 1).append(": ").append(text, starts[line], contentEnd(line)).append('\n');
          return sb.toString();
        }

        /** The characters {@code [from, to)}, split into lines that are prefixed with their number. */
        String numberedRange(int from, int to) {
          StringBuilder sb = new StringBuilder();
          int pos = from;
          while (pos < to) {
            int line = lineOf(pos);
            int lineEnd = Math.max(pos, Math.min(contentEnd(line), to));
            sb.append(line + 1).append(": ").append(text, pos, lineEnd).append('\n');
            pos = end(line);
          }
          return sb.toString();
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/EditorBlocks.java
    source: |
      package xy.ai.conscious.commands.include;

      import java.util.List;

      final class EditorBlocks {

        private EditorBlocks() {
        }

        /** File name and meta lines followed by {@code body} in a fenced markdown block. */
        static String block(String file, List<String> meta, String body) {
          String fence = fence(body);
          StringBuilder sb = new StringBuilder("File: ").append(file == null ? "unknown" : file).append('\n');
          for (String line : meta) sb.append(line).append('\n');
          sb.append(fence).append('\n').append(body);
          if (!body.isEmpty() && !body.endsWith("\n"))
            sb.append('\n');
          return sb.append(fence).append('\n').toString();
        }

        private static String fence(String body) {
          int longest = 0;
          int run = 0;
          for (int i = 0; i < body.length(); i++) {
            run = body.charAt(i) == '`' ? run + 1 : 0;
            longest = Math.max(longest, run);
          }
          return "`".repeat(Math.max(3, longest + 1));
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/EditorIncludeCommand.java
    source: |
      package xy.ai.conscious.commands.include;

      import java.nio.charset.StandardCharsets;
      import java.nio.file.Path;
      import java.util.List;
      import xy.ai.conscious.harness.IIncludeAdapter;
      import xy.ai.conscious.harness.ISessionIncludeProcessor;
      import xy.ai.conscious.harness.Role;
      import xy.ai.conscious.harness.SessionCallbacks;

      public class EditorIncludeCommand<M> extends AdapterIncludeCommand<M> {

        public EditorIncludeCommand(IIncludeAdapter adapter) {
          super(adapter);
        }

        @Override
        public String kind() {
          return "editor";
        }

        @Override
        public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
          IIncludeAdapter.EditorState state = requireAdapter().activeEditor();
          if (state == null)
            return;
          String content = state.content() == null ? "" : state.content();
          int bytes = content.getBytes(StandardCharsets.UTF_8).length;
          String meta = "Size: " + bytes + " bytes, " + new TextLines(content).count() + " lines";
          out.add(call.message(Role.User, EditorBlocks.block(state.path(), List.of(meta), content).strip()));
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/CursorIncludeCommand.java
    source: |
      package xy.ai.conscious.commands.include;

      import java.nio.file.Path;
      import java.util.List;
      import xy.ai.conscious.harness.IIncludeAdapter;
      import xy.ai.conscious.harness.ISessionIncludeProcessor;
      import xy.ai.conscious.harness.Role;
      import xy.ai.conscious.harness.SessionCallbacks;

      public class CursorIncludeCommand<M> extends AdapterIncludeCommand<M> {

        public CursorIncludeCommand(IIncludeAdapter adapter) {
          super(adapter);
        }

        @Override
        public String kind() {
          return "cursor";
        }

        @Override
        public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
          IIncludeAdapter.EditorState state = requireAdapter().activeEditor();
          if (state == null)
            return;
          int context = contextLength(arg);
          String text = state.content() == null ? "" : state.content();
          TextLines lines = new TextLines(text);
          int start = Math.min(Math.max(state.selectionOffset(), 0), text.length());
          int end = Math.min(start + Math.max(state.selectionLength(), 0), text.length());
          boolean selection = end > start;
          int firstLine = lines.lineOf(start);
          int lastLine = selection ? lines.lineOf(end - 1) : firstLine;
          int blockStart = lines.start(firstLine);
          int blockEnd = lines.end(lastLine);
          String target = selection ? "selection" : "cursor";
          String path = state.path();
          StringBuilder sb = new StringBuilder();

          int prefixStart = Math.max(0, blockStart - context);
          if (context > 0 && prefixStart < blockStart) {
            String meta = "Context before " + target + ": starts at line " + (lines.lineOf(prefixStart) + 1) + ", document offset " + prefixStart;
            sb.append(EditorBlocks.block(path, List.of(meta), lines.numberedRange(prefixStart, blockStart))).append('\n');
          }

          List<String> meta;
          if (selection) {
            int endCharacter = Math.min(end - lines.start(lastLine), lines.contentEnd(lastLine) - lines.start(lastLine));
            meta = List.of("Selection start: line " + (firstLine + 1) + ", character offset " + (start - blockStart), "Selection end: line " + (lastLine + 1) + ", character offset " + endCharacter, "Selection document offsets: " + start + " to " + end + " (end exclusive)");
          } else
            meta = List.of("Cursor: line " + (firstLine + 1) + ", character offset " + (start - blockStart) + ", document offset " + start);
          sb.append(EditorBlocks.block(path, meta, lines.numberedLines(firstLine, lastLine)));

          int postfixEnd = (int) Math.min((long) text.length(), (long) blockEnd + context);
          if (context > 0 && blockEnd < postfixEnd) {
            String postMeta = "Context after " + target + ": ends at line " + (lines.lineOf(postfixEnd - 1) + 1) + ", document offset " + (postfixEnd - 1);
            sb.append('\n').append(EditorBlocks.block(path, List.of(postMeta), lines.numberedRange(blockEnd, postfixEnd)));
          }
          out.add(call.message(Role.User, sb.toString().strip()));
        }

        private static int contextLength(String arg) {
          String value = arg == null ? "" : arg.strip();
          if (value.isEmpty())
            return 0;
          try {
            return Math.max(0, Integer.parseInt(value));
          } catch (NumberFormatException e) {
            throw new IllegalArgumentException("Invalid context length in [include cursor]: " + value, e);
          }
        }
      }
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
    id: IncludeCommandRegistry.IncludeCommandRegistry
    old_text: |2
          register(new FileIncludeCommand<>(adapter));
    new_text: |2
          register(new FileIncludeCommand<>(adapter));
          register(new EditorIncludeCommand<>(adapter));
          register(new CursorIncludeCommand<>(adapter));
  - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest/IncludeSyntax.java
    id: IncludeSyntax.ahtQiD|BlRn6b
    old_text: "\"search\", Argument.FIXED);"
    new_text: "\"search\", Argument.FIXED, \"editor\", Argument.FIXED, \"cursor\", Argument.FIXED);"
  reason: "Adapter-Schnittstelle erweitern, zwei neue Include-Commands und Hilfsklassen anlegen, Registry/Completion/IncludeAdapter anpassen"
```
/answer a47e-17-0 allow
Control Request:
```yaml
id: a47e-18-17
result:
  structuredContent:
    create:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/TextLines.java
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/EditorBlocks.java
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/EditorIncludeCommand.java
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/CursorIncludeCommand.java
    insert:
      results:
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/IncludeAdapter.java
        id: IncludeAdapter.searchMatches
        inserted: 2
        ids:
        - IncludeAdapter.activeEditor
        - IncludeAdapter.readActiveEditor
        imports:
          added:
          - import org.eclipse.jface.text.ITextSelection;
          - import org.eclipse.jface.viewers.ISelectionProvider;
          - import org.eclipse.ui.texteditor.IDocumentProvider;
          - import org.eclipse.ui.texteditor.ITextEditor;
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
        id: IIncludeAdapter.searchMatches
        error: "invalid member declarations: (line 6,col 3) 'default' is not allowed here."
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/commands/include/IncludeCommandRegistry.java
        id: IncludeCommandRegistry.IncludeCommandRegistry
      - path: /home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/suggest/IncludeSyntax.java
        id: IncludeSyntax.ahtQiD|BlRn6b
        new_id: IncludeSyntax.ahtQiD|X8uoEA
```
/answer a47e-18-17 allow
Text:
 Das Einfügen in `IIncludeAdapter` ist fehlgeschlagen, weil der Parser `default` an dieser Stelle nicht akzeptiert hat. Ich füge den Code deshalb über einen Block-Edit ein.
ReasoningToken: 200
Control Request:
```yaml
id: a47e-19-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
    id: IIncludeAdapter.searchMatches
    old_text: '  List<Match> searchMatches();'
    new_text: |2-
        List<Match> searchMatches();

        /**
         * {@code [include editor]()} and {@code [include cursor](n)}: a snapshot of the
         * active text editor, or {@code null} if there is none.
         */
        default EditorState activeEditor() {
          return null;
        }

        /**
         * Snapshot of an editor: absolute {@code path} (may be {@code null}), the full
         * {@code content} and the selection as document offset and length (a cursor
         * has length 0).
         */
        record EditorState(String path, String content, int selectionOffset, int selectionLength) {
        }
  reason: Default-Methode und Record per Block-Edit in IIncludeAdapter einfügen
```
/answer a47e-19-0 allow
Control Request:
```yaml
id: a47e-1a-19
result:
  structuredContent:
    edit_block:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
        id: IIncludeAdapter.searchMatches
        error: "invalid member declarations: (line 7,col 3) 'default' is not allowed here."
```
/answer a47e-1a-19 allow
ReasoningToken: 164
Control Request:
```yaml
id: a47e-1b-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/harness/IIncludeAdapter.java
    id: IIncludeAdapter
    old_text: '  List<Match> searchMatches();'
    new_text: |2-
        List<Match> searchMatches();

        /**
         * {@code [include editor]()} and {@code [include cursor](n)}: a snapshot of the
         * active text editor, or {@code null} if there is none.
         */
        default EditorState activeEditor() {
          return null;
        }

        /**
         * Snapshot of an editor: absolute {@code path} (may be {@code null}), the full
         * {@code content} and the selection as document offset and length (a cursor
         * has length 0).
         */
        record EditorState(String path, String content, int selectionOffset, int selectionLength) {
        }
  reason: Gleiche Änderung auf Ebene des Interface-Knotens versuchen
```
/answer a47e-1b-0 allow
Text:
 Das hat funktioniert. Jetzt starte ich den Build und die Tests, um alles zu prüfen.
Control Request:
```yaml
id: a47e-1c-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/
    id: runBuild
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Gesamtbuild des Workbench-Projekts prüfen
```
/answer a47e-1c-0 allow
Control Request:
```yaml
id: a47e-1d-1c
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (469 classes in /home/user/xyan/xy.ai.workbench/.bin)
    - index: 1
      stdout: |
        OK: 106 tests passed
```
/answer a47e-1d-1c allow
Result Stats: id=e07ec6a7-fa94-4ff7-992c-8121fec63c93, total: 80104, in: 26, out: 21196, read: 391185, write: 58882, start: 1798276070401, end: 1798276080501, time: 10023, total: 217859, control: 77, recv: 280
Beide neuen Include-Commands sind angelegt und registriert. Der Build läuft durch, und die 106 bestehenden Connector-Tests laufen grün. Ich habe die neuen Commands nicht getestet, weil du Tests nur auf Aufforderung wolltest. Gegen einen echten Editor habe ich sie ebenfalls nicht ausgeführt.

**Neue Dateien** (`connector/src/xy/ai/conscious/commands/include/`)
- `EditorIncludeCommand` ist `[include editor]()`. Die Ausgabe ist eine Meldung mit `File: <absoluter Pfad>`, `Size: N bytes, M lines` und dem Inhalt in einem Markdown-Block ohne Zeilennummern.
- `CursorIncludeCommand` ist `[include cursor](n)` mit optionalem `n`.
  - Block 2 (Cursorzeile oder Selektion) kommt immer.
  - Prefix und Postfix erscheinen nur, wenn `n` angegeben ist und es davor bzw. danach Text gibt.
  - Alle Zeilen sind als `523: Inhalt` nummeriert.
- `TextLines` und `EditorBlocks` sind Hilfsklassen für Zeilenindex und Block-Formatierung.
- `EditorBlocks` wählt den Fence länger als jede Backtick-Folge im Inhalt, damit Dateien mit ``` den Block nicht aufbrechen.

**Geänderte Dateien**
- `IIncludeAdapter` hat jetzt `activeEditor()` und das Record `EditorState(path, content, selectionOffset, selectionLength)`. Die Methode ist `default` und liefert `null`, damit bestehende Adapter wie der im Test weiter kompilieren.
- `IncludeAdapter` (Workbench) liefert den Zustand aus dem letzten Text-Editor des `ActiveEditorListener`. Das Lesen läuft per `syncExec` im UI-Thread.
- `IncludeCommandRegistry` registriert die beiden Commands.
- `IncludeSyntax` kennt `editor` und `cursor` als Kinds ohne Pfadvorschläge.

**Verhalten**
- Beide Commands erzeugen eine User Message über `call.message(Role.User, …)`, wie `ContextPromptIncludeCommand`, und kein Tool Result.
- Ohne aktiven Editor passiert nichts, genau wie bei `file` mit unbekanntem Pfad.
- Ein nicht numerischer Wert für `n` löst eine `IllegalArgumentException` aus.
- Zeilennummern zählen ab 1, Zeichen- und Dokument-Offsets ab 0.
- Die Dateigröße sind die UTF-8-Bytes des Editor-Inhalts. Bei ungespeicherten Änderungen weicht sie also von der Datei auf der Platte ab.

**Meine Auslegungen**
- **Kontextblöcke:** Prefix und Postfix schließen direkt an die vollständig ausgegebene Cursorzeile bzw. die Selektionszeilen an. Sie wiederholen diese Zeilen also nicht. Dadurch können sie leicht von den `n` Zeichen ab Cursorposition abweichen. Der Prefix kann in der Zeilenmitte beginnen und der Postfix in der Zeilenmitte enden.
- **Selektion:** Endet sie genau am Anfang einer Zeile, wird diese Zeile nicht mit ausgegeben. Das Selektionsende wird dann an der letzten selektierten Zeile gemeldet.
- **Editor:** "Aktiver Editor" ist der zuletzt aktive Text-Editor. Das ist derselbe, den die bestehenden Selektions-Features nutzen. Dazu zählt auch der Editor innerhalb eines AI-Session-Editors.

Soll ich Unit-Tests für `TextLines`, `EditorIncludeCommand` und `CursorIncludeCommand` anlegen?
Ja lege noch tests an
SystemInit:  id=e07ec6a7-fa94-4ff7-992c-8121fec63c93, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 28
Control Request:
```yaml
id: a47e-1e-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/FileIncludeByteRangeTest.java
    regexp: .
  reason: Bestehenden Include-Test als Vorlage für Konventionen lesen
```
/answer a47e-1e-0 allow
Control Request:
```yaml
id: a47e-1f-1e
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/harness/FileIncludeByteRangeTest.java
        nodes:
        - id: BUE99p|ZSHZNK
          code: |
            import static org.junit.jupiter.api.Assertions.assertEquals;
            import static org.junit.jupiter.api.Assertions.assertThrows;
            import static org.junit.jupiter.api.Assertions.assertTrue;
            import java.util.ArrayList;
            import java.util.List;
            import java.util.Map;
            import org.junit.jupiter.api.Test;
        - id: FileIncludeByteRangeTest
          excert: "class FileIncludeByteRangeTest {"
          children:
          - id: FileIncludeByteRangeTest.BrKp6d|lhmc6R
            code: |2
                private static final String CONTENT = "Aä😀Z";
                private static final SessionCallbacks<ToolResult> CALLBACKS = new SessionCallbacks<>() {

                  @Override
                  public ToolResult message(Role role, String text) {
                    throw new AssertionError("Unexpected text message: " + text);
                  }

                  @Override
                  public ToolResult toolResult(ToolResult result) {
                    return result;
                  }
                };
                private final IIncludeAdapter adapter = new TestIncludeAdapter();
                private final SessionProcessor<ToolResult> processor = new SessionProcessor<>(adapter);
          - id: FileIncludeByteRangeTest.selectsBytesWithAnExclusiveEnd
            code: |2
                @Test
                void selectsBytesWithAnExclusiveEnd() {
                  List<ToolResult> results = process("[include file](notes.txt:0-1) [include file](notes.txt:1-7)");
                  assertEquals(List.of("A", "ä😀"), results.stream().map(result -> result.content).toList());
                  assertEquals(List.of("notes.txt", "notes.txt"), results.stream().map(result -> result.id).toList());
                }
          - id: FileIncludeByteRangeTest.decodesOnlyTheSelectedBytes
            code: |2
                @Test
                void decodesOnlyTheSelectedBytes() {
                  assertEquals("\uFFFD", process("[include file](notes.txt:2-3)").get(0).content);
                }
          - id: FileIncludeByteRangeTest.handlesQuotedPathsAndColons
            code: |2
                @Test
                void handlesQuotedPathsAndColons() {
                  List<ToolResult> results = process("[include file](`dir:a b.txt`:7-8) [include file](`literal:1-2`)");
                  assertEquals(List.of("dir:a b.txt", "literal:1-2"), results.stream().map(result -> result.id).toList());
                  assertEquals(List.of("Z", "literal filename"), results.stream().map(result -> result.content).toList());
                }
          - id: FileIncludeByteRangeTest.stillIncludesWholeFilesAndLeavesTheFilesCommandUnchanged
            code: |2
                @Test
                void stillIncludesWholeFilesAndLeavesTheFilesCommandUnchanged() {
                  List<ToolResult> results = process("[include file](notes.txt) [include files](dir:1-2)");
                  assertEquals(List.of(CONTENT, "directory entry"), results.stream().map(result -> result.content).toList());
                }
          - id: FileIncludeByteRangeTest.stopsAtEndOfFileAndAcceptsEmptyRanges
            code: |2
                @Test
                void stopsAtEndOfFileAndAcceptsEmptyRanges() {
                  List<ToolResult> results = process("[include file](notes.txt:7-100) [include file](notes.txt:6-6) [include file](notes.txt:100-101)");
                  assertEquals(List.of("Z", "", ""), results.stream().map(result -> result.content).toList());
                }
          - id: FileIncludeByteRangeTest.missingFileStillProducesNoResult
            code: |2
                @Test
                void missingFileStillProducesNoResult() {
                  assertTrue(process("[include file](missing.txt:0-3)").isEmpty());
                }
          - id: FileIncludeByteRangeTest.rejectsInvalidByteRanges
            code: |2
                @Test
                void rejectsInvalidByteRanges() {
                  for (String range : List.of("7-1", "-1-2", "1--2", "0-9223372036854775808")) {
                    assertThrows(IllegalArgumentException.class, () -> process("[include file](notes.txt:" + range + ")"), range);
                  }
                }
          - id: FileIncludeByteRangeTest.standaloneIncludeProcessorAlsoExpandsByteRanges
            code: |2
                @Test
                void standaloneIncludeProcessorAlsoExpandsByteRanges() {
                  IncludeProcessor<ToolResult> includes = new IncludeProcessor<>(adapter);
                  List<ToolResult> results = new ArrayList<>();
                  includes.processText("[include file](notes.txt:3-7)", List.of(), CALLBACKS, results, includes);
                  assertEquals(List.of("😀"), results.stream().map(result -> result.content).toList());
                }
          - id: FileIncludeByteRangeTest.requestCallbacksCanIncludeFilesWithoutAPrecedingToolCall
            code: |2
                @Test
                void requestCallbacksCanIncludeFilesWithoutAPrecedingToolCall() {
                  SessionCallbacks.Request<String> callbacks = new SessionCallbacks.Request<>() {

                    @Override
                    public String message(Role role, String text) {
                      assertEquals(Role.User, role);
                      return text;
                    }
                  };
                  ToolResult expected = new ToolResult("notes.txt", "ä");
                  SessionProcessor<String> requestProcessor = new SessionProcessor<>(adapter);
                  assertEquals(List.of(SessionRenderer.toolResult(expected)), requestProcessor.process("[include file](notes.txt:1-3)", true, null, callbacks));
                  callbacks.assertFullfilledTool();
                  assertThrows(IllegalStateException.class, () -> callbacks.toolResult(expected));
                }
          - id: FileIncludeByteRangeTest.process
            code: |2
                private List<ToolResult> process(String prompt) {
                  return processor.process(prompt, true, null, CALLBACKS);
                }
          - id: FileIncludeByteRangeTest.TestIncludeAdapter
            excert: "private static final class TestIncludeAdapter implements IIncludeAdapter {"
            children:
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.1sPT0b|uOXWqO
              code: |2
                    private final Map<String, String> contents = Map.of("notes.txt", CONTENT, "dir:a b.txt", CONTENT, "literal:1-2", "literal filename");
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.file
              code: |2
                    @Override
                    public String file(String path) {
                      return contents.get(path);
                    }
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.files
              code: |2
                    @Override
                    public List<Entry> files(String arg) {
                      assertEquals("dir:1-2", arg);
                      return List.of(new Entry("entry.txt", "directory entry"));
                    }
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.contextPrompt
              code: |2
                    @Override
                    public String contextPrompt(String dir) {
                      throw new UnsupportedOperationException();
                    }
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.selectedDirectories
              code: |2
                    @Override
                    public List<Entry> selectedDirectories() {
                      throw new UnsupportedOperationException();
                    }
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.searchFiles
              code: |2
                    @Override
                    public List<Entry> searchFiles() {
                      throw new UnsupportedOperationException();
                    }
            - id: FileIncludeByteRangeTest.TestIncludeAdapter.searchMatches
              code: |2
                    @Override
                    public List<Match> searchMatches() {
                      throw new UnsupportedOperationException();
                    }
```
/answer a47e-1f-1e allow
Control Request:
```yaml
id: a47e-20-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/commands/include/EditorIncludeSupport.java
    source: |
      package xy.ai.conscious.commands.include;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import java.util.ArrayList;
      import java.util.List;
      import java.util.function.Function;
      import xy.ai.conscious.harness.IIncludeAdapter;
      import xy.ai.conscious.harness.Role;
      import xy.ai.conscious.harness.SessionCallbacks;

      final class EditorIncludeSupport {
        private static final SessionCallbacks<String> CALLBACKS = new SessionCallbacks<>() {

          @Override
          public String message(Role role, String text) {
            assertEquals(Role.User, role);
            return text;
          }
        };

        private EditorIncludeSupport() {
        }

        static List<String> run(Function<IIncludeAdapter, IIncludeCommand<String>> factory, IIncludeAdapter.EditorState state, String arg) {
          List<String> out = new ArrayList<>();
          factory.apply(new StateAdapter(state)).execute(arg, List.of(), CALLBACKS, out, null);
          return out;
        }

        private record StateAdapter(IIncludeAdapter.EditorState state) implements IIncludeAdapter {

          @Override
          public IIncludeAdapter.EditorState activeEditor() {
            return state;
          }

          @Override
          public String contextPrompt(String dir) {
            throw new UnsupportedOperationException();
          }

          @Override
          public List<Entry> files(String arg) {
            throw new UnsupportedOperationException();
          }

          @Override
          public List<Entry> selectedDirectories() {
            throw new UnsupportedOperationException();
          }

          @Override
          public String file(String path) {
            throw new UnsupportedOperationException();
          }

          @Override
          public List<Entry> searchFiles() {
            throw new UnsupportedOperationException();
          }

          @Override
          public List<Match> searchMatches() {
            throw new UnsupportedOperationException();
          }
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/commands/include/TextLinesTest.java
    source: |
      package xy.ai.conscious.commands.include;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import org.junit.jupiter.api.Test;

      class TextLinesTest {

        @Test
        void countsLinesWithoutCountingATrailingDelimiter() {
          assertEquals(0, new TextLines("").count());
          assertEquals(1, new TextLines("a").count());
          assertEquals(1, new TextLines("a\n").count());
          assertEquals(2, new TextLines("a\nb").count());
          assertEquals(3, new TextLines("a\r\nb\rc").count());
        }

        @Test
        void mapsOffsetsToLines() {
          TextLines lines = new TextLines("alpha\nbeta\ngamma\n");
          assertEquals(0, lines.lineOf(0));
          assertEquals(0, lines.lineOf(5));
          assertEquals(1, lines.lineOf(6));
          assertEquals(2, lines.lineOf(16));
          assertEquals(3, lines.lineOf(17));
        }

        @Test
        void exposesLineBoundariesForAllDelimiterKinds() {
          TextLines lines = new TextLines("a\r\nbc\rd\ne");
          assertEquals(0, lines.start(0));
          assertEquals(1, lines.contentEnd(0));
          assertEquals(3, lines.end(0));
          assertEquals(3, lines.start(1));
          assertEquals(5, lines.contentEnd(1));
          assertEquals(6, lines.end(1));
          assertEquals("d", "a\r\nbc\rd\ne".substring(lines.start(2), lines.contentEnd(2)));
          assertEquals(9, lines.end(3));
        }

        @Test
        void numbersCompleteLinesIncludingEmptyOnes() {
          TextLines lines = new TextLines("a\n\nb\n");
          assertEquals("1: a\n2: \n3: b\n4: \n", lines.numberedLines(0, 3));
          assertEquals("2: \n3: b\n", lines.numberedLines(1, 2));
        }

        @Test
        void numbersPartialRangesWithTheNumberOfTheirLine() {
          TextLines lines = new TextLines("alpha\nbeta\ngamma\n");
          assertEquals("1: ha\n2: be\n", lines.numberedRange(3, 8));
          assertEquals("2: eta\n3: gam\n", lines.numberedRange(7, 14));
          assertEquals("", lines.numberedRange(4, 4));
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/commands/include/EditorIncludeCommandTest.java
    source: |
      package xy.ai.conscious.commands.include;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertTrue;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import xy.ai.conscious.harness.IIncludeAdapter.EditorState;

      class EditorIncludeCommandTest {

        private static List<String> run(EditorState state) {
          return EditorIncludeSupport.run(EditorIncludeCommand::new, state, "");
        }

        @Test
        void kindIsEditor() {
          assertEquals("editor", new EditorIncludeCommand<String>(null).kind());
        }

        @Test
        void includesMetaInformationAndUnnumberedContent() {
          List<String> out = run(new EditorState("/tmp/a.txt", "one\ntwo\n", 0, 0));
          assertEquals(List.of("File: /tmp/a.txt\nSize: 8 bytes, 2 lines\n```\none\ntwo\n```"), out);
        }

        @Test
        void measuresTheSizeInUtf8BytesAndTerminatesTheLastLine() {
          List<String> out = run(new EditorState("/tmp/a.txt", "ä\nb", 0, 0));
          assertEquals(List.of("File: /tmp/a.txt\nSize: 4 bytes, 2 lines\n```\nä\nb\n```"), out);
        }

        @Test
        void rendersAnEmptyFile() {
          assertEquals(List.of("File: /tmp/a.txt\nSize: 0 bytes, 0 lines\n```\n```"), run(new EditorState("/tmp/a.txt", "", 0, 0)));
        }

        @Test
        void usesALongerFenceThanTheContent() {
          List<String> out = run(new EditorState("/tmp/a.md", "```java\nx\n```\n", 0, 0));
          assertEquals(List.of("File: /tmp/a.md\nSize: 16 bytes, 3 lines\n````\n```java\nx\n```\n````"), out);
        }

        @Test
        void namesUnsavedEditorsUnknown() {
          assertTrue(run(new EditorState(null, "x", 0, 0)).get(0).startsWith("File: unknown\n"));
        }

        @Test
        void producesNothingWithoutActiveEditor() {
          assertTrue(run(null).isEmpty());
        }
      }
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/commands/include/CursorIncludeCommandTest.java
    source: |
      package xy.ai.conscious.commands.include;

      import static org.junit.jupiter.api.Assertions.assertEquals;
      import static org.junit.jupiter.api.Assertions.assertThrows;
      import static org.junit.jupiter.api.Assertions.assertTrue;
      import java.util.List;
      import org.junit.jupiter.api.Test;
      import xy.ai.conscious.harness.IIncludeAdapter.EditorState;

      class CursorIncludeCommandTest {
        private static final String FILE = "File: /tmp/a.txt\n";
        private static final String TEXT = "alpha\nbeta\ngamma\n";

        private static List<String> run(String text, int offset, int length, String arg) {
          return EditorIncludeSupport.run(CursorIncludeCommand::new, new EditorState("/tmp/a.txt", text, offset, length), arg);
        }

        @Test
        void kindIsCursor() {
          assertEquals("cursor", new CursorIncludeCommand<String>(null).kind());
        }

        @Test
        void includesTheCursorLineWithoutContextBlocks() {
          assertEquals(List.of(FILE + "Cursor: line 2, character offset 2, document offset 8\n```\n2: beta\n```"), run(TEXT, 8, 0, ""));
        }

        @Test
        void addsPrefixAndPostfixAroundTheCursorLine() {
          String expected = FILE + "Context before cursor: starts at line 1, document offset 3\n```\n1: ha\n```\n\n" + FILE + "Cursor: line 2, character offset 2, document offset 8\n```\n2: beta\n```\n\n" + FILE + "Context after cursor: ends at line 3, document offset 13\n```\n3: gam\n```";
          assertEquals(List.of(expected), run(TEXT, 8, 0, "3"));
        }

        @Test
        void omitsContextBlocksThatWouldBeEmpty() {
          String expected = FILE + "Cursor: line 1, character offset 0, document offset 0\n```\n1: alpha\n```\n\n" + FILE + "Context after cursor: ends at line 3, document offset 16\n```\n2: beta\n3: gamma\n```";
          assertEquals(List.of(expected), run(TEXT, 0, 0, " 100 "));
          String atEnd = run(TEXT, 17, 0, "100").get(0);
          assertTrue(atEnd.startsWith(FILE + "Context before cursor: starts at line 1, document offset 0\n"));
          assertTrue(atEnd.endsWith("Cursor: line 4, character offset 0, document offset 17\n```\n4: \n```"));
        }

        @Test
        void treatsZeroAsNoContext() {
          assertEquals(1, run(TEXT, 8, 0, "0").get(0).split("File: ").length - 1);
        }

        @Test
        void includesAllLinesOfASelection() {
          String expected = FILE + "Selection start: line 1, character offset 3\nSelection end: line 3, character offset 2\nSelection document offsets: 3 to 13 (end exclusive)\n```\n1: alpha\n2: beta\n3: gamma\n```";
          assertEquals(List.of(expected), run(TEXT, 3, 10, ""));
        }

        @Test
        void doesNotIncludeTheLineAfterASelectionEndingWithALineBreak() {
          String expected = FILE + "Selection start: line 2, character offset 0\nSelection end: line 2, character offset 4\nSelection document offsets: 6 to 11 (end exclusive)\n```\n2: beta\n```";
          assertEquals(List.of(expected), run(TEXT, 6, 5, ""));
        }

        @Test
        void placesContextAroundTheSelectedLines() {
          String out = run(TEXT, 6, 4, "2").get(0);
          assertTrue(out.contains("Context before selection: starts at line 1, document offset 4\n```\n1: a\n```"));
          assertTrue(out.contains("Context after selection: ends at line 3, document offset 12\n```\n3: ga\n```"));
        }

        @Test
        void handlesWindowsLineBreaks() {
          assertEquals(List.of(FILE + "Cursor: line 2, character offset 0, document offset 3\n```\n2: b\n```"), run("a\r\nb", 3, 0, ""));
          assertEquals(List.of(FILE + "Cursor: line 1, character offset 0, document offset 0\n```\n1: a\n```"), run("a\r\nb", 0, 0, ""));
        }

        @Test
        void clampsOutOfRangeSelections() {
          assertEquals(List.of(FILE + "Selection start: line 3, character offset 3\nSelection end: line 3, character offset 5\nSelection document offsets: 14 to 17 (end exclusive)\n```\n3: gamma\n```"), run(TEXT, 14, 99, ""));
        }

        @Test
        void rejectsAnInvalidContextLength() {
          assertThrows(IllegalArgumentException.class, () -> run(TEXT, 0, 0, "abc"));
        }

        @Test
        void producesNothingWithoutActiveEditor() {
          assertTrue(EditorIncludeSupport.run(CursorIncludeCommand::new, null, "5").isEmpty());
        }
      }
  reason: "Tests für TextLines, EditorIncludeCommand und CursorIncludeCommand samt gemeinsamem Test-Helfer anlegen"
```
/answer a47e-20-0 allow
ReasoningToken: 3046
Control Request:
```yaml
id: a47e-21-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Neue Tests ausführen
```
/answer a47e-21-0 allow
Control Request:
```yaml
id: a47e-22-21
result:
  structuredContent:
    results:
    - index: 0
      exit_code: 1
      stdout: |
        FAIL (exit 1): 1 failed, 129 passed - 0 errors, 0 warnings
        Failed tests:
          EditorIncludeCommandTest:usesALongerFenceThanTheContent() => org.opentest4j.AssertionFailedError: expected: <[File: /tmp/a.md
        Full details: /tmp/junit-test-dump-20261226-101313.log
```
/answer a47e-22-21 allow
Text:
 Der Fehler liegt in meiner Erwartung: Der Inhalt hat 14 Bytes, nicht 16. Ich korrigiere den Test.
ReasoningToken: 85
Control Request:
```yaml
id: a47e-23-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/test/xy/ai/conscious/commands/include/EditorIncludeCommandTest.java
    id: EditorIncludeCommandTest.usesALongerFenceThanTheContent
    old_text: "Size: 16 bytes, 3 lines"
    new_text: "Size: 14 bytes, 3 lines"
  reason: Falsche Byte-Erwartung im Fence-Test korrigieren
```
/answer a47e-23-0 allow
Control Request:
```yaml
id: a47e-24-0
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/connector
    id: runTests
  reason: Tests erneut ausführen
```
/answer a47e-24-0 allow
Control Request:
```yaml
id: a47e-25-24
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: 130 tests passed
```
/answer a47e-25-24 allow
Result Stats: id=e07ec6a7-fa94-4ff7-992c-8121fec63c93, total: 104799, in: 36, out: 31296, read: 720183, write: 73467, start: 1798276443508, end: 1798276449448, time: 5877, total: 366003, control: 63, recv: 158
Ich habe die Tests angelegt. Der Connector-Testlauf ist jetzt grün: 130 Tests bestehen, 24 davon sind neu. Beim ersten Lauf schlug ein Test fehl, weil ich die Byte-Anzahl falsch gezählt hatte. Die Erwartung ist korrigiert, am Code war nichts zu ändern.

Die Dateien liegen in `connector/test/xy/ai/conscious/commands/include/`:
- **`TextLinesTest`** (5 Tests) prüft das Zählen von Zeilen mit `\n`, `\r\n` und `\r`, die Abbildung von Offsets auf Zeilen und die Zeilengrenzen. Außerdem prüft er die nummerierte Ausgabe, auch für leere Zeilen und für Teilbereiche, die mitten in einer Zeile beginnen.
- **`EditorIncludeCommandTest`** (7 Tests) deckt diese Fälle ab:
  - Meta-Zeilen und Inhalt ohne Zeilennummern.
  - Größe in UTF-8-Bytes.
  - Leere Datei.
  - Längerer Fence, wenn der Inhalt selbst ``` enthält.
  - `File: unknown` ohne Pfad.
  - Keine Ausgabe ohne aktiven Editor.
- **`CursorIncludeCommandTest`** (12 Tests) deckt diese Fälle ab:
  - Cursorzeile ohne Kontext.
  - Prefix und Postfix.
  - Weggelassene leere Kontextblöcke am Dateianfang.
  - Cursor in der leeren letzten Zeile am Dateiende.
  - Kontextlänge 0.
  - Selektion über mehrere Zeilen.
  - Selektion, die mit einem Zeilenumbruch endet.
  - Kontext um eine Selektion.
  - CRLF.
  - Selektion über das Dateiende hinaus.
  - Ungültiger Parameter.
  - Kein Editor.
- **`EditorIncludeSupport`** ist ein gemeinsamer Helfer mit einem Test-Adapter und einem Callback, der prüft, dass Role.User verwendet wird.

Die Tests rufen die Commands direkt auf. Der `IncludeAdapter` im Workbench-Plugin (UI-Thread, Editor-Zugriff) ist damit nicht abgedeckt, dafür bräuchte es einen laufenden Eclipse-Workbench.
