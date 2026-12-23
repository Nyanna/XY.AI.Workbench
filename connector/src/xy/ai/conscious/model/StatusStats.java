package xy.ai.conscious.model;

import java.util.StringJoiner;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class StatusStats {
  private static final Pattern PATTERN = Pattern.compile("(?:^|,\\s*)(status|gnid|gcs)=([^,\\r\\n]*)");
  private static final Pattern ID = Pattern.compile("[^,\\s]+");
  private static final Pattern HASH = Pattern.compile("[0-9a-f]+");
  public String status;
  public String gnid;
  public String hash;

  public String print() {
    String value = status == null || status.isBlank() || !status.matches("[^,\\r\\n]+") ? null : status.strip();
    String id = valid(ID, gnid) ? gnid : null;
    String checksum = valid(HASH, hash) ? hash : null;
    if (value == null && id == null && checksum == null)
      return "";
    StringJoiner fields = new StringJoiner(", ");
    fields.add("status=" + (value == null ? "" : value));
    if (id != null)
      fields.add("gnid=" + id);
    if (checksum != null)
      fields.add("gcs=" + checksum);
    return fields.toString();
  }

  public static StatusStats fromString(String text) {
    if (text == null)
      return null;
    Matcher matcher = PATTERN.matcher(text);
    StatusStats stats = null;
    while (matcher.find()) {
      if (stats == null)
        stats = new StatusStats();
      String value = matcher.group(2).strip();
      switch(matcher.group(1)) {
        case "status" ->
          stats.status = value.isEmpty() ? null : value;
        case "gnid" ->
          stats.gnid = valid(ID, value) ? value : null;
        case "gcs" ->
          stats.hash = valid(HASH, value) ? value : null;
      }
    }
    return stats;
  }

  public void set(StatusStats stats) {
    status = stats.status;
    gnid = stats.gnid;
    hash = stats.hash;
  }

  private static boolean valid(Pattern pattern, String value) {
    return value != null && pattern.matcher(value).matches();
  }
}
