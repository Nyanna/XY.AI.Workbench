package xy.ai.conscious.autoapprove.rules;

import java.util.Locale;
import java.util.Set;
import xy.ai.conscious.autoapprove.ApprovalContext;
import xy.ai.conscious.autoapprove.ApprovalItem;
import xy.ai.conscious.autoapprove.ApprovalItem.Kind;
import java.util.stream.Collectors;

/**
 * Holds the automatic approval of tool calls (not results) of the tools allowed
 * by {@link AllowedToolsRule} whose path arguments contain a protected file or
 * directory name.
 */
public class HoldProtectedPathRule implements IApprovalRule {
  public static final String ID = HoldProtectedPathRule.class.getSimpleName();
  public static final String PATH_FIELDS_SETTING = "pathFields";
  public static final String PATTERN_FIELDS_SETTING = "patternFields";
  public static final String NAMES_SETTING = "names";
  public static final String[] PATH_FIELDS = { "path", "paths", "directory", "file", "file_path", "filePath", "command" };
  public static final String[] PATTERN_FIELDS = { "include" };
  public static final String[] NAMES = { "commands.json", ".mcpcignore", ".gitignore" };
  private final RuleSettings defaults;

  public HoldProtectedPathRule() {
    this(Set.of(PATH_FIELDS), Set.of(PATTERN_FIELDS), Set.of(NAMES));
  }

  public HoldProtectedPathRule(Set<String> pathFields, Set<String> patternFields, Set<String> names) {
    this.defaults = //
    new RuleSettings().addStrings(PATH_FIELDS_SETTING, //
    pathFields.stream().sorted().toList()).addStrings(PATTERN_FIELDS_SETTING, //
    patternFields.stream().sorted().toList()).addStrings(NAMES_SETTING, names.stream().sorted().toList());
  }

  @Override
  public String id() {
    return ID;
  }

  @Override
  public RuleSettings getDefaultSetting() {
    return defaults.clone();
  }

  @Override
  public Vote vote(ApprovalContext ctx) {
    ApprovalItem item = ctx.item();
    if (item == null || item.tool() == null)
      return Vote.abstain();
    if (!ctx.settings(AllowedToolsRule.ID).getStringSet(AllowedToolsRule.TOOLS).contains(item.tool()))
      return Vote.abstain();
    if (item.kind() != Kind.ControlCall && item.kind() != Kind.ToolCall)
      return Vote.abstain();
    RuleSettings settings = ctx.settings(ID);
    Set<String> names = //
    settings.getStringSet(NAMES_SETTING).stream().map(//
    n -> n.trim().toLowerCase(Locale.ROOT)).filter(//
    n -> !n.isEmpty()).collect(Collectors.toSet());
    if (names.isEmpty())
      return Vote.abstain();
    for (String value : PathArguments.collect(item.arguments(), settings.getStringSet(PATH_FIELDS_SETTING))) {
      String name = protectedSegment(value, names);
      if (name != null)
        return Vote.hold("Protected file or directory: " + name + " (" + value + ")");
    }
    for (String value : PathArguments.collect(item.arguments(), settings.getStringSet(PATTERN_FIELDS_SETTING))) {
      String lower = value.toLowerCase(Locale.ROOT);
      for (String name : names) {
        if (lower.contains(name))
          return Vote.hold("Protected file or directory: " + name + " (" + value + ")");
      }
    }
    return Vote.abstain();
  }

  private static String protectedSegment(String path, Set<String> names) {
    for (String segment : path.split("[/\\\\]")) {
      String lower = segment.toLowerCase(Locale.ROOT);
      if (names.contains(lower))
        return lower;
    }
    return null;
  }
}
