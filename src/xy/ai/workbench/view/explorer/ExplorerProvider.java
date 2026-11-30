package xy.ai.workbench.view.explorer;

import java.util.UUID;

import org.eclipse.core.resources.IProject;
import org.eclipse.ui.IMemento;

/**
 * Content provider of the AI Explorer. Each provider contributes top level directory nodes with their
 * files; the position of a provider in the {@link ExplorerConfiguration} defines where its content is
 * shown.
 */
public abstract class ExplorerProvider {
	static final String TAG_PROVIDER = "provider";
	static final String ATTR_TYPE = "type";
	static final String ATTR_ID = "id";
	private static final String ATTR_ENABLED = "enabled";

	private final String id;
	private volatile boolean enabled = true;
	private volatile Runnable changeListener;

	protected ExplorerProvider(String id) {
		this.id = id != null ? id : UUID.randomUUID().toString();
	}

	static ExplorerProvider create(String type, String id) {
		if (MarkdownHistoryProvider.TYPE.equals(type))
			return new MarkdownHistoryProvider(id);
		if (FilteredFilesProvider.TYPE.equals(type))
			return new FilteredFilesProvider(id);
		return null;
	}

	public final String getId() {
		return id;
	}

	public abstract String getType();

	public abstract String getDisplayName();

	public boolean isEnabled() {
		return enabled;
	}

	public void setEnabled(boolean enabled) {
		this.enabled = enabled;
	}

	public abstract Object[] getElements(Context context);

	public abstract Object[] getChildren(Object parent, Context context);

	public abstract boolean hasChildren(Object element);

	public abstract boolean owns(Object element);

	/** Modification time used to sort the elements of this provider, newest first. */
	public abstract long getTimeStamp(Object element);

	void setChangeListener(Runnable listener) {
		this.changeListener = listener;
	}

	/** Signals that the content changed asynchronously; may be called from any thread. */
	protected void fireChanged() {
		Runnable listener = changeListener;
		if (listener != null)
			listener.run();
	}

	public void dispose() {
		changeListener = null;
	}

	public void saveState(IMemento memento) {
		memento.putString(ATTR_TYPE, getType());
		memento.putString(ATTR_ID, id);
		memento.putBoolean(ATTR_ENABLED, enabled);
	}

	protected void loadState(IMemento memento) {
		Boolean value = memento.getBoolean(ATTR_ENABLED);
		if (value != null)
			enabled = value;
	}

	/** State of the CNF filters at the time the content is requested. */
	public static final class Context {
		private final boolean hideGitIgnored;
		private final IProject focusedProject;

		public Context(boolean hideGitIgnored, IProject focusedProject) {
			this.hideGitIgnored = hideGitIgnored;
			this.focusedProject = focusedProject;
		}

		public boolean isHideGitIgnored() {
			return hideGitIgnored;
		}

		/** @return the project to restrict the content to, or {@code null} for all projects */
		public IProject getFocusedProject() {
			return focusedProject;
		}
	}
}
