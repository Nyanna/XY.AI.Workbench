package xy.ai.workbench.view.explorer;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.runtime.IPath;
import org.eclipse.core.runtime.Path;
import java.nio.file.Files;
import java.util.Arrays;
import java.io.IOException;

/**
 * Determines whether a workspace resource is excluded by one or more
 * ".gitignore" files located between the project root and the resource itself,
 * applying the same precedence rules as Git (rules of a ".gitignore" file
 * closer to the resource, respectively lines further down within a file, take
 * precedence over earlier ones; "!" negates a previous match).
 */
public final class GitIgnoreFilter {

  private GitIgnoreFilter() {
  }
  static final String GITIGNORE = ".gitignore";
  private static final String GIT_DIRECTORY = ".git";
  private static final Map<String, CachedRules> CACHE = new HashMap<>();

  public static boolean isIgnored(IResource resource) {
    if (resource == null || resource.getType() == IResource.PROJECT)
      return false;
    IPath relativePath = resource.getProjectRelativePath();
    if (relativePath == null || relativePath.isEmpty())
      return false;
    String[] segments = relativePath.segments();
    if (GIT_DIRECTORY.equals(segments[0]))
      return true;
    List<List<GitIgnoreRule>> rulesPerLevel = new ArrayList<>();
    IContainer dir = resource.getProject();
    for (int i = 0; i < segments.length; i++) {
      rulesPerLevel.add(getRules(dir));
      if (i < segments.length - 1) {
        IResource child = dir.findMember(segments[i]);
        if (child instanceof IContainer)
          dir = (IContainer) child;
        else
          break;
      }
    }
    return matches(segments, resource instanceof IContainer, rulesPerLevel);
  }

  /**
   * File system variant for files outside of the workspace.
   *
   * @param base directory whose ".gitignore" is the outermost one evaluated, see
   *             {@link #findRepositoryRoot(Path)}
   */
  public static boolean isIgnored(java.nio.file.Path base, java.nio.file.Path path, boolean isDirectory) {
    if (!path.startsWith(base) || path.equals(base))
      return false;
    java.nio.file.Path relativePath = base.relativize(path);
    String[] segments = new String[relativePath.getNameCount()];
    for (int i = 0; i < segments.length; i++) segments[i] = relativePath.getName(i).toString();
    if (GIT_DIRECTORY.equals(segments[0]))
      return true;
    List<List<GitIgnoreRule>> rulesPerLevel = new ArrayList<>();
    java.nio.file.Path dir = base;
    for (String segment : segments) {
      rulesPerLevel.add(getRules(dir));
      dir = dir.resolve(segment);
    }
    return matches(segments, isDirectory, rulesPerLevel);
  }

  /**
   * @return the nearest directory containing ".git", starting with {@code start}, or {@code null}
   */
  public static java.nio.file.Path findRepositoryRoot(java.nio.file.Path start) {
    for (java.nio.file.Path dir = start; dir != null; dir = dir.getParent()) if (Files.exists(dir.resolve(GIT_DIRECTORY)))
      return dir;
    return null;
  }

  /**
   * @param rulesPerLevel rules of the ".gitignore" files of the base directory (index 0) and the
   *                      ancestors of the checked path below it; deeper rules override outer ones
   */
  private static boolean matches(String[] segments, boolean isDirectory, List<List<GitIgnoreRule>> rulesPerLevel) {
    boolean ignored = false;
    for (int i = 0; i < rulesPerLevel.size(); i++) {
      List<GitIgnoreRule> rules = rulesPerLevel.get(i);
      if (rules.isEmpty())
        continue;
      String path = String.join("/", Arrays.asList(segments).subList(i, segments.length));
      for (GitIgnoreRule rule : rules) if (rule.matches(path, isDirectory))
        ignored = !rule.isNegate();
    }
    return ignored;
  }

  private static List<GitIgnoreRule> getRules(IContainer dir) {
    IFile gitignore = dir.getFile(new Path(GITIGNORE));
    if (!gitignore.exists())
      return Collections.emptyList();
    return getCachedRules("ws:" + gitignore.getFullPath(), gitignore.getModificationStamp(), () -> {
      try (var in = gitignore.getContents()) {
        return in.readAllBytes();
      }
    });
  }

  private static List<GitIgnoreRule> getRules(java.nio.file.Path dir) {
    java.nio.file.Path gitignore = dir.resolve(GITIGNORE);
    long stamp;
    try {
      stamp = Files.getLastModifiedTime(gitignore).toMillis();
    } catch (IOException e) {
      return Collections.emptyList();
    }
    return getCachedRules("fs:" + gitignore, stamp, () -> Files.readAllBytes(gitignore));
  }

  private static List<GitIgnoreRule> getCachedRules(String key, long stamp, ContentReader reader) {
    synchronized (CACHE) {
      CachedRules cached = CACHE.get(key);
      if (cached != null && cached.stamp == stamp)
        return cached.rules;
      List<GitIgnoreRule> rules = parse(reader);
      CACHE.put(key, new CachedRules(stamp, rules));
      return rules;
    }
  }

  private static List<GitIgnoreRule> parse(ContentReader reader) {
    List<GitIgnoreRule> rules = new ArrayList<>();
    try {
      String content = new String(reader.read(), StandardCharsets.UTF_8);
      for (String line : content.split("\r?\n")) {
        GitIgnoreRule rule = GitIgnoreRule.parse(line);
        if (rule != null)
          rules.add(rule);
      }
    } catch (Exception e) {
      // unreadable ".gitignore" files are simply ignored
    }
    return rules;
  }

  @FunctionalInterface
  private interface ContentReader {

    byte[] read() throws Exception;
  }

  private static final class CachedRules {
    final long stamp;
    final List<GitIgnoreRule> rules;

    CachedRules(long stamp, List<GitIgnoreRule> rules) {
      this.stamp = stamp;
      this.rules = rules;
    }
  }
}
