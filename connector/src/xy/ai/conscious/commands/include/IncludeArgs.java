package xy.ai.conscious.commands.include;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

class IncludeArgs {

  /**
   * Removes surrounding whitespace and a leading and trailing backtick, e.g. {@code `/home/user/ToolResult.java`}.
   */
  static String path(String arg) {
    String s = arg.strip();
    if (s.startsWith("`"))
      s = s.substring(1);
    if (s.endsWith("`"))
      s = s.substring(0, s.length() - 1);
    return s.strip();
  }
  private static final Pattern BYTE_RANGE = Pattern.compile("(.*):(-?[0-9]+)-(-?[0-9]+)");

  record FileTarget(String path, ByteRange range) {
  }

  record ByteRange(long start, int length) {
  }

  /**
   * Parses {@code path[:start-end]} with a zero-based, end-exclusive byte range.
   */
  static FileTarget fileTarget(String arg) {
    Matcher range = BYTE_RANGE.matcher(arg.strip());
    if (!range.matches())
      return new FileTarget(path(arg), null);
    String path = path(range.group(1));
    try {
      long start = Long.parseLong(range.group(2));
      long end = Long.parseLong(range.group(3));
      if (path.isEmpty() || start < 0 || end < start)
        throw new IllegalArgumentException("Invalid include byte range: " + arg);
      return new FileTarget(path, new ByteRange(start, Math.toIntExact(end - start)));
    } catch (NumberFormatException | ArithmeticException e) {
      throw new IllegalArgumentException("Invalid include byte range: " + arg, e);
    }
  }
}
