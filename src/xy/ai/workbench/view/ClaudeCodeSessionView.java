package xy.ai.workbench.view;

import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.zip.CRC32;
import org.eclipse.core.resources.IFile;
import org.eclipse.jface.layout.TableColumnLayout;
import org.eclipse.jface.viewers.ArrayContentProvider;
import org.eclipse.jface.viewers.ColumnLabelProvider;
import org.eclipse.jface.viewers.ColumnWeightData;
import org.eclipse.jface.viewers.IStructuredSelection;
import org.eclipse.jface.viewers.StructuredSelection;
import org.eclipse.jface.viewers.TableViewer;
import org.eclipse.jface.viewers.TableViewerColumn;
import org.eclipse.swt.SWT;
import org.eclipse.swt.graphics.Color;
import org.eclipse.swt.graphics.GC;
import org.eclipse.swt.widgets.Event;
import org.eclipse.swt.layout.FillLayout;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Display;
import org.eclipse.swt.widgets.Table;
import org.eclipse.swt.widgets.TableColumn;
import org.eclipse.ui.IActionBars;
import org.eclipse.ui.ISharedImages;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.part.ViewPart;
import jakarta.inject.Inject;
import xy.ai.conscious.connector.claudecode.CCSession;
import xy.ai.conscious.connector.claudecode.CCSessionManager;
import xy.ai.conscious.connector.claudecode.CCSessionParameters;
import xy.ai.conscious.connector.claudecode.SessionState;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Reasoning;
import xy.ai.workbench.Activator;
import xy.ai.workbench.ActiveEditorListener;
import xy.ai.workbench.view.ActionManager.ActionDescription;

/**
 * Eclipse ViewPart that displays active Claude Code CLI sessions in real time.
 *
 * <h3>Layout</h3>
 * <ul>
 * <li>Single area containing a {@link TableViewer}.</li>
 * <li>Toolbar with a "Terminate" action for the selected session and a "Sync"
 * toggle that links the table selection to the currently focused editor.</li>
 * </ul>
 *
 * <h3>Table columns</h3>
 * <ol>
 * <li><b>ID</b> — abbreviated hash/UUID (first group).</li>
 * <li><b>State</b> — created / open / prompting / expired.</li>
 * <li><b>Detail</b> — live status information, see {@link #detailLabel}.</li>
 * </ol>
 *
 * <p>
 * The table is sorted by the time the last message was received (most recent
 * first); the "Create new session" dummy entry always stays on top. Double
 * clicking a row opens a popup with the full, copyable session details (full
 * id, TTL, model, effort, tools, systemprompt).
 * </p>
 *
 * <p>
 * The view registers a change listener with the {@link CCSessionManager} and
 * refreshes the table on any session state change. A periodic timer refreshes
 * the table every second so that the mm:ss countdown shown for
 * {@link SessionState#Open} sessions stays accurate, and so that the selection
 * can automatically fall back to "Create new session" once a synced session
 * expires.
 * </p>
 */
public class ClaudeCodeSessionView extends ViewPart {
  public static final String ID = "xy.ai.workbench.views.ClaudeCodeSessionView";
  private static final String B62 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
  private static final int TTL_REFRESH_INTERVAL_MS = 1_000;
  private static final int REFRESH_DEBOUNCE_MS = 500;
  private static final CCSession CNEW_LAUDE_CODE_SESSION = new CCSession(CCSessionManager.CREATE_NEW_MARKER, null, new CCSessionParameters(Path.of("", ""), "", null, Model.NONE, Reasoning.Disabled, AgentProfile.basic, "", CacheMode.Default, "none") {

    public String getHash() {
      return "Create new session";
    }
  });
  @Inject
  org.eclipse.ui.IWorkbench workbench;
  private TableViewer viewer;
  private TableColumnLayout tableLayout;
  private ActionManager act = new ActionManager();
  private ActionDescription syncAction;
  private CCSessionManager sessionManager;
  private ConfigManager cfg;
  private final java.util.function.Consumer<List<CCSession>> changeListener = sessions -> refreshAsync();
  private Runnable ttlRefreshRunnable;
  private boolean disposed = false;
  private boolean refreshScheduled = false;
  private long lastRefreshTime = 0;
  private Color selectionGray;
  private Path currentProjectPath;
  private String currentRelativeFilePath;

