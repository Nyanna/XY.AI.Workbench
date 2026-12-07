package xy.ai.conscious.model;

import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.HashSet;
import java.util.Set;

public class TokenStats {
  public long inputToken;
  public long outputToken;
  public long reasoningToken;
  public long totalToken;
  public long cacheRead;
  public long cacheCreate;
  private static final Pattern PATTERN = Pattern.compile("\\b(total|in|out|reason|read|write)\\s*:\\s*(-?\\d+)\\b");

  @Override
  public String toString() {
    return String.format("TokenStats [inputToken=%s, outputToken=%s, reasoningToken=%s, totalToken=%s, cacheRead=%s, cacheCreate=%s]", inputToken, outputToken, reasoningToken, totalToken, cacheRead, cacheCreate);
  }

  public String print() {
    StringBuilder result = new StringBuilder("total: ").append(totalToken);
    appendNonZero(result, "in", inputToken);
    appendNonZero(result, "out", outputToken);
    appendNonZero(result, "reason", reasoningToken);
    appendNonZero(result, "read", cacheRead);
    appendNonZero(result, "write", cacheCreate);
    return result.toString();
  }

  private static void appendNonZero(StringBuilder result, String name, long value) {
    if (value != 0)
      result.append(", ").append(name).append(": ").append(value);
  }

  public static TokenStats fromString(String s) {
    if (s == null)
      return null;
    Matcher matcher = PATTERN.matcher(s);
    TokenStats stats = null;
    // Later keys such as the time total of a result line must not overwrite the token values.
    Set<String> seen = new HashSet<>();
    while (matcher.find()) {
      if (!seen.add(matcher.group(1)))
        continue;
      if (stats == null)
        stats = new TokenStats();
      long value = Long.parseLong(matcher.group(2));
      switch(matcher.group(1)) {
        case "total":
          stats.totalToken = value;
          break;
        case "in":
          stats.inputToken = value;
          break;
        case "out":
          stats.outputToken = value;
          break;
        case "reason":
          stats.reasoningToken = value;
          break;
        case "read":
          stats.cacheRead = value;
          break;
        case "write":
          stats.cacheCreate = value;
          break;
      }
    }
    return stats;
  }

  public void add(TokenStats stats) {
    inputToken += stats.inputToken;
    outputToken += stats.outputToken;
    reasoningToken += stats.reasoningToken;
    totalToken += stats.totalToken;
    cacheRead += stats.cacheRead;
    cacheCreate += stats.cacheCreate;
  }
}
