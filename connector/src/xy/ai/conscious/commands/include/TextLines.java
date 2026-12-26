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