  @Override
  public void createPartControl(Composite parent) {
    sessionManager = Activator.getDefault().ccSessionManager;
    cfg = Activator.getDefault().cma.getManager();
    parent.setLayout(new FillLayout());
    // Table composite
    Composite tableComp = new Composite(parent, SWT.NONE);
    tableComp.setLayout(tableLayout = new TableColumnLayout());
    viewer = new TableViewer(tableComp, SWT.SINGLE | SWT.H_SCROLL | SWT.V_SCROLL | SWT.BORDER | SWT.FULL_SELECTION);
    Table table = viewer.getTable();
    table.setHeaderVisible(true);
    table.setLinesVisible(true);
    selectionGray = new Color(table.getDisplay(), 211, 211, 211);
    table.addListener(SWT.EraseItem, this::paintSelection);
    {
      createColumn("ID", 10).setLabelProvider(rowProvider(e -> idLabel(e)));
      createColumn("State", 35).setLabelProvider(rowProvider(e -> stateLabel(e)));
      createColumn("Detail", 55).setLabelProvider(rowProvider(e -> detailLabel(e)));
    }
    viewer.setContentProvider(ArrayContentProvider.getInstance());
    viewer.setInput(new ArrayList<CCSession>());
    viewer.addSelectionChangedListener(event -> {
      viewer.refresh();
      IStructuredSelection sel = viewer.getStructuredSelection();
      if (sel.isEmpty())
        sessionManager.setSelectedSessionUuid(null);
      else {
        CCSession s = (CCSession) sel.getFirstElement();
        sessionManager.setSelectedSessionUuid(s.getSessionUuid());
      }
    });
    viewer.addDoubleClickListener(event -> {
      IStructuredSelection sel = (IStructuredSelection) event.getSelection();
      if (!sel.isEmpty() && sel.getFirstElement() instanceof CCSession) {
        CCSession s = (CCSession) sel.getFirstElement();
        if (s != CNEW_LAUDE_CODE_SESSION)
          new SessionDetailDialog(viewer.getControl().getShell(), s).open();
      }
    });
    sessionManager.addChangeListener(changeListener);
    // Toolbar
    makeActions();
    IActionBars bars = getViewSite().getActionBars();
    act.fillLocalToolBar(bars.getToolBarManager());
    act.fillLocalPullDown(bars.getMenuManager());
    bars.updateActionBars();
    Activator.getDefault().editorListener.addTextEditorObserver(e -> updateCurrentEditor());
    updateCurrentEditor();
    ttlRefreshRunnable = new Runnable() {

      @Override
      public void run() {
        if (disposed)
          return;
        scheduleDebouncedRefresh();
        Display.getCurrent().timerExec(TTL_REFRESH_INTERVAL_MS, this);
      }
    };
    Display.getDefault().timerExec(TTL_REFRESH_INTERVAL_MS, ttlRefreshRunnable);
  }

  @Override
  public void dispose() {
    disposed = true;
    sessionManager.removeChangeListener(changeListener);
    Display.getDefault().timerExec(-1, ttlRefreshRunnable);
    if (selectionGray != null)
      selectionGray.dispose();
    super.dispose();
  }

  @Override
  public void setFocus() {
    viewer.getControl().setFocus();
  }

  private void makeActions() {
    syncAction = act.create().toolbar().text("Sync", "Link session selection to the focused editor").image(ISharedImages.IMG_ELCL_SYNCED).runnable(() -> {
      if (syncAction.isChecked())
        syncSelectionToCurrentFile();
    });
    syncAction.done();
    syncAction.setChecked(true);
    act.create().text("Terminate Session", "Terminates the selected CLI session").image(ISharedImages.IMG_TOOL_DELETE).toolbar().pullDown().selection(viewer, CCSession.class, session -> {
      sessionManager.terminateSessions(java.util.List.of(session.getID()));
    }).done();
  }

