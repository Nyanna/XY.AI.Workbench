package xy.ai.workbench.view.explorer;

import java.util.Arrays;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.core.runtime.IPath;
import org.eclipse.jface.dialogs.IDialogConstants;
import org.eclipse.jface.dialogs.TitleAreaDialog;
import org.eclipse.jface.window.Window;
import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Button;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.DirectoryDialog;
import org.eclipse.swt.widgets.Label;
import org.eclipse.swt.widgets.Shell;
import org.eclipse.swt.widgets.Text;
import org.eclipse.ui.dialogs.ContainerSelectionDialog;

/**
 * Edits name, name pattern and root directories of a {@link FilteredFilesProvider}.
 */
class FilteredFilesEditDialog extends TitleAreaDialog {
  private final FilteredFilesProvider provider;
  private Text nameText;
  private Text patternText;
  private org.eclipse.swt.widgets.List rootList;
  private Button removeRootButton;

  FilteredFilesEditDialog(Shell parentShell, FilteredFilesProvider provider) {
    super(parentShell);
    this.provider = provider;
  }

  @Override
  protected boolean isResizable() {
    return true;
  }

  @Override
  protected void configureShell(Shell shell) {
    super.configureShell(shell);
    shell.setText("Filtered Files");
  }

  @Override
  protected Control createDialogArea(Composite parent) {
    setTitle("Filtered Files Provider");
    setMessage("Lists all files below the root directories whose name matches the pattern.");
    Composite area = (Composite) super.createDialogArea(parent);
    Composite container = new Composite(area, SWT.NONE);
    container.setLayoutData(new GridData(SWT.FILL, SWT.FILL, true, true));
    container.setLayout(new GridLayout(3, false));
    nameText = createText(container, "Name:", provider.getName());
    patternText = createText(container, "Name pattern:", provider.getPattern());
    new Label(container, SWT.NONE);
    Label patternHint = new Label(container, SWT.NONE);
    patternHint.setText("Glob on the file name, several separated by ',' (e.g. todo.md, *.todo.md)");
    patternHint.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false, 2, 1));
    Label rootsLabel = new Label(container, SWT.NONE);
    rootsLabel.setText("Root directories:");
    rootsLabel.setLayoutData(new GridData(SWT.BEGINNING, SWT.BEGINNING, false, false));
    rootList = new org.eclipse.swt.widgets.List(container, SWT.BORDER | SWT.MULTI | SWT.V_SCROLL | SWT.H_SCROLL);
    GridData listData = new GridData(SWT.FILL, SWT.FILL, true, true);
    listData.heightHint = 120;
    listData.widthHint = 400;
    rootList.setLayoutData(listData);
    rootList.setItems(provider.getRoots().toArray(new String[0]));
    rootList.addListener(SWT.Selection, event -> validate());
    Composite buttons = new Composite(container, SWT.NONE);
    GridLayout buttonLayout = new GridLayout();
    buttonLayout.marginWidth = 0;
    buttonLayout.marginHeight = 0;
    buttons.setLayout(buttonLayout);
    buttons.setLayoutData(new GridData(SWT.FILL, SWT.BEGINNING, false, false));
    createButton(buttons, "Add Folder...", this::addFolder);
    createButton(buttons, "Add Workspace Folder...", this::addWorkspaceFolder);
    removeRootButton = createButton(buttons, "Remove", this::removeRoots);
    nameText.addListener(SWT.Modify, event -> validate());
    patternText.addListener(SWT.Modify, event -> validate());
    return area;
  }

  @Override
  protected Control createContents(Composite parent) {
    Control contents = super.createContents(parent);
    validate();
    return contents;
  }

  private static Text createText(Composite parent, String label, String value) {
    new Label(parent, SWT.NONE).setText(label);
    Text text = new Text(parent, SWT.BORDER);
    text.setText(value);
    text.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false, 2, 1));
    return text;
  }

  private static Button createButton(Composite parent, String text, Runnable action) {
    Button button = new Button(parent, SWT.PUSH);
    button.setText(text);
    button.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false));
    button.addListener(SWT.Selection, event -> action.run());
    return button;
  }

  private void addFolder() {
    DirectoryDialog dialog = new DirectoryDialog(getShell());
    dialog.setMessage("Select a root directory");
    String path = dialog.open();
    if (path != null)
      addRoot(path);
  }

  private void addWorkspaceFolder() {
    ContainerSelectionDialog dialog = new ContainerSelectionDialog(getShell(), null, false, "Select a workspace folder:");
    if (dialog.open() != Window.OK || dialog.getResult() == null)
      return;
    for (Object result : dialog.getResult()) {
      IResource container = ResourcesPlugin.getWorkspace().getRoot().findMember((IPath) result);
      if (container != null && container.getLocation() != null)
        addRoot(container.getLocation().toOSString());
    }
  }

  private void addRoot(String path) {
    if (rootList.indexOf(path) < 0)
      rootList.add(path);
    validate();
  }

  private void removeRoots() {
    rootList.remove(rootList.getSelectionIndices());
    validate();
  }

  private void validate() {
    String error;
    if (nameText.getText().trim().isEmpty())
      error = "Name must not be empty";
    else if (rootList.getItemCount() == 0)
      error = "At least one root directory is required";
    else
      error = FilteredFilesProvider.validatePattern(patternText.getText());
    setErrorMessage(error);
    Button okButton = getButton(IDialogConstants.OK_ID);
    if (okButton != null)
      okButton.setEnabled(error == null);
    removeRootButton.setEnabled(rootList.getSelectionCount() > 0);
  }

  @Override
  protected void okPressed() {
    provider.setName(nameText.getText().trim());
    provider.setPattern(patternText.getText().trim());
    provider.setRoots(Arrays.asList(rootList.getItems()));
    super.okPressed();
  }
}
