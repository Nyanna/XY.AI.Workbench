package xy.ai.workbench.view.explorer;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

import org.eclipse.core.resources.IFile;
import org.eclipse.jface.viewers.Viewer;
import org.eclipse.ui.IMemento;
import org.eclipse.ui.navigator.ICommonContentExtensionSite;
import org.eclipse.ui.navigator.ICommonContentProvider;
import org.eclipse.ui.navigator.INavigatorContentService;

/**
 * CNF content provider of the AI Explorer. Delegates to the enabled providers of the
 * {@link ExplorerConfiguration} stored as viewer data under {@link #CONFIGURATION_KEY}.
 */
public class ExplorerContentProvider implements ICommonContentProvider {
	static final String CONFIGURATION_KEY = ExplorerConfiguration.class.getName();
	static final String FILTER_GIT_IGNORE = "xy.ai.workbench.view.filter.GitIgnore";
	static final String FILTER_PROJECT = "xy.ai.workbench.view.filter.Project";
	private static final Object[] NO_ELEMENTS = new Object[0];

	private INavigatorContentService contentService;
	private Viewer viewer;

	@Override
	public void init(ICommonContentExtensionSite site) {
		contentService = site.getService();
	}

	@Override
	public void inputChanged(Viewer viewer, Object oldInput, Object newInput) {
		this.viewer = viewer;
	}

	@Override
	public Object[] getElements(Object input) {
		ExplorerConfiguration configuration = configuration();
		if (configuration == null)
			return NO_ELEMENTS;
		ExplorerProvider.Context context = createContext();
		List<Object> elements = new ArrayList<>();
		for (ExplorerProvider provider : configuration.getProviders())
			if (provider.isEnabled())
				elements.addAll(Arrays.asList(provider.getElements(context)));
		return elements.toArray();
	}

	@Override
	public Object[] getChildren(Object parentElement) {
		ExplorerProvider owner = enabledOwner(parentElement);
		return owner != null ? owner.getChildren(parentElement, createContext()) : NO_ELEMENTS;
	}

	@Override
	public boolean hasChildren(Object element) {
		ExplorerProvider owner = enabledOwner(element);
		return owner != null && owner.hasChildren(element);
	}

	@Override
	public Object getParent(Object element) {
		if (element instanceof FilteredFileEntry)
			return ((FilteredFileEntry) element).getGroup();
		if (element instanceof IFile)
			return ((IFile) element).getParent();
		return null;
	}

	private ExplorerConfiguration configuration() {
		Viewer current = viewer;
		return current != null ? (ExplorerConfiguration) current.getData(CONFIGURATION_KEY) : null;
	}

	private ExplorerProvider enabledOwner(Object element) {
		ExplorerConfiguration configuration = configuration();
		ExplorerProvider owner = configuration != null ? configuration.findOwner(element) : null;
		return owner != null && owner.isEnabled() ? owner : null;
	}

	private ExplorerProvider.Context createContext() {
		return new ExplorerProvider.Context(isFilterActive(FILTER_GIT_IGNORE), isFilterActive(FILTER_PROJECT) ? ProjectFilter.getFocusedProject() : null);
	}

	private boolean isFilterActive(String filterId) {
		return contentService == null || contentService.getFilterService().isActive(filterId);
	}

	@Override
	public void restoreState(IMemento memento) {
	}

	@Override
	public void saveState(IMemento memento) {
	}

	@Override
	public void dispose() {
		viewer = null;
	}
}