  private void updateCurrentEditor() {
    ActiveEditorListener edtlst = Activator.getDefault().editorListener;
    currentProjectPath = edtlst.resolveProjectPath();
    IFile editorFile = edtlst.getLastEditorFile();
    currentRelativeFilePath = editorFile != null ? editorFile.getProjectRelativePath().toString() : null;
    if (syncAction.isChecked())
      syncSelectionToCurrentFile();
  }

  private CCSession findAssociatedSession(List<CCSession> sessions) {
    List<String> tools = cfg.isInputEnabled(InputMode.Tools) ? Arrays.asList(cfg.getEnabledTools()) : List.of();
    for (CCSession s : sessions) {
      if (!s.isValid())
        continue;
      CCSessionParameters p = s.getParameters();
      if (p != null && p.equals(cfg, currentProjectPath, currentRelativeFilePath, tools))
        return s;
    }
    return null;
  }

  private void selectSession(CCSession session) {
    if (viewer == null || viewer.getControl().isDisposed())
      return;
    Object toSelect = session != null ? session : CNEW_LAUDE_CODE_SESSION;
    viewer.setSelection(new StructuredSelection(toSelect), true);
  }

  private void syncSelectionToCurrentFile() {
    if (viewer == null || viewer.getControl().isDisposed() || sessionManager == null)
      return;
    selectSession(findAssociatedSession(sessionManager.getSessions()));
  }

  private String idLabel(CCSession s) {
    String id = s.getID();
    if (id == null)
      return "";
    int dash = id.indexOf('-');
    return dash > 0 ? id.substring(0, dash) : id;
  }

  private String stateLabel(CCSession s) {
    if (SessionState.Prompting.equals(s.getState()) && s.getLastSentAt() != null) {
		long duration = Instant.now().toEpochMilli() - s.getLastSentAt().toEpochMilli();
		if(duration > 1000)
			duration = duration / 1000;
		return s.getState().name() + " (" + duration + ")";
	}
    if (SessionState.Open.equals(s.getState()))
      return formatMMSS(s.getRemainingTtlSeconds());
    return s.getState().name();
  }

  private ColumnLabelProvider rowProvider(java.util.function.Function<CCSession, String> text) {
    return new ColumnLabelProvider() {

      @Override
      public String getText(Object element) {
        return text.apply((CCSession) element);
      }

      @Override
      public Color getBackground(Object element) {
        return rowBackground((CCSession) element);
      }
    };
  }

  private boolean isLastMinute(CCSession s) {
    if (!SessionState.Open.equals(s.getState()))
      return false;
    long remaining = s.getRemainingTtlSeconds();
    return remaining >= 0 && remaining < 60;
  }

  private boolean isBlinkOn(CCSession s) {
    return s.getRemainingTtlSeconds() % 2 == 0;
  }

  private Color rowBackground(CCSession s) {
    if (viewer.getStructuredSelection().toList().contains(s))
      return selectionBackground(s);
    if (!SessionState.Open.equals(s.getState()) || s.getRemainingTtlSeconds() < 0)
      return null;
    Display display = viewer.getControl().getDisplay();
    boolean red = isLastMinute(s) && isBlinkOn(s);
    return display.getSystemColor(red ? SWT.COLOR_RED : SWT.COLOR_YELLOW);
  }

  private Color selectionBackground(CCSession s) {
    boolean red = isLastMinute(s) && isBlinkOn(s);
    return red ? viewer.getControl().getDisplay().getSystemColor(SWT.COLOR_RED) : selectionGray;
  }

  private void paintSelection(Event e) {
    if ((e.detail & SWT.SELECTED) == 0 || !(e.item.getData() instanceof CCSession))
      return;
    GC gc = e.gc;
    gc.setBackground(selectionBackground((CCSession) e.item.getData()));
    gc.setForeground(gc.getDevice().getSystemColor(SWT.COLOR_BLACK));
    gc.fillRectangle(e.x, e.y, e.width, e.height);
    e.detail &= ~SWT.SELECTED;
  }

