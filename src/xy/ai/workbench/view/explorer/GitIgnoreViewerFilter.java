package xy.ai.workbench.view.explorer;

import org.eclipse.jface.viewers.Viewer;
import org.eclipse.jface.viewers.ViewerFilter;

/**
 * UI toggle of the CNF filter "Git Ignored Resources". Applied by all providers themselves:
 * {@link MarkdownHistoryProvider} before its result is limited, {@link FilteredFilesProvider} while
 * scanning (also outside of the workspace).
 */
public class GitIgnoreViewerFilter extends ViewerFilter {

	@Override
	public boolean select(Viewer viewer, Object parentElement, Object element) {
		return true;
	}

	@Override
	public boolean equals(Object obj) {
		return obj instanceof GitIgnoreViewerFilter;
	}

	@Override
	public int hashCode() {
		return GitIgnoreViewerFilter.class.hashCode();
	}
}
