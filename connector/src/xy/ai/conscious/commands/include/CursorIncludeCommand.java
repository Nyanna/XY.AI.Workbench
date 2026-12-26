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
