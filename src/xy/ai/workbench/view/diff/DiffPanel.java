package xy.ai.workbench.view.diff;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.function.Predicate;
import java.util.stream.Collectors;
import org.eclipse.egit.ui.internal.commit.DiffDocument;
import org.eclipse.egit.ui.internal.commit.DiffRegionFormatter;
import org.eclipse.egit.ui.internal.commit.DiffViewer;
import org.eclipse.jface.text.Document;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jgit.diff.DiffDriver;
import org.eclipse.jgit.diff.DiffEntry;
import org.eclipse.jgit.diff.DiffEntry.ChangeType;
import org.eclipse.jgit.diff.RawText;
import org.eclipse.jgit.lib.Repository;
import org.eclipse.jgit.patch.FileHeader;
import org.eclipse.jgit.revwalk.RevCommit;
import org.eclipse.jgit.revwalk.RevWalk;
import org.eclipse.swt.SWT;
import org.eclipse.swt.layout.FillLayout;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Label;
import org.eclipse.ui.IActionBars;
import org.eclipse.ui.ISharedImages;
import org.eclipse.ui.editors.text.EditorsUI;
import org.eclipse.ui.part.ViewPart;
import xy.ai.conscious.core.LOG;
import xy.ai.workbench.Activator;
import xy.ai.workbench.ActiveEditorListener;
import xy.ai.workbench.view.ActionManager;
import xy.ai.workbench.view.ActionManager.ActionDescription;
import java.util.function.Consumer;
import org.eclipse.jface.action.Action;
import org.eclipse.jface.action.IAction;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.texteditor.ITextEditor;

public class DiffPanel extends ViewPart {
  public static final String ID = "xy.ai.workbench.view.diff.DiffPanel";
  private static final String DISABLED_MESSAGE = "Incremental diffs and snapshots are disabled";
  private static volatile DiffPanel enabledInstance;
  private Label statusLabel;
  @SuppressWarnings("restriction")
  private DiffViewer diffViewer;
  private final ActionManager act = new ActionManager();
  private ActionDescription syncAction;
  private final Consumer<ITextEditor> editorObserver = editor -> onEditorChange();

