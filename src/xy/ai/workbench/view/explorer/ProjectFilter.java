package xy.ai.workbench.view.explorer;

import org.eclipse.core.resources.IProject;
import org.eclipse.jface.viewers.Viewer;
import org.eclipse.jface.viewers.ViewerFilter;

/**
 * Common Navigator Framework filter "Filter to Focused Project": limits the
 * Markdown History to the project of the focused editor.
 * <p>
 * The filter only acts as UI toggle and holder of the focused project; the
 * restriction is applied by {@link MarkdownHistoryProvider} before its result
 * is limited, so it affects no other provider. The CNF instantiates
 * {@code commonFilter} classes via reflection, hence the focused project is
 * kept in a static field that {@link MarkdownExplorerView} keeps in sync with
 * the focused editor.
 */
public class ProjectFilter extends ViewerFilter {
	private static volatile IProject focusedProject;

	public static void setFocusedProject(IProject project) {
		focusedProject = project;
	}

	public static IProject getFocusedProject() {
		return focusedProject;
	}

	@Override
	public boolean select(Viewer viewer, Object parentElement, Object element) {
		return true;
	}

	@Override
	public boolean equals(Object obj) {
		return obj instanceof ProjectFilter;
	}

	@Override
	public int hashCode() {
		return ProjectFilter.class.hashCode();
	}
}
