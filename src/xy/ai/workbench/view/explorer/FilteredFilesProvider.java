package xy.ai.workbench.view.explorer;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.FileSystems;
import java.nio.file.FileVisitResult;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.Path;
import java.nio.file.PathMatcher;
import java.nio.file.Paths;
import java.nio.file.SimpleFileVisitor;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Objects;
import java.util.Set;
import java.util.concurrent.atomic.AtomicBoolean;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.resources.IResourceDelta;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.IPath;
import org.eclipse.core.runtime.IProgressMonitor;
import org.eclipse.core.runtime.IStatus;
import org.eclipse.core.runtime.Status;
import org.eclipse.core.runtime.jobs.Job;
import org.eclipse.ui.IMemento;
import xy.ai.conscious.core.LOG;

/**
 * Lists all files below a set of absolute root directories (also outside the workspace) whose name
 * matches a glob pattern. The result is shown as a single directory node carrying the configured name.
 * Scanning runs in a background job; the content is cached until {@link #refresh()} or a relevant
 * workspace change.
 */
public class FilteredFilesProvider extends ExplorerProvider {
  public static final String TYPE = "filteredFiles";
  private static final String ATTR_NAME = "name";
  private static final String ATTR_PATTERN = "pattern";
  private static final String TAG_ROOT = "root";
  private static final String ATTR_PATH = "path";
  private static final Set<String> SKIPPED_DIRECTORIES = new HashSet<>(Arrays.asList(".git", ".metadata", "node_modules"));
  private static final long MAX_COUNTED_FILE_SIZE = 5L * 1024 * 1024;
  private static final String TODO_PREFIX = "- ";
  private final FilteredFilesGroup group = new FilteredFilesGroup(this);
  private volatile String name = "Filtered Files";
  private volatile String pattern = "";
  private volatile List<String> roots = Collections.emptyList();
  private volatile List<FilteredFileEntry> entries;
  private Job scanJob;
  /**
   * State of the Git ignore filter used by the current or last scan; guarded by {@code this}.
   */
  private boolean scanHideGitIgnored = true;

  public FilteredFilesProvider(String id) {
    super(id);
  }

  @Override
  public String getType() {
    return TYPE;
  }

  @Override
  public String getDisplayName() {
    return name + "  (Filtered Files: " + pattern + ")";
  }

  public String getName() {
    return name;
  }

  public void setName(String name) {
    this.name = name;
  }

  public String getPattern() {
    return pattern;
  }

  public void setPattern(String pattern) {
    if (!Objects.equals(this.pattern, pattern)) {
      this.pattern = pattern;
      invalidate();
    }
  }

  public List<String> getRoots() {
    return roots;
  }

  public void setRoots(List<String> roots) {
    if (!this.roots.equals(roots)) {
      this.roots = Collections.unmodifiableList(new ArrayList<>(roots));
      invalidate();
    }
  }

  public FilteredFilesGroup getGroup() {
    return group;
  }

  /**
   * @return an error message, or {@code null} if the pattern is valid
   */
  public static String validatePattern(String pattern) {
    if (pattern == null || pattern.trim().isEmpty())
      return "Name pattern must not be empty";
    try {
      return createMatchers(pattern).isEmpty() ? "Name pattern must not be empty" : null;
    } catch (IllegalArgumentException e) {
      return "Invalid name pattern: " + e.getMessage();
    }
  }

  /**
   * Comma separated globs, matched against the file name.
   */
  private static List<PathMatcher> createMatchers(String pattern) {
    List<PathMatcher> matchers = new ArrayList<>();
    for (String part : pattern.split(",")) {
      String glob = part.trim();
      if (!glob.isEmpty())
        matchers.add(FileSystems.getDefault().getPathMatcher("glob:" + glob));
    }
    return matchers;
  }

  private List<PathMatcher> matchersOrEmpty() {
    try {
      return createMatchers(pattern);
    } catch (IllegalArgumentException e) {
      return Collections.emptyList();
    }
  }

  private static boolean matches(List<PathMatcher> matchers, Path fileName) {
    for (PathMatcher matcher : matchers) if (matcher.matches(fileName))
      return true;
    return false;
  }

