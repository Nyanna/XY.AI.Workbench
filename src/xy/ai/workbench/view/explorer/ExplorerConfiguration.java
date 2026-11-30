package xy.ai.workbench.view.explorer;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.function.Consumer;

import org.eclipse.ui.IMemento;
import org.eclipse.ui.XMLMemento;

/**
 * Ordered list of the explorer content providers. Always contains exactly one
 * {@link MarkdownHistoryProvider}.
 */
public class ExplorerConfiguration {
	private static final String TAG_CONFIGURATION = "aiExplorerProviders";

	/** Receive the changed provider, or {@code null} if the whole configuration changed. */
	private final List<Consumer<ExplorerProvider>> listeners = new CopyOnWriteArrayList<>();
	private volatile List<ExplorerProvider> providers = Collections.emptyList();

	public ExplorerConfiguration() {
		setProviders(Collections.singletonList(new MarkdownHistoryProvider(null)));
	}

	/** @return unmodifiable snapshot in display order */
	public List<ExplorerProvider> getProviders() {
		return providers;
	}

	public MarkdownHistoryProvider getMarkdownHistory() {
		for (ExplorerProvider provider : providers)
			if (provider instanceof MarkdownHistoryProvider)
				return (MarkdownHistoryProvider) provider;
		throw new IllegalStateException("Markdown History provider missing");
	}

	public ExplorerProvider findOwner(Object element) {
		for (ExplorerProvider provider : providers)
			if (provider.owns(element))
				return provider;
		return null;
	}

	public int indexOfOwner(Object element) {
		List<ExplorerProvider> current = providers;
		for (int i = 0; i < current.size(); i++)
			if (current.get(i).owns(element))
				return i;
		return current.size();
	}

	public void addProvider(FilteredFilesProvider provider) {
		List<ExplorerProvider> copy = new ArrayList<>(providers);
		copy.add(provider);
		setProviders(copy);
	}

	public void removeProvider(ExplorerProvider provider) {
		if (provider instanceof MarkdownHistoryProvider)
			return;
		List<ExplorerProvider> copy = new ArrayList<>(providers);
		if (copy.remove(provider)) {
			provider.dispose();
			setProviders(copy);
		}
	}

	public void moveProvider(ExplorerProvider provider, int offset) {
		List<ExplorerProvider> copy = new ArrayList<>(providers);
		int index = copy.indexOf(provider);
		int target = index + offset;
		if (index < 0 || target < 0 || target >= copy.size())
			return;
		Collections.swap(copy, index, target);
		setProviders(copy);
	}

	private void setProviders(List<ExplorerProvider> list) {
		for (ExplorerProvider provider : list)
			provider.setChangeListener(() -> fireChanged(provider));
		providers = Collections.unmodifiableList(new ArrayList<>(list));
	}

	public void addListener(Consumer<ExplorerProvider> listener) {
		listeners.add(listener);
	}

	public void removeListener(Consumer<ExplorerProvider> listener) {
		listeners.remove(listener);
	}

	private void fireChanged(ExplorerProvider provider) {
		for (Consumer<ExplorerProvider> listener : listeners)
			listener.accept(provider);
	}

	public void saveState(IMemento memento) {
		IMemento configuration = memento.createChild(TAG_CONFIGURATION);
		for (ExplorerProvider provider : providers)
			provider.saveState(configuration.createChild(ExplorerProvider.TAG_PROVIDER));
	}

	public void loadState(IMemento memento) {
		IMemento configuration = memento.getChild(TAG_CONFIGURATION);
		if (configuration != null)
			load(configuration);
	}

	/** @return independent copy, e.g. to be edited in a dialog */
	public ExplorerConfiguration copy() {
		ExplorerConfiguration copy = new ExplorerConfiguration();
		copy.loadState(toMemento());
		return copy;
	}

	/** Takes over the settings of the given configuration, reusing providers with the same id. */
	public void apply(ExplorerConfiguration source) {
		loadState(source.toMemento());
		fireChanged(null);
	}

	private XMLMemento toMemento() {
		XMLMemento memento = XMLMemento.createWriteRoot(TAG_CONFIGURATION + "Copy");
		saveState(memento);
		return memento;
	}

	private void load(IMemento configuration) {
		Map<String, ExplorerProvider> existing = new HashMap<>();
		for (ExplorerProvider provider : providers)
			existing.put(provider.getId(), provider);

		List<ExplorerProvider> loaded = new ArrayList<>();
		boolean hasHistory = false;
		for (IMemento child : configuration.getChildren(ExplorerProvider.TAG_PROVIDER)) {
			String type = child.getString(ExplorerProvider.ATTR_TYPE);
			boolean history = MarkdownHistoryProvider.TYPE.equals(type);
			if (history && hasHistory)
				continue;
			String id = child.getString(ExplorerProvider.ATTR_ID);
			ExplorerProvider provider = id != null ? existing.get(id) : null;
			if (provider != null && provider.getType().equals(type))
				existing.remove(id);
			else
				provider = ExplorerProvider.create(type, id);
			if (provider == null)
				continue;
			provider.loadState(child);
			loaded.add(provider);
			hasHistory |= history;
		}
		if (!hasHistory)
			loaded.add(0, takeMarkdownHistory(existing));

		for (ExplorerProvider obsolete : existing.values())
			obsolete.dispose();
		setProviders(loaded);
	}

	private static ExplorerProvider takeMarkdownHistory(Map<String, ExplorerProvider> existing) {
		for (Iterator<ExplorerProvider> it = existing.values().iterator(); it.hasNext();) {
			ExplorerProvider provider = it.next();
			if (provider instanceof MarkdownHistoryProvider) {
				it.remove();
				return provider;
			}
		}
		return new MarkdownHistoryProvider(null);
	}

	public void dispose() {
		for (ExplorerProvider provider : providers)
			provider.dispose();
		listeners.clear();
	}
}
