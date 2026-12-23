package xy.ai.conscious.model;

import java.util.regex.Matcher;
import java.util.regex.Pattern;
import xy.ai.conscious.harness.Prompt;
import java.util.ArrayList;
import java.util.List;

public class AIAnswer {
  public static final String RESULT = "Result Stats: ";
  private static final Pattern ID_PATTERN = Pattern.compile("id=([^,]*), ");
  public final String id;
  public String sessionId;
  public final TokenStats stats = new TokenStats();
  public final TimeStats time = new TimeStats();
  public final StatusStats status = new StatusStats();
  public String answer = "";
  public String instructions = "";
  public final List<ModelMessage> messages = new ArrayList<>();
  public boolean showStats = true;
  /**
   * Distinguishes a reported zero from a missing cache-read metric.
   */
  public boolean hasResultCacheRead;
  /**
   * Prompt that produced this answer; null once no longer available
   */
  public Prompt prompt;

  public AIAnswer(String id) {
    this.id = id;
    this.sessionId = id;
  }

  @Override
  public String toString() {
    return String.format("AIAnswer [stats=%s]", stats);
  }

  public String print() {
    String line = String.format("%sid=%s, %s, %s", RESULT, sessionId, stats.print(), time.print());
    String statusBlock = status.print();
    return statusBlock.isEmpty() ? line : line + ", " + statusBlock;
  }

  public static AIAnswer fromString(String line) {
    if (line == null)
      return null;
    Matcher idMatcher = ID_PATTERN.matcher(line);
    if (!idMatcher.find())
      return null;
    String rest = line.substring(idMatcher.end());
    TokenStats stats = TokenStats.fromString(rest);
    if (stats == null)
      return null;
    AIAnswer ans = new AIAnswer(idMatcher.group(1));
    ans.stats.add(stats);
    ans.hasResultCacheRead = line.stripLeading().startsWith(RESULT);
    TimeStats t = TimeStats.fromString(rest);
    if (t != null)
      ans.time.add(t);
    StatusStats s = StatusStats.fromString(rest);
    if (s != null)
      ans.status.set(s);
    return ans;
  }
}