  @Override
  public Object[] getElements(Context context) {
    ensureScan(context.isHideGitIgnored());
    return new Object[] { group };
  }

  @Override
  public Object[] getChildren(Object parent, Context context) {
    List<FilteredFileEntry> current = entries;
    return group.equals(parent) && current != null ? current.toArray() : new Object[0];
  }

  @Override
  public boolean hasChildren(Object element) {
    return group.equals(element);
  }

  @Override
  public boolean owns(Object element) {
    return group.equals(element) || element instanceof FilteredFileEntry && group.equals(((FilteredFileEntry) element).getGroup());
  }

  @Override
  public long getTimeStamp(Object element) {
    return element instanceof FilteredFileEntry ? ((FilteredFileEntry) element).getLastModified() : 0;
  }

  /**
   * Rescans the roots; the previous content stays visible until the scan is finished.
   */
  public synchronized void refresh() {
    cancelScan();
    scheduleScan(scanHideGitIgnored);
  }

  public boolean isAffectedBy(IResourceDelta delta) {
    List<PathMatcher> matchers = matchersOrEmpty();
    List<Path> rootPaths = new ArrayList<>();
    for (String root : roots) {
      Path rootPath = toRootPath(root);
      if (rootPath != null)
        rootPaths.add(rootPath);
    }
    if (matchers.isEmpty() || rootPaths.isEmpty())
      return false;
    AtomicBoolean affected = new AtomicBoolean();
    try {
      delta.accept(child -> {
        if (affected.get())
          return false;
        IResource resource = child.getResource();
        if (resource.getType() != IResource.FILE)
          return true;
        boolean candidate = matches(matchers, Paths.get(resource.getName())) || GitIgnoreFilter.GITIGNORE.equals(resource.getName());
        if (isRelevantChange(child) && candidate && isBelowRoot(resource.getLocation(), rootPaths))
          affected.set(true);
        return false;
      });
    } catch (CoreException | InvalidPathException e) {
      LOG.info(e.getMessage(), e);
    }
    return affected.get();
  }

  private static boolean isRelevantChange(IResourceDelta delta) {
    return delta.getKind() != IResourceDelta.CHANGED || (delta.getFlags() & (IResourceDelta.CONTENT | IResourceDelta.REPLACED)) != 0;
  }

  private static boolean isBelowRoot(IPath location, List<Path> rootPaths) {
    if (location == null)
      return false;
    Path path = location.toFile().toPath();
    for (Path root : rootPaths) if (path.startsWith(root))
      return true;
    return false;
  }

  private static Path toRootPath(String root) {
    try {
      return Paths.get(root).toAbsolutePath().normalize();
    } catch (InvalidPathException e) {
      return null;
    }
  }

  /**
   * Scans if nothing is scanned yet or the Git ignore filter was toggled since the last scan.
   */
  private synchronized void ensureScan(boolean hideGitIgnored) {
    boolean upToDate = (entries != null || scanJob != null) && scanHideGitIgnored == hideGitIgnored;
    if (!upToDate) {
      cancelScan();
      scheduleScan(hideGitIgnored);
    }
  }

  private synchronized void invalidate() {
    cancelScan();
    entries = null;
  }

  private void cancelScan() {
    if (scanJob != null) {
      scanJob.cancel();
      scanJob = null;
    }
  }

  private void scheduleScan(boolean hideGitIgnored) {
    scanHideGitIgnored = hideGitIgnored;
    Job job = new Job("Scanning files for '" + name + "'") {

      @Override
      protected IStatus run(IProgressMonitor monitor) {
        List<FilteredFileEntry> result;
        try {
          result = scan(monitor, hideGitIgnored);
        } catch (RuntimeException e) {
          LOG.error(e.getMessage(), e);
          result = Collections.emptyList();
        }
        if (monitor.isCanceled() || !publish(this, result))
          return Status.CANCEL_STATUS;
        fireChanged();
        return Status.OK_STATUS;
      }
    };
    job.setSystem(true);
    scanJob = job;
    job.schedule();
  }

  private synchronized boolean publish(Job job, List<FilteredFileEntry> result) {
    if (scanJob != job)
      return false;
    entries = Collections.unmodifiableList(result);
    scanJob = null;
    return true;
  }

