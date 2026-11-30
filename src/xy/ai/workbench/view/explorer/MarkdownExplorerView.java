package xy.ai.workbench.view.explorer;

import org.eclipse.core.resources.IFile;
import org.eclipse.core.resources.IResourceChangeEvent;
import org.eclipse.core.resources.IResourceChangeListener;
import org.eclipse.core.resources.ResourcesPlugin;
import org.eclipse.jface.viewers.IOpenListener;
import org.eclipse.jface.viewers.ISelection;
import org.eclipse.jface.viewers.IStructuredSelection;
import org.eclipse.jface.viewers.OpenEvent;
import org.eclipse.jface.viewers.TreeViewer;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Display;
import org.eclipse.ui.IEditorPart;
import org.eclipse.ui.IPartListener2;
import org.eclipse.ui.IWorkbenchPage;
import org.eclipse.ui.IWorkbenchPart;
import org.eclipse.ui.IWorkbenchPartReference;
import org.eclipse.ui.PartInitException;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.ide.IDE;
import org.eclipse.ui.ide.ResourceUtil;
import org.eclipse.ui.navigator.CommonNavigator;
import org.eclipse.ui.navigator.CommonViewer;
import xy.ai.conscious.core.LOG;
import java.io.ByteArrayInputStream;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import org.eclipse.core.commands.AbstractHandler;
import org.eclipse.core.commands.ExecutionEvent;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFolder;
import org.eclipse.core.resources.IResource;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.Path;
import org.eclipse.jface.action.Action;
import org.eclipse.jface.dialogs.IInputValidator;
import org.eclipse.jface.dialogs.InputDialog;
import org.eclipse.jface.dialogs.MessageDialog;
import org.eclipse.jface.window.Window;
import org.eclipse.ui.ISharedImages;
import org.eclipse.ui.handlers.IHandlerService;
import java.util.function.Consumer;
import org.eclipse.core.resources.IResourceDelta;
import org.eclipse.core.runtime.IAdaptable;
import org.eclipse.jface.action.ActionContributionItem;
import org.eclipse.jface.action.ContributionManager;
import org.eclipse.jface.action.IAction;
import org.eclipse.jface.action.IContributionItem;
import org.eclipse.jface.action.IMenuManager;
import org.eclipse.ui.IEditorDescriptor;
import org.eclipse.ui.IMemento;
import org.eclipse.ui.IViewSite;

public class MarkdownExplorerView extends CommonNavigator {
  private static final String FILTERS_ACTION_CLASS = "SelectFiltersAction";
  private static final String DEFAULT_TEXT_EDITOR_ID = "org.eclipse.ui.DefaultTextEditor";
  private final ExplorerConfiguration configuration = new ExplorerConfiguration();
  private final Consumer<ExplorerProvider> configurationListener = this::onProviderChanged;
  private IResourceChangeListener resourceChangeListener;
  private IPartListener2 editorFocusListener;

  @Override
  public void init(IViewSite aSite, IMemento aMemento) throws PartInitException {
    super.init(aSite, aMemento);
    if (aMemento != null)
      configuration.loadState(aMemento);
  }

  @Override
  public void saveState(IMemento aMemento) {
    super.saveState(aMemento);
    configuration.saveState(aMemento);
  }

  // the configuration must be available before CNF sets the initial input
  @Override
  protected CommonViewer createCommonViewerObject(Composite aParent) {
    CommonViewer viewer = super.createCommonViewerObject(aParent);
    viewer.setData(ExplorerContentProvider.CONFIGURATION_KEY, configuration);
    return viewer;
  }

  @Override
  public void createPartControl(Composite aParent) {
    super.createPartControl(aParent);
    CommonViewer viewer = getCommonViewer();
    viewer.setComparator(new ExplorerComparator(configuration));
    viewer.setInput(ResourcesPlugin.getWorkspace().getRoot());
    configuration.addListener(configurationListener);
    resourceChangeListener = event -> {
      refreshAffectedFilteredFiles(event.getDelta());
      Display.getDefault().asyncExec(this::refreshViewer);
    };
    ResourcesPlugin.getWorkspace().addResourceChangeListener(resourceChangeListener, IResourceChangeEvent.POST_CHANGE);
    trackFocusedProject();
    createNewFileAction();
    createRefreshAction();
    replaceFiltersAction();
    registerRenameHandler();
  }