  private static String formatMMSS(long totalSeconds) {
    if (totalSeconds < 0)
      return "--:--";
    long minutes = totalSeconds / 60;
    long seconds = totalSeconds % 60;
    return String.format("%02d:%02d", minutes, seconds);
  }

  private String detailLabel(CCSession s) {
    if (s.getState() == SessionState.Prompting) {
      if (!s.isLastRawLineProcessed() && s.getLastRawLine() != null)
        return abbreviateForDisplay(s.getLastRawLine());
      String msg = s.getLastParsedMessage();
      if (msg != null && !msg.isBlank())
        return msg;
    }
    String fileName = fileNameOf(s.getParameters().filePath);
    String title = s.getParameters().getTitle();
    if (fileName != null && !fileName.isBlank())
      return fileName + ": " + s.stats.print();
    return title != null && !title.isBlank() ? title : "—";
  }

  static String shortHash(String s) {
	CRC32 crc = new CRC32();
	crc.update(s.getBytes(StandardCharsets.UTF_8));
	long v = crc.getValue() % (62L * 62 * 62);
	char[] out = new char[3];
	for (int i = 2; i >= 0; i--) {
		out[i] = B62.charAt((int) (v % 62));
		v /= 62;
	}
	return new String(out);
  }
  
  private static String abbreviateForDisplay(String s) {
    if (s == null)
      return "null";
    String content = s.replaceAll("[\\[\\]{}\\r\\n\\t]\"", "");
    String shown = content.length() > 40 ? content.substring(0, 40) + "…" : content;
    return String.format("(%d c; %s) %s", s.length(), shortHash(s), shown);
  }

  private static String fileNameOf(String path) {
    if (path == null || path.isBlank())
      return null;
    int idx = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
    return idx >= 0 ? path.substring(idx + 1) : path;
  }

  private void refreshAsync() {
    Display display = PlatformUI.getWorkbench().getDisplay();
    if (display != null && !display.isDisposed())
      display.asyncExec(this::scheduleDebouncedRefresh);
  }

  private void scheduleDebouncedRefresh() {
    if (disposed || viewer.getControl().isDisposed() || refreshScheduled)
      return;
    long elapsed = System.currentTimeMillis() - lastRefreshTime;
    int delay = (int) Math.max(0, REFRESH_DEBOUNCE_MS - elapsed);
    refreshScheduled = true;
    Display.getCurrent().timerExec(delay, () -> {
      refreshScheduled = false;
      lastRefreshTime = System.currentTimeMillis();
      refreshTable();
    });
  }

  private void refreshTable() {
    if (viewer.getControl().isDisposed())
      return;
    List<CCSession> sessions = new ArrayList<>(sessionManager.getSessions());
    sessions.sort(Comparator.comparing(CCSession::getLastReceivedAt, Comparator.nullsLast(Comparator.reverseOrder())));
    List<CCSession> withDummy = new ArrayList<>();
    withDummy.add(CNEW_LAUDE_CODE_SESSION);
    withDummy.addAll(sessions);
    viewer.setInput(withDummy);
    viewer.refresh();
    if (syncAction.isChecked()) {
      IStructuredSelection currentSel = viewer.getStructuredSelection();
      Object selected = currentSel.getFirstElement();
      CCSession match = findAssociatedSession(sessions);
      Object desired = match != null ? match : CNEW_LAUDE_CODE_SESSION;
      if (selected != desired)
        selectSession(match);
    }
  }

  private TableViewerColumn createColumn(String label, int weight) {
    TableColumn col = new TableColumn(viewer.getTable(), SWT.NONE);
    col.setText(label);
    col.setMoveable(true);
    col.setResizable(true);
    col.setWidth(50);
    tableLayout.setColumnData(col, new ColumnWeightData(weight));
    return new TableViewerColumn(viewer, col);
  }
}