  private List<FilteredFileEntry> scan(IProgressMonitor monitor, boolean hideGitIgnored) {
    List<PathMatcher> matchers = matchersOrEmpty();
    List<FilteredFileEntry> result = new ArrayList<>();
    if (matchers.isEmpty())
      return result;
    Set<Path> seen = new HashSet<>();
    for (String root : roots) {
      Path rootPath = toRootPath(root);
      if (rootPath == null || !Files.isDirectory(rootPath))
        continue;
      try {
        // walkFileTree treats a symbolic link as start path like a file
        Path start = Files.isSymbolicLink(rootPath) ? rootPath.toRealPath() : rootPath;
        Path repositoryRoot = GitIgnoreFilter.findRepositoryRoot(start);
        Path ignoreBase = repositoryRoot != null ? repositoryRoot : start;
        Files.walkFileTree(start, new SimpleFileVisitor<Path>() {

          @Override
          public FileVisitResult preVisitDirectory(Path dir, BasicFileAttributes attrs) {
            if (monitor.isCanceled())
              return FileVisitResult.TERMINATE;
            if (dir.equals(start))
              return FileVisitResult.CONTINUE;
            Path dirName = dir.getFileName();
            if (dirName != null && SKIPPED_DIRECTORIES.contains(dirName.toString()) || isHidden(dir, true))
              return FileVisitResult.SKIP_SUBTREE;
            return FileVisitResult.CONTINUE;
          }

          @Override
          public FileVisitResult visitFile(Path file, BasicFileAttributes attrs) {
            if (attrs.isRegularFile() && matches(matchers, file.getFileName()) && !isHidden(file, false) && seen.add(file))
              result.add(createEntry(file, attrs));
            return FileVisitResult.CONTINUE;
          }

          @Override
          public FileVisitResult visitFileFailed(Path file, IOException exc) {
            return FileVisitResult.CONTINUE;
          }

          private boolean isHidden(Path path, boolean isDirectory) {
            return hideGitIgnored && GitIgnoreFilter.isIgnored(ignoreBase, path, isDirectory);
          }
        });
      } catch (IOException e) {
        LOG.info(e.getMessage(), e);
      }
    }
    return result;
  }

  private FilteredFileEntry createEntry(Path file, BasicFileAttributes attrs) {
    int todoCount = attrs.size() <= MAX_COUNTED_FILE_SIZE ? countTodoItems(file) : -1;
    return new FilteredFileEntry(group, file, attrs.lastModifiedTime().toMillis(), findWorkspaceFile(file), todoCount);
  }

  private static IFile findWorkspaceFile(Path file) {
    for (IFile candidate : ResourcesPlugin.getWorkspace().getRoot().findFilesForLocationURI(file.toUri())) if (candidate.exists())
      return candidate;
    return null;
  }

  /**
   * Counts the root items of a Markdown list, i.e. lines starting with "- ".
   */
  private static int countTodoItems(Path file) {
    try {
      int count = 0;
      for (String line : new String(Files.readAllBytes(file), StandardCharsets.UTF_8).split("\\R")) if (line.startsWith(TODO_PREFIX))
        count++;
      return count;
    } catch (IOException e) {
      return -1;
    }
  }

  @Override
  public void dispose() {
    synchronized (this) {
      cancelScan();
    }
    super.dispose();
  }

  @Override
  public void saveState(IMemento memento) {
    super.saveState(memento);
    memento.putString(ATTR_NAME, name);
    memento.putString(ATTR_PATTERN, pattern);
    for (String root : roots) memento.createChild(TAG_ROOT).putString(ATTR_PATH, root);
  }

  @Override
  protected void loadState(IMemento memento) {
    super.loadState(memento);
    String loadedName = memento.getString(ATTR_NAME);
    if (loadedName != null)
      name = loadedName;
    setPattern(Objects.toString(memento.getString(ATTR_PATTERN), ""));
    List<String> loadedRoots = new ArrayList<>();
    for (IMemento child : memento.getChildren(TAG_ROOT)) {
      String path = child.getString(ATTR_PATH);
      if (path != null)
        loadedRoots.add(path);
    }
    setRoots(loadedRoots);
  }
}
