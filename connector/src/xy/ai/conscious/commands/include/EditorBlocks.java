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
