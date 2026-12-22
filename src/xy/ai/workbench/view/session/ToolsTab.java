package xy.ai.workbench.view.session;

import java.util.Arrays;
import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.TabFolder;
import org.eclipse.swt.widgets.TabItem;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.workbench.view.MultiSelectTable;
import org.eclipse.swt.custom.SashForm;
import org.eclipse.swt.events.FocusListener;
import org.eclipse.swt.events.MouseListener;
import org.eclipse.swt.widgets.Text;
import org.eclipse.ui.forms.widgets.FormToolkit;

/**
 * "Tools" tab: multi-select list of tools enabled for the current model.
 */
public class ToolsTab implements ToolSelection {
  private final FormToolkit toolkit;
  private final UpdateGuard guard;
  private final Runnable reflow;
  private MultiSelectTable toolsTable;
  private Text ignoreAdditions;

  public ToolsTab(FormToolkit toolkit, UpdateGuard guard, Runnable reflow) {
    this.toolkit = toolkit;
    this.guard = guard;
    this.reflow = reflow;
  }

  public void create(TabFolder instr, ConfigManager cfg) {
    TabItem toolSel = new TabItem(instr, SWT.NONE);
    toolSel.setText("Tools");
    SashForm sash = new SashForm(instr, SWT.VERTICAL);
    sash.setLayout(new GridLayout(1, false));
    GridData scl2 = new GridData(SWT.FILL, SWT.FILL, true, true);
    scl2.heightHint = 100;
    scl2.widthHint = 1;
    sash.setLayoutData(scl2);
    toolSel.setControl(sash);
    Composite comp = new Composite(sash, SWT.NONE);
    comp.setLayout(new GridLayout());
    GridData ldat3 = new GridData(SWT.FILL, SWT.FILL, true, true);
    ldat3.heightHint = 100;
    comp.setLayoutData(ldat3);
    toolsTable = new MultiSelectTable(comp, () -> cfg.setEnabledTools(toolsTable.getSelection()));
    GridData gridData = new GridData(SWT.FILL, SWT.FILL, true, true);
    gridData.widthHint = 1;
    gridData.heightHint = 100;
    toolsTable.setLayoutData(gridData);
    cfg.addModelObs(m -> {
      if (m != null) {
        toolsTable.setItems(m.cap.getTools());
        toolsTable.setSelection(cfg.getEnabledTools());
      }
    }, true);
    cfg.addEnabledToolsObs(t -> {
      if (!Arrays.equals(toolsTable.getSelection(), t))
        toolsTable.setSelection(t);
    }, true);
    createIgnoreAdditionsArea(sash, cfg);
  }

  private void createIgnoreAdditionsArea(SashForm sash, ConfigManager cfg) {
    ignoreAdditions = toolkit.createText(sash, "", SWT.BORDER | SWT.WRAP | SWT.V_SCROLL);
    cfg.addMcpcIgnoreAdditionsObs(p -> {
      if (!ignoreAdditions.isFocusControl())
        guard.run(() -> {
          ignoreAdditions.setText(p != null ? p : "");
          reflow.run();
        });
    }, true);
    ignoreAdditions.addFocusListener(FocusListener.focusLostAdapter(e -> cfg.setMcpcIgnoreAdditions(ignoreAdditions.getText())));
    GridData gridData = new GridData(GridData.FILL_HORIZONTAL);
    gridData.widthHint = 1;
    ignoreAdditions.setLayoutData(gridData);
    ignoreAdditions.addMouseListener(MouseListener.mouseDownAdapter(m -> ignoreAdditions.setFocus()));
    sash.setWeights(3, 1);
  }

  @Override
  public String[] getSelection() {
    return toolsTable.getSelection();
  }

  @Override
  public void setSelection(String[] items) {
    toolsTable.setSelection(items);
  }

  @Override
  public void clear() {
    toolsTable.clear();
  }
}