  private void refreshViewer() {
    CommonViewer viewer = getCommonViewer();
    if (viewer != null && !viewer.getControl().isDisposed())
      viewer.refresh();
  }

  private void refreshAffectedFilteredFiles(IResourceDelta delta) {
    if (delta == null)
      return;
    for (ExplorerProvider provider : configuration.getProviders()) if (provider instanceof FilteredFilesProvider && provider.isEnabled() && ((FilteredFilesProvider) provider).isAffectedBy(delta))
      ((FilteredFilesProvider) provider).refresh();
  }

  private void onProviderChanged(ExplorerProvider provider) {
    Display.getDefault().asyncExec(() -> {
      CommonViewer viewer = getCommonViewer();
      if (viewer == null || viewer.getControl().isDisposed())
        return;
      if (provider instanceof FilteredFilesProvider)
        viewer.refresh(((FilteredFilesProvider) provider).getGroup());
      else
        viewer.refresh();
    });
  }

  private void trackFocusedProject() {
    IWorkbenchPage page = getSite().getPage();
    editorFocusListener = new IPartListener2() {

      @Override
      public void partActivated(IWorkbenchPartReference partRef) {
        IWorkbenchPart part = partRef.getPart(false);
        if (part instanceof IEditorPart)
          onEditorFocused((IEditorPart) part);
      }
    };
    page.addPartListener(editorFocusListener);
    IEditorPart activeEditor = page.getActiveEditor();
    if (activeEditor != null)
      onEditorFocused(activeEditor);
  }

  private void onEditorFocused(IEditorPart editor) {
    IFile file = ResourceUtil.getFile(editor.getEditorInput());
    if (file == null)
      return;
    if (!file.getProject().equals(ProjectFilter.getFocusedProject())) {
      ProjectFilter.setFocusedProject(file.getProject());
      getCommonViewer().refresh();
    }
  }

  @Override
  protected void initListeners(TreeViewer viewer) {
    super.initListeners(viewer);
    viewer.addOpenListener(new IOpenListener() {

      @Override
      public void open(OpenEvent event) {
        ISelection selection = event.getSelection();
        if (selection instanceof IStructuredSelection) {
          Object element = ((IStructuredSelection) selection).getFirstElement();
          if (element instanceof IFile)
            openFile((IFile) element);
          else if (element instanceof FilteredFileEntry)
            openEntry((FilteredFileEntry) element);
        }
      }
    });
  }

  private void openFile(IFile file) {
    IWorkbenchPage page = PlatformUI.getWorkbench().getActiveWorkbenchWindow().getActivePage();
    try {
      IDE.openEditor(page, file);
    } catch (PartInitException e) {
      LOG.error(e.getMessage(), e);
    }
  }

  private void openEntry(FilteredFileEntry entry) {
    if (entry.getWorkspaceFile() != null) {
      openFile(entry.getWorkspaceFile());
      return;
    }
    IEditorDescriptor descriptor = PlatformUI.getWorkbench().getEditorRegistry().getDefaultEditor(entry.getName());
    String editorId = descriptor != null ? descriptor.getId() : DEFAULT_TEXT_EDITOR_ID;
    try {
      IDE.openEditor(getSite().getPage(), entry.getPath().toUri(), editorId, true);
    } catch (PartInitException e) {
      LOG.error(e.getMessage(), e);
    }
  }

  private void createNewFileAction() {
    Action newAction = new Action("New") {

      @Override
      public void run() {
        createNewMarkdownFile();
      }
    };
    newAction.setToolTipText("New Markdown file in the selected directory");
    newAction.setImageDescriptor(PlatformUI.getWorkbench().getSharedImages().getImageDescriptor(ISharedImages.IMG_TOOL_NEW_WIZARD));
    getViewSite().getActionBars().getToolBarManager().add(newAction);
    getViewSite().getActionBars().updateActionBars();
  }

  private void createRefreshAction() {
    Action refreshAction = new Action("Refresh") {

      @Override
      public void run() {
        for (ExplorerProvider provider : configuration.getProviders()) if (provider instanceof FilteredFilesProvider && provider.isEnabled())
          ((FilteredFilesProvider) provider).refresh();
        refreshViewer();
      }
    };
    refreshAction.setToolTipText("Rescan the filtered files and refresh the explorer");
    getViewSite().getActionBars().getMenuManager().add(refreshAction);
  }

