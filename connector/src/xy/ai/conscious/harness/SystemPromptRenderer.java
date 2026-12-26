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
