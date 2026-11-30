package xy.ai.workbench.view.explorer;

import java.nio.file.Path;

import org.eclipse.core.resources.IFile;
import org.eclipse.core.runtime.IAdaptable;
import org.eclipse.jface.resource.ImageDescriptor;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.model.IWorkbenchAdapter;
import org.eclipse.ui.model.WorkbenchAdapter;

/**
 * File found by a {@link FilteredFilesProvider}. Adapts to its workspace {@link IFile} if the file lies
 * in the workspace, so the resource actions of the context menu apply.
 */
public final class FilteredFileEntry implements IAdaptable {
	private static final IWorkbenchAdapter WORKBENCH_ADAPTER = new WorkbenchAdapter() {

		@Override
		public String getLabel(Object object) {
			return ((FilteredFileEntry) object).getName();
		}

		@Override
		public ImageDescriptor getImageDescriptor(Object object) {
			return PlatformUI.getWorkbench().getEditorRegistry().getImageDescriptor(((FilteredFileEntry) object).getName());
		}
	};

	private final FilteredFilesGroup group;
	private final Path path;
	private final long lastModified;
	private final IFile workspaceFile;
	private final int todoCount;

	FilteredFileEntry(FilteredFilesGroup group, Path path, long lastModified, IFile workspaceFile, int todoCount) {
		this.group = group;
		this.path = path;
		this.lastModified = lastModified;
		this.workspaceFile = workspaceFile;
		this.todoCount = todoCount;
	}

	public FilteredFilesGroup getGroup() {
		return group;
	}

	public Path getPath() {
		return path;
	}

	public String getName() {
		return path.getFileName().toString();
	}

	public long getLastModified() {
		return lastModified;
	}

	/** @return the workspace file, or {@code null} if the file lies outside of the workspace */
	public IFile getWorkspaceFile() {
		return workspaceFile;
	}

	public String getProjectName() {
		return workspaceFile != null ? workspaceFile.getProject().getName() : null;
	}

	/** @return number of lines starting with "- ", or -1 if the file could not be read */
	public int getTodoCount() {
		return todoCount;
	}

	@Override
	public <T> T getAdapter(Class<T> adapter) {
		if (adapter == IWorkbenchAdapter.class)
			return adapter.cast(WORKBENCH_ADAPTER);
		if (workspaceFile != null && adapter.isInstance(workspaceFile))
			return adapter.cast(workspaceFile);
		return null;
	}

	@Override
	public boolean equals(Object obj) {
		if (!(obj instanceof FilteredFileEntry))
			return false;
		FilteredFileEntry other = (FilteredFileEntry) obj;
		return group.equals(other.group) && path.equals(other.path);
	}

	@Override
	public int hashCode() {
		return 31 * group.hashCode() + path.hashCode();
	}
}
