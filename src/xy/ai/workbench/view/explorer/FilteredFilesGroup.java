package xy.ai.workbench.view.explorer;

import org.eclipse.core.runtime.IAdaptable;
import org.eclipse.jface.resource.ImageDescriptor;
import org.eclipse.ui.ISharedImages;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.model.IWorkbenchAdapter;
import org.eclipse.ui.model.WorkbenchAdapter;

/** Directory node of a {@link FilteredFilesProvider}, labeled with the configured name. */
public final class FilteredFilesGroup implements IAdaptable {
	private static final IWorkbenchAdapter WORKBENCH_ADAPTER = new WorkbenchAdapter() {

		@Override
		public String getLabel(Object object) {
			return ((FilteredFilesGroup) object).getProvider().getName();
		}

		@Override
		public ImageDescriptor getImageDescriptor(Object object) {
			return PlatformUI.getWorkbench().getSharedImages().getImageDescriptor(ISharedImages.IMG_OBJ_FOLDER);
		}
	};

	private final FilteredFilesProvider provider;

	FilteredFilesGroup(FilteredFilesProvider provider) {
		this.provider = provider;
	}

	public FilteredFilesProvider getProvider() {
		return provider;
	}

	@Override
	public <T> T getAdapter(Class<T> adapter) {
		return adapter == IWorkbenchAdapter.class ? adapter.cast(WORKBENCH_ADAPTER) : null;
	}

	// identity by provider id keeps the tree state when the configuration is applied
	@Override
	public boolean equals(Object obj) {
		return obj instanceof FilteredFilesGroup && provider.getId().equals(((FilteredFilesGroup) obj).provider.getId());
	}

	@Override
	public int hashCode() {
		return provider.getId().hashCode();
	}
}