  @SuppressWarnings("restriction")
  @Override
  public void createPartControl(Composite parent) {
    parent.setLayout(new GridLayout(1, false));
    statusLabel = new Label(parent, SWT.NONE);
    statusLabel.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false));
    statusLabel.setText(DISABLED_MESSAGE);
    Composite diffSection = new Composite(parent, SWT.NONE);
    diffSection.setLayout(new FillLayout());
    diffViewer = new DiffViewer(parent, null, SWT.V_SCROLL | SWT.H_SCROLL);
    diffViewer.getControl().setLayoutData(new GridData(SWT.FILL, SWT.FILL, true, true));
    diffViewer.setDocument(new Document());
    makeActions();
    IActionBars bars = getViewSite().getActionBars();
    bars.getToolBarManager().add(createEnableAction());
    act.fillLocalToolBar(bars.getToolBarManager());
    bars.updateActionBars();
    Activator.getDefault().editorListener.addTextEditorObserver(editorObserver);
  }

  public static DiffPanel getEnabledInstance() {
    return enabledInstance;
  }

  private Action createEnableAction() {
    Action action = new Action("Incremental Diffs and Snapshots", IAction.AS_CHECK_BOX) {

      @Override
      public void run() {
        setFeatureEnabled(isChecked());
      }
    };
    action.setToolTipText("Toggle incremental diffs and snapshot creation");
    action.setImageDescriptor(PlatformUI.getWorkbench().getSharedImages().getImageDescriptor(ISharedImages.IMG_OBJ_FILE));
    action.setChecked(false);
    return action;
  }

  @SuppressWarnings("restriction")
  private void setFeatureEnabled(boolean enabled) {
    syncAction.setEnabled(enabled);
    if (enabled) {
      enabledInstance = this;
      statusLabel.setText("Empty");
      showLatestDiff();
    } else {
      if (enabledInstance == this)
        enabledInstance = null;
      statusLabel.setText(DISABLED_MESSAGE);
      diffViewer.unconfigure();
      diffViewer.setDocument(new Document());
    }
  }

  private void makeActions() {
    syncAction = act.create().toolbar().text("Sync", "Automatically show the latest diff on editor change").image(ISharedImages.IMG_ELCL_SYNCED).runnable(() -> {
      if (syncAction.isChecked())
        onEditorChange();
    });
    syncAction.done();
    syncAction.setChecked(false);
    syncAction.setEnabled(false);
  }

  public void onEditorChange() {
    if (this == enabledInstance && syncAction.isChecked())
      showLatestDiff();
  }

  private void showLatestDiff() {
    ActiveEditorListener editLst = Activator.getDefault().editorListener;
    Path path = editLst.resolveProjectPath();
    if (path == null)
      return;
    File projectPath = path.toFile();
    try {
      OpSnapshotter snap = new OpSnapshotter(projectPath);
      SnapshotResult result = snap.findLatest();
      if (result != null)
        onSnapshot(result, snap.getRepository());
    } catch (IOException e) {
      LOG.error(e.getMessage(), e);
    }
  }

  @SuppressWarnings("restriction")
  public void onSnapshot(SnapshotResult result, Repository repo) {
    if (this != enabledInstance || diffViewer.getControl().isDisposed() || !result.created())
      return;
    try {
      statusLabel.setText(result.chain() + " / " + result.ref());
      DiffDocument document = new DiffDocument();
      try (DiffRegionFormatter formatter = new Formatter(document);
        RevWalk walk = new RevWalk(repo)) {
        formatter.setRepository(repo);
        RevCommit oldC = walk.parseCommit(result.parent());
        RevCommit newC = walk.parseCommit(result.commit());
        formatter.format(oldC.getTree(), newC.getTree());
        formatter.flush();
        document.connect(formatter);
      }
      diffViewer.unconfigure();
      diffViewer.configure(new DiffViewer.Configuration(EditorsUI.getPreferenceStore()));
      diffViewer.setDocument(document);
    } catch (IOException e) {
      diffViewer.setDocument(new Document("Error loading diff: " + e.getMessage()));
    }
  }

  @Override
  public void dispose() {
    if (enabledInstance == this)
      enabledInstance = null;
    Activator.getDefault().editorListener.removeTextEditorObserver(editorObserver);
    super.dispose();
  }

  @Override
  public void setFocus() {
    diffViewer.getControl().setFocus();
  }

  @SuppressWarnings("restriction")
  private class Formatter extends DiffRegionFormatter {

    private Formatter(IDocument document) {
      super(document);
    }

    @Override
    public void format(FileHeader h, RawText a, RawText b, DiffDriver d) throws IOException {
      Predicate<? super String> pre = l -> !l.startsWith("--- ") && !l.startsWith("+++ ");
      String fil = new String(h.getBuffer(), StandardCharsets.UTF_8).lines().filter(pre).collect(Collectors.joining("\n", "", "\n"));
      byte[] headerLines = fil.getBytes(StandardCharsets.UTF_8);
      super.format(new FileHeader(headerLines, h.toEditList(), h.getPatchType()), a, b, d);
    }

    @Override
    protected void writeHunkHeader(int aStartLine, int aEndLine, int bStartLine, int bEndLine, String funcName) {
    }

    @Override
    protected void formatGitDiffFirstHeaderLine(ByteArrayOutputStream o, ChangeType type, String oldPath, String newPath) throws IOException {
      o.write((String.format("%-20s", oldPath) + "\n\n").getBytes());
    }

    @Override
    protected void formatIndexLine(OutputStream o, DiffEntry ent) throws IOException {
    }
  }
}
