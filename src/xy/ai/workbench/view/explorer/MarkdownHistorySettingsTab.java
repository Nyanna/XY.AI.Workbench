package xy.ai.workbench.view.explorer;

import java.util.function.IntConsumer;

import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Group;
import org.eclipse.swt.widgets.Label;
import org.eclipse.swt.widgets.Spinner;

/** Settings of the {@link MarkdownHistoryProvider}. */
class MarkdownHistorySettingsTab extends Composite {
	private static final int MAX_COUNT_LIMIT = 100_000;
	private static final int MAX_AGE_DAYS_LIMIT = 36_500;

	MarkdownHistorySettingsTab(Composite parent, MarkdownHistoryProvider provider) {
		super(parent, SWT.NONE);
		setLayout(new GridLayout());

		Group group = new Group(this, SWT.NONE);
		group.setText(provider.getDisplayName());
		group.setLayout(new GridLayout(2, false));
		group.setLayoutData(new GridData(SWT.FILL, SWT.BEGINNING, true, false));

		createSpinner(group, "Maximum number of directories:", provider.getMaxCount(), MAX_COUNT_LIMIT, provider::setMaxCount);
		createSpinner(group, "Maximum age of last modification (days):", provider.getMaxAgeDays(), MAX_AGE_DAYS_LIMIT, provider::setMaxAgeDays);

		Label hint = new Label(group, SWT.NONE);
		hint.setText("A value of 0 means unlimited.");
		hint.setLayoutData(new GridData(SWT.FILL, SWT.BEGINNING, true, false, 2, 1));
	}

	private static void createSpinner(Composite parent, String label, int value, int max, IntConsumer setter) {
		new Label(parent, SWT.NONE).setText(label);
		Spinner spinner = new Spinner(parent, SWT.BORDER);
		spinner.setValues(Math.min(value, max), 0, max, 0, 1, 10);
		spinner.addListener(SWT.Modify, event -> setter.accept(spinner.getSelection()));
	}
}
