package xy.ai.workbench.editor.outline;

import java.util.HashSet;
import java.util.Set;

import org.eclipse.jface.viewers.Viewer;
import org.eclipse.jface.viewers.ViewerFilter;

import xy.ai.workbench.editor.mdast.nodes.AbstractNode;

class NodeTypeFilter extends ViewerFilter {
	private final Set<AbstractNode> hiddenTypes = new HashSet<>();

	boolean isHidden(AbstractNode type) {
		return hiddenTypes.contains(type);
	}

	void setHidden(AbstractNode type, boolean hidden) {
		if (hidden)
			hiddenTypes.add(type);
		else
			hiddenTypes.remove(type);
	}

	@Override
	public boolean select(Viewer viewer, Object parentElement, Object element) {
		return !(element instanceof NodeElement ne) || !isHidden(ne.node().instance);
	}
}
