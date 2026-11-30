package xy.ai.workbench.view.explorer;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IProject;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.ui.IMemento;
import xy.ai.conscious.core.LOG;
import org.eclipse.core.runtime.IPath;

/**
 * Directories of the workspace containing Markdown files, the directory with the most recently modified
 * file first. The CNF filters "Git Ignored Resources" and "Filter to Focused Project" are applied here,
 * before the result is limited.
 */
public class MarkdownHistoryProvider extends ExplorerProvider {
  public static final String TYPE = "markdownHistory";
  private static final String ATTR_MAX_COUNT = "maxCount";
  private static final String ATTR_MAX_AGE_DAYS = "maxAgeDays";
  private static final String EXTENSION = ".md";
  private static final long DAY_MILLIS = 24L * 60 * 60 * 1000;
  private volatile int maxCount;
  private volatile int maxAgeDays;
  private final Map<IContainer, Long> newestTimeStamps = new ConcurrentHashMap<>();

  public MarkdownHistoryProvider(String id) {
    super(id);
  }

  @Override
  public String getType() {
    return TYPE;
  }

  @Override
  public String getDisplayName() {
    return "Markdown History";
  }

  /**
   * @return maximum number of directory nodes, 0 for unlimited
   */
  public int getMaxCount() {
    return maxCount;
  }

  public void setMaxCount(int maxCount) {
    this.maxCount = Math.max(0, maxCount);
  }

  /**
   * @return maximum age of the last modification in days, 0 for unlimited
   */
  public int getMaxAgeDays() {
    return maxAgeDays;
  }

  public void setMaxAgeDays(int maxAgeDays) {
    this.maxAgeDays = Math.max(0, maxAgeDays);
  }

  @Override
  public Object[] getElements(Context context) {
    long cutoff = cutoff();
    Map<IContainer, Long> newest = new HashMap<>();
    for (IProject project : ResourcesPlugin.getWorkspace().getRoot().getProjects()) {
      if (!project.isAccessible() || context.getFocusedProject() != null && !project.equals(context.getFocusedProject()))
        continue;
      try {
        project.accept(proxy -> {
          if (proxy.getType() == IResource.FILE) {
            if (proxy.getName().endsWith(EXTENSION)) {
              IResource file = proxy.requestResource();
              long stamp = file.getLocalTimeStamp();
              if (stamp >= cutoff && existsLocally(file) && !isHidden(file, context))
                newest.merge(file.getParent(), stamp, Math::max);
            }
            return false;
          }
          return proxy.getType() != IResource.FOLDER || !isHidden(proxy.requestResource(), context);
        }, IResource.NONE);
      } catch (CoreException e) {
        LOG.info(e.getMessage(), e);
      }
    }
    List<Map.Entry<IContainer, Long>> sorted = new ArrayList<>(newest.entrySet());
    sorted.sort(Map.Entry.<IContainer, Long>comparingByValue().reversed());
    if (maxCount > 0 && sorted.size() > maxCount)
      sorted = sorted.subList(0, maxCount);
    newestTimeStamps.clear();
    Object[] result = new Object[sorted.size()];
    for (int i = 0; i < result.length; i++) {
      Map.Entry<IContainer, Long> entry = sorted.get(i);
      newestTimeStamps.put(entry.getKey(), entry.getValue());
      result[i] = entry.getKey();
    }
    return result;
  }

  @Override
  public Object[] getChildren(Object parent, Context context) {
    if (!(parent instanceof IContainer))
      return new Object[0];
    long cutoff = cutoff();
    List<IFile> files = new ArrayList<>();
    try {
      for (IResource member : ((IContainer) parent).members()) if (member instanceof IFile && member.getName().endsWith(EXTENSION) && member.getLocalTimeStamp() >= cutoff && existsLocally(member) && !isHidden(member, context))
        files.add((IFile) member);
    } catch (CoreException e) {
      LOG.info(e.getMessage(), e);
    }
    return files.toArray();
  }

  @Override
  public boolean hasChildren(Object element) {
    return element instanceof IContainer;
  }

  @Override
  public boolean owns(Object element) {
    return element instanceof IResource;
  }

  @Override
  public long getTimeStamp(Object element) {
    if (element instanceof IContainer) {
      Long newest = newestTimeStamps.get(element);
      if (newest != null)
        return newest;
    }
    return element instanceof IResource ? ((IResource) element).getLocalTimeStamp() : 0;
  }

  private long cutoff() {
    return maxAgeDays > 0 ? System.currentTimeMillis() - maxAgeDays * DAY_MILLIS : Long.MIN_VALUE;
  }

  /**
   * The workspace keeps listing files deleted outside of Eclipse until it is refreshed.
   */
  private static boolean existsLocally(IResource resource) {
    IPath location = resource.getLocation();
    return location != null && location.toFile().exists();
  }

  private static boolean isHidden(IResource resource, Context context) {
    return context.isHideGitIgnored() && GitIgnoreFilter.isIgnored(resource);
  }

  @Override
  public void saveState(IMemento memento) {
    super.saveState(memento);
    memento.putInteger(ATTR_MAX_COUNT, maxCount);
    memento.putInteger(ATTR_MAX_AGE_DAYS, maxAgeDays);
  }

  @Override
  protected void loadState(IMemento memento) {
    super.loadState(memento);
    Integer count = memento.getInteger(ATTR_MAX_COUNT);
    if (count != null)
      setMaxCount(count);
    Integer days = memento.getInteger(ATTR_MAX_AGE_DAYS);
    if (days != null)
      setMaxAgeDays(days);
  }
}
