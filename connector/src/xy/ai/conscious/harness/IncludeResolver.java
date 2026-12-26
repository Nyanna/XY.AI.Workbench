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