  /**
   * Replaces the CNF "Filters and Customizations" menu entry to open the extended dialog.
   */
  private void replaceFiltersAction() {
    IMenuManager menu = getViewSite().getActionBars().getMenuManager();
    Action action = new Action("Filters and Customizations...") {

      @Override
      public void run() {
        new ExplorerCustomizationDialog(getCommonViewer(), configuration).open();
      }
    };
    IContributionItem[] items = menu.getItems();
    for (int i = 0; i < items.length; i++) {
      if (!(items[i] instanceof ActionContributionItem))
        continue;
      IAction original = ((ActionContributionItem) items[i]).getAction();
      if (original != null && FILTERS_ACTION_CLASS.equals(original.getClass().getSimpleName()) && menu instanceof ContributionManager) {
        action.setText(original.getText());
        action.setToolTipText(original.getToolTipText());
        action.setImageDescriptor(original.getImageDescriptor());
        menu.remove(items[i]);
        ((ContributionManager) menu).insert(i, new ActionContributionItem(action));
        getViewSite().getActionBars().updateActionBars();
        return;
      }
    }
    menu.add(action);
    getViewSite().getActionBars().updateActionBars();
  }

  private IResource getSelectedResource() {
    ISelection selection = getCommonViewer().getSelection();
    if (selection instanceof IStructuredSelection) {
      Object element = ((IStructuredSelection) selection).getFirstElement();
      if (element instanceof IResource)
        return (IResource) element;
      if (element instanceof IAdaptable)
        return ((IAdaptable) element).getAdapter(IResource.class);
    }
    return null;
  }

  private void createNewMarkdownFile() {
    IResource selected = getSelectedResource();
    IContainer dir = null;
    if (selected instanceof IContainer)
      dir = (IContainer) selected;
    else if (selected != null)
      dir = selected.getParent();
    if (dir == null || !dir.exists()) {
      MessageDialog.openInformation(getSite().getShell(), "New Markdown file", "Please select a directory first.");
      return;
    }
    String name = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyMMdd.HHmmss")) + ".md";
    IFile file = dir.getFile(new Path(name));
    try {
      if (!file.exists())
        file.create(new ByteArrayInputStream(new byte[0]), true, null);
      getCommonViewer().refresh();
      getCommonViewer().setSelection(new org.eclipse.jface.viewers.StructuredSelection(file), true);
      openFile(file);
    } catch (CoreException e) {
      LOG.error(e.getMessage(), e);
    }
  }

  private void registerRenameHandler() {
    IHandlerService handlerService = getSite().getService(IHandlerService.class);
    if (handlerService == null)
      return;
    handlerService.activateHandler("org.eclipse.ui.edit.rename", new AbstractHandler() {

      @Override
      public Object execute(ExecutionEvent event) {
        renameSelected();
        return null;
      }
    });
  }

  private void renameSelected() {
    IResource resource = getSelectedResource();
    if (!(resource instanceof IFile) && !(resource instanceof IFolder))
      return;
    IContainer parent = resource.getParent();
    IInputValidator validator = newName -> {
      if (newName == null || newName.trim().isEmpty())
        return "Name must not be empty";
      if (newName.contains("/") || newName.contains("\\"))
        return "Name must not contain path separators";
      if (!newName.equals(resource.getName()) && parent.findMember(newName) != null)
        return "A resource with this name already exists";
      return null;
    };
    InputDialog dialog = new InputDialog(getSite().getShell(), "Rename", "New name for '" + resource.getName() + "':", resource.getName(), validator);
    if (dialog.open() != Window.OK)
      return;
    String newName = dialog.getValue().trim();
    if (newName.equals(resource.getName()))
      return;
    try {
      resource.move(parent.getFullPath().append(newName), IResource.KEEP_HISTORY, null);
      getCommonViewer().refresh();
    } catch (CoreException e) {
      LOG.error(e.getMessage(), e);
      MessageDialog.openError(getSite().getShell(), "Rename", e.getMessage());
    }
  }

  @Override
  public void dispose() {
    if (resourceChangeListener != null)
      ResourcesPlugin.getWorkspace().removeResourceChangeListener(resourceChangeListener);
    if (editorFocusListener != null && getSite() != null && getSite().getPage() != null)
      getSite().getPage().removePartListener(editorFocusListener);
    configuration.removeListener(configurationListener);
    configuration.dispose();
    super.dispose();
  }
}
