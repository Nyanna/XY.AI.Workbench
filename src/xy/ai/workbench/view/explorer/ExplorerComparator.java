package xy.ai.workbench.view.explorer;

import org.eclipse.jface.viewers.Viewer;
import org.eclipse.jface.viewers.ViewerComparator;

/**
 * Orders elements by the position of their provider, within a provider by modification date, newest
 * first.
 */
public class ExplorerComparator extends ViewerComparator {
	private final ExplorerConfiguration configuration;

	public ExplorerComparator(ExplorerConfiguration configuration) {
		this.configuration = configuration;
	}

	@Override
	public int category(Object element) {
		return configuration.indexOfOwner(element);
	}

	@Override
	public int compare(Viewer viewer, Object e1, Object e2) {
		int byPosition = Integer.compare(category(e1), category(e2));
		if (byPosition != 0)
			return byPosition;
		ExplorerProvider owner = configuration.findOwner(e1);
		if (owner != null) {
			int byTime = Long.compare(owner.getTimeStamp(e2), owner.getTimeStamp(e1));
			if (byTime != 0)
				return byTime;
		}
		return super.compare(viewer, e1, e2);
	}
}
