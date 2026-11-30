package xy.ai.workbench.view.explorer;

import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.TabFolder;
import org.eclipse.swt.widgets.TabItem;
import org.eclipse.ui.internal.navigator.filters.CommonFilterSelectionDialog;
import org.eclipse.ui.navigator.CommonViewer;
import org.eclipse.swt.custom.CTabFolder;
import org.eclipse.swt.custom.CTabItem;

/**
 * CNF "Filters and Customizations" dialog extended by the tabs "Providers" and "Settings". The CNF
 * offers no extension point for further tabs (the "User Filters" tab of the Project Explorer is built
 * into the internal dialog), therefore the internal dialog is subclassed and the tabs are appended to
 * its tab folder.
 */
@SuppressWarnings("restriction")
public class ExplorerCustomizationDialog extends CommonFilterSelectionDialog {
  private final ExplorerConfiguration configuration;
  private final ExplorerConfiguration workingCopy;

  public ExplorerCustomizationDialog(CommonViewer viewer, ExplorerConfiguration configuration) {
    super(viewer);
    this.configuration = configuration;
    this.workingCopy = configuration.copy();
  }

  @Override
  protected Control createDialogArea(Composite parent) {
    Control area = super.createDialogArea(parent);
    CTabFolder cTabs = findControl(area, CTabFolder.class);
    if (cTabs != null) {
      addTabs(cTabs);
      return area;
    }
    TabFolder tabs = findControl(area, TabFolder.class);
    if (tabs == null && area instanceof Composite) {
      Composite composite = (Composite) area;
      tabs = new TabFolder(composite, SWT.NONE);
      if (composite.getLayout() instanceof GridLayout)
        tabs.setLayoutData(new GridData(SWT.FILL, SWT.FILL, true, true));
    }
    if (tabs != null)
      addTabs(tabs);
    return area;
  }

  private void addTabs(CTabFolder tabs) {
    CTabItem providersItem = new CTabItem(tabs, SWT.NONE);
    providersItem.setText("Providers");
    CTabItem settingsItem = new CTabItem(tabs, SWT.NONE);
    settingsItem.setText("Settings");
    providersItem.setControl(new ProvidersTab(tabs, workingCopy, () -> tabs.setSelection(settingsItem)));
    settingsItem.setControl(new MarkdownHistorySettingsTab(tabs, workingCopy.getMarkdownHistory()));
  }

  private void addTabs(TabFolder tabs) {
    TabItem providersItem = new TabItem(tabs, SWT.NONE);
    providersItem.setText("Providers");
    TabItem settingsItem = new TabItem(tabs, SWT.NONE);
    settingsItem.setText("Settings");
    providersItem.setControl(new ProvidersTab(tabs, workingCopy, () -> tabs.setSelection(settingsItem)));
    settingsItem.setControl(new MarkdownHistorySettingsTab(tabs, workingCopy.getMarkdownHistory()));
  }

  private static <T extends Control> T findControl(Control control, Class<T> type) {
    if (type.isInstance(control))
      return type.cast(control);
    if (control instanceof Composite)
      for (Control child : ((Composite) control).getChildren()) {
        T found = findControl(child, type);
        if (found != null)
          return found;
      }
    return null;
  }

  @Override
  protected void okPressed() {
    configuration.apply(workingCopy);
    super.okPressed();
  }

  @Override
  public boolean close() {
    workingCopy.dispose();
    return super.close();
  }
}
