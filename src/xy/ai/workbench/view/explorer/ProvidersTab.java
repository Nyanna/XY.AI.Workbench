package xy.ai.workbench.view.explorer;

import java.util.List;

import org.eclipse.jface.viewers.ArrayContentProvider;
import org.eclipse.jface.viewers.CheckboxTableViewer;
import org.eclipse.jface.viewers.ICheckStateProvider;
import org.eclipse.jface.viewers.IStructuredSelection;
import org.eclipse.jface.viewers.LabelProvider;
import org.eclipse.jface.viewers.StructuredSelection;
import org.eclipse.jface.window.Window;
import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Button;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Label;

/** Lists the explorer providers: enable/disable, order, add, edit and remove Filtered Files providers. */
class ProvidersTab extends Composite {
	private final ExplorerConfiguration configuration;
	private final Runnable showMarkdownHistorySettings;
	private final CheckboxTableViewer viewer;
	private final Button editButton;
	private final Button removeButton;
	private final Button upButton;
	private final Button downButton;

	ProvidersTab(Composite parent, ExplorerConfiguration configuration, Runnable showMarkdownHistorySettings) {
		super(parent, SWT.NONE);
		this.configuration = configuration;
		this.showMarkdownHistorySettings = showMarkdownHistorySettings;
		setLayout(new GridLayout(2, false));

		Label description = new Label(this, SWT.WRAP);
		description.setText("Checked providers are shown in the AI Explorer in the listed order.");
		GridData descriptionData = new GridData(SWT.FILL, SWT.BEGINNING, true, false, 2, 1);
		descriptionData.widthHint = 300;
		description.setLayoutData(descriptionData);

		viewer = CheckboxTableViewer.newCheckList(this, SWT.BORDER | SWT.SINGLE | SWT.FULL_SELECTION);
		GridData tableData = new GridData(SWT.FILL, SWT.FILL, true, true);
		tableData.heightHint = 150;
		viewer.getTable().setLayoutData(tableData);
		viewer.setContentProvider(ArrayContentProvider.getInstance());
		viewer.setLabelProvider(new LabelProvider() {

			@Override
			public String getText(Object element) {
				return ((ExplorerProvider) element).getDisplayName();
			}
		});
		viewer.setCheckStateProvider(new ICheckStateProvider() {

			@Override
			public boolean isChecked(Object element) {
				return ((ExplorerProvider) element).isEnabled();
			}

			@Override
			public boolean isGrayed(Object element) {
				return false;
			}
		});
		viewer.addCheckStateListener(event -> ((ExplorerProvider) event.getElement()).setEnabled(event.getChecked()));
		viewer.addSelectionChangedListener(event -> updateButtons());
		viewer.addDoubleClickListener(event -> edit());

		Composite buttons = new Composite(this, SWT.NONE);
		GridLayout buttonLayout = new GridLayout();
		buttonLayout.marginWidth = 0;
		buttonLayout.marginHeight = 0;
		buttons.setLayout(buttonLayout);
		buttons.setLayoutData(new GridData(SWT.FILL, SWT.BEGINNING, false, false));
		createButton(buttons, "Add...", this::add);
		editButton = createButton(buttons, "Edit...", this::edit);
		removeButton = createButton(buttons, "Remove", this::remove);
		upButton = createButton(buttons, "Up", () -> move(-1));
		downButton = createButton(buttons, "Down", () -> move(1));

		refresh(null);
	}

	private static Button createButton(Composite parent, String text, Runnable action) {
		Button button = new Button(parent, SWT.PUSH);
		button.setText(text);
		button.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false));
		button.addListener(SWT.Selection, event -> action.run());
		return button;
	}

	private ExplorerProvider selected() {
		return (ExplorerProvider) ((IStructuredSelection) viewer.getSelection()).getFirstElement();
	}

	private void refresh(ExplorerProvider selection) {
		viewer.setInput(configuration.getProviders());
		if (selection != null)
			viewer.setSelection(new StructuredSelection(selection), true);
		updateButtons();
	}

	private void updateButtons() {
		ExplorerProvider selected = selected();
		List<ExplorerProvider> providers = configuration.getProviders();
		int index = providers.indexOf(selected);
		editButton.setEnabled(selected != null);
		removeButton.setEnabled(selected instanceof FilteredFilesProvider);
		upButton.setEnabled(index > 0);
		downButton.setEnabled(index >= 0 && index < providers.size() - 1);
	}

	private void add() {
		FilteredFilesProvider provider = new FilteredFilesProvider(null);
		if (new FilteredFilesEditDialog(getShell(), provider).open() == Window.OK) {
			configuration.addProvider(provider);
			refresh(provider);
		}
	}

	private void edit() {
		ExplorerProvider selected = selected();
		if (selected instanceof FilteredFilesProvider) {
			if (new FilteredFilesEditDialog(getShell(), (FilteredFilesProvider) selected).open() == Window.OK)
				refresh(selected);
		} else if (selected instanceof MarkdownHistoryProvider)
			showMarkdownHistorySettings.run();
	}

	private void remove() {
		ExplorerProvider selected = selected();
		if (selected != null) {
			configuration.removeProvider(selected);
			refresh(null);
		}
	}

	private void move(int offset) {
		ExplorerProvider selected = selected();
		if (selected != null) {
			configuration.moveProvider(selected, offset);
			refresh(selected);
		}
	}
}
