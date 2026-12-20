package xy.ai.workbench.editor.outline;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.StringJoiner;
import java.util.function.Consumer;
import org.eclipse.jface.action.Action;
import org.eclipse.jface.action.IAction;
import org.eclipse.jface.action.IMenuCreator;
import org.eclipse.jface.layout.GridDataFactory;
import org.eclipse.jface.layout.GridLayoutFactory;
import org.eclipse.jface.resource.ImageDescriptor;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.viewers.ISelection;
import org.eclipse.jface.viewers.SelectionChangedEvent;
import org.eclipse.jface.viewers.StructuredSelection;
import org.eclipse.jface.viewers.TreeViewer;
import org.eclipse.jface.viewers.ViewerFilter;
import org.eclipse.swt.SWT;
import org.eclipse.swt.dnd.Clipboard;
import org.eclipse.swt.dnd.TextTransfer;
import org.eclipse.swt.dnd.Transfer;
import org.eclipse.swt.events.SelectionListener;
import org.eclipse.swt.graphics.Rectangle;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.Display;
import org.eclipse.swt.widgets.Event;
import org.eclipse.swt.widgets.Menu;
import org.eclipse.swt.widgets.MenuItem;
import org.eclipse.swt.widgets.Text;
import org.eclipse.swt.widgets.ToolItem;
import org.eclipse.ui.IActionBars;
import org.eclipse.ui.ISharedImages;
import org.eclipse.ui.PlatformUI;
import org.eclipse.ui.plugin.AbstractUIPlugin;
import org.eclipse.ui.views.contentoutline.ContentOutlinePage;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import xy.ai.conscious.connector.claudecode.YamlRenderer;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.workbench.Activator;
import xy.ai.workbench.editor.AITextEditor;
import xy.ai.workbench.editor.mdast.MarkdownDocument;
import xy.ai.workbench.editor.mdast.nodes.AbstractNode;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

public class MarkdownOutlinePage extends ContentOutlinePage {
  private final AITextEditor editor;
  private boolean syncingFromEditor;
  private Composite container;
  private TreeViewer viewer;
  private final RegexNodeFilter regexFilter = new RegexNodeFilter();
  private final NodeTypeFilter nodeTypeFilter = new NodeTypeFilter();
  private final YamlRenderer toolYaml = new YamlRenderer();

  public MarkdownOutlinePage(AITextEditor editor) {
    this.editor = editor;
  }

  @Override
  public void createControl(Composite parent) {
    container = new Composite(parent, SWT.NONE);
    container.setLayout(GridLayoutFactory.fillDefaults().margins(2, 2).spacing(0, 2).create());
    Text patternText = new Text(container, SWT.BORDER | SWT.SEARCH | SWT.ICON_CANCEL);
    patternText.setMessage("RegExp filter pattern…");
    patternText.setToolTipText("Regexp filter");
    patternText.setLayoutData(GridDataFactory.fillDefaults().grab(true, false).create());
    patternText.addModifyListener(e -> {
      regexFilter.setPattern(patternText.getText());
      refresh();
    });
    viewer = new TreeViewer(container, getTreeStyle());
    viewer.getControl().setLayoutData(GridDataFactory.fillDefaults().grab(true, true).create());
    viewer.setContentProvider(new MarkdownNavigatorContentProvider());
    viewer.setLabelProvider(new MarkdownNavigatorLabelProvider());
    viewer.setFilters(nodeTypeFilter, regexFilter);
    refresh();
    viewer.addSelectionChangedListener(this::onOutlineSelection);
    createCopyAction();
    createFilterAction();
  }

  private void createCopyAction() {
    ImageDescriptor image = PlatformUI.getWorkbench().getSharedImages().getImageDescriptor(ISharedImages.IMG_TOOL_COPY);
    addDropDownAction("Copy", "Copy outline content to the clipboard", image, this::populateCopyMenu);
  }

  private void populateCopyMenu(Menu menu) {
    MenuItem selected = new MenuItem(menu, SWT.PUSH);
    selected.setText("Selected");
    selected.addSelectionListener(SelectionListener.widgetSelectedAdapter(e -> copySelectionToClipboard(false)));
    MenuItem selectedTexts = new MenuItem(menu, SWT.PUSH);
    selectedTexts.setText("Selected texts");
    selectedTexts.setEnabled(isAlive(viewer) && !viewer.getSelection().isEmpty());
    selectedTexts.addSelectionListener(SelectionListener.widgetSelectedAdapter(e -> copySelectionToClipboard(true)));
  }

  private void copySelectionToClipboard(boolean textsOnly) {
    if (!isAlive(viewer))
      return;
    NodeElement root = (NodeElement) viewer.getInput();
    if (root == null)
      return;
    List<NodeElement> tops;
    ISelection selection = viewer.getSelection();
    if (selection instanceof StructuredSelection ssel && !ssel.isEmpty()) {
      List<NodeElement> selected = new ArrayList<>();
      for (Object o : ssel.toList()) if (o instanceof NodeElement ne)
        selected.add(ne);
      tops = topLevel(selected);
      tops.sort(Comparator.comparingInt(ne -> ne.node().getOffset()));
    } else if (textsOnly)
      return;
    else
      tops = List.of(root);
    StringJoiner contents = new StringJoiner(textsOnly ? "\n\n" : "\n");
    for (NodeElement ne : tops) {
      if (textsOnly)
        collectSelectedTexts(ne, contents);
      else {
        String text = extractText(ne);
        if (!text.isEmpty())
          contents.add(text);
      }
    }
    if (contents.length() == 0)
      return;
    Clipboard clipboard = new Clipboard(Display.getDefault());
    try {
      clipboard.setContents(new Object[] { contents.toString() }, new Transfer[] { TextTransfer.getInstance() });
    } finally {
      clipboard.dispose();
    }
  }

  private List<NodeElement> topLevel(List<NodeElement> selected) {
    Set<Node> selectedNodes = new LinkedHashSet<>();
    for (NodeElement ne : selected) selectedNodes.add(ne.node());
    List<NodeElement> result = new ArrayList<>();
    for (NodeElement ne : selected) {
      boolean ancestorSelected = false;
      for (Node p = ne.node().parent; p != null; p = p.parent) if (selectedNodes.contains(p)) {
        ancestorSelected = true;
        break;
      }
      if (!ancestorSelected)
        result.add(ne);
    }
    return result;
  }

  private void collectSelectedTexts(NodeElement ne, StringJoiner contents) {
    AbstractNode type = ne.node().instance;
    if (type == Elements.Agent.TEXT || type == Elements.Agent.THINKING) {
      // These sections already contain their paragraphs; copy the body only once.
      String text = readNodeText(ne).stripLeading();
      String marker = type.toString();
      if (text.startsWith(marker))
        addNonBlank(contents, text.substring(marker.length()));
      return;
    }
    if (type == Elements.Basics.PARAGRAPH) {
      addNonBlank(contents, readNodeText(ne));
      return;
    }
    if (type == Elements.Tools.TOOLUSE)
      addNonBlank(contents, extractToolReason(ne));
    for (NodeElement child : ne.children()) collectSelectedTexts(child, contents);
  }

  private static void addNonBlank(StringJoiner contents, String text) {
    if (!text.isBlank())
      contents.add(text.strip());
  }

  private static String readNodeText(NodeElement ne) {
    try {
      return ne.doc() == null ? "" : ne.doc().get(ne.node().getOffset(), ne.node().length());
    } catch (BadLocationException e) {
      return "";
    }
  }

  private String extractToolReason(NodeElement ne) {
    NodeElement[] children = ne.children();
    if (children.length == 0 || children[0].node().instance != Elements.Basics.SCRIPTBLOCK)
      return "";
    String block = readNodeText(children[0]).strip();
    int firstNewline = block.indexOf('\n');
    int lastNewline = block.lastIndexOf('\n');
    if (!block.startsWith("```") || firstNewline < 0 || lastNewline <= firstNewline || !block.substring(lastNewline + 1).equals("```"))
      return "";
    try {
      JsonNode call = toolYaml.readTree(block.substring(firstNewline + 1, lastNewline));
      if (call != null) {
        JsonNode reason = call.path("arguments").path(MCPClient.MCPC_REASON_ARGUMENT);
        if (reason.isTextual())
          return reason.textValue();
      }
    } catch (JsonProcessingException e) {
      // An incomplete or invalid tool call contributes no text.
    }
    return "";
  }

  private String extractText(NodeElement ne) {
    IDocument doc = ne.doc();
    Node node = ne.node();
    int offset = node.getOffset();
    int end = node.getEndOffset();
    if (doc == null || end <= offset)
      return "";
    try {
      StringBuilder sb = new StringBuilder();
      int cursor = offset;
      for (NodeElement child : ne.children()) {
        Node cn = child.node();
        int cStart = cn.getOffset();
        int cEnd = cn.getEndOffset();
        if (cStart > cursor)
          sb.append(doc.get(cursor, cStart - cursor));
        if (!isFiltered(child))
          sb.append(extractText(child));
        cursor = Math.max(cursor, cEnd);
      }
      if (end > cursor)
        sb.append(doc.get(cursor, end - cursor));
      return sb.toString();
    } catch (BadLocationException e) {
      return "";
    }
  }

  /*
	 * Whether {@code ne} is currently hidden by one of the active viewer filters.
	 */
  private boolean isFiltered(NodeElement ne) {
    if (!isAlive(viewer))
      return false;
    for (ViewerFilter filter : viewer.getFilters()) if (!filter.select(viewer, ne.parent(), ne))
      return true;
    return false;
  }

  private void createFilterAction() {
    ImageDescriptor image = AbstractUIPlugin.imageDescriptorFromPlugin(Activator.PLUGIN_ID, "icons/outline-filter.svg");
    addDropDownAction("Filters…", "Hide nodes by type", image, this::populateFilterMenu);
  }

  private void addDropDownAction(String label, String tooltip, ImageDescriptor image, Consumer<Menu> populateMenu) {
    IActionBars bars = getSite().getActionBars();
    if (bars == null)
      return;
    Action action = new Action(label, IAction.AS_DROP_DOWN_MENU) {

      @Override
      public void runWithEvent(Event event) {
        if (event.widget instanceof ToolItem item) {
          Menu menu = getMenuCreator().getMenu(item.getParent());
          Rectangle bounds = item.getBounds();
          menu.setLocation(item.getParent().toDisplay(bounds.x, bounds.y + bounds.height));
          menu.setVisible(true);
        }
      }
    };
    action.setImageDescriptor(image);
    action.setToolTipText(tooltip);
    action.setMenuCreator(new IMenuCreator() {
      private Menu menu;

      @Override
      public void dispose() {
        if (menu != null) {
          menu.dispose();
          menu = null;
        }
      }

      @Override
      public Menu getMenu(Control parent) {
        dispose();
        menu = new Menu(parent);
        populateMenu.accept(menu);
        return menu;
      }

      @Override
      public Menu getMenu(Menu parent) {
        return null;
      }
    });
    bars.getToolBarManager().add(action);
    bars.updateActionBars();
  }

  private void populateFilterMenu(Menu menu) {
    Set<AbstractNode> types = new LinkedHashSet<>();
    // Use the unfiltered tree so hidden types can still be toggled back on.
    if (isAlive(viewer) && viewer.getInput() instanceof NodeElement root)
      collectNodeTypes(root.node(), types);
    if (types.isEmpty()) {
      MenuItem item = new MenuItem(menu, SWT.PUSH);
      item.setText("No node types available");
      item.setEnabled(false);
      return;
    }
    for (AbstractNode type : types.stream().sorted(Comparator.comparing(MarkdownOutlinePage::typeLabel, String.CASE_INSENSITIVE_ORDER)).toList()) {
      MenuItem item = new MenuItem(menu, SWT.CHECK);
      item.setText(typeLabel(type).replace("&", "&&"));
      item.setSelection(nodeTypeFilter.isHidden(type));
      item.addSelectionListener(SelectionListener.widgetSelectedAdapter(e -> {
        nodeTypeFilter.setHidden(type, item.getSelection());
        viewer.refresh();
      }));
    }
  }

  private static String typeLabel(AbstractNode type) {
    return type.toString().strip();
  }

  private static void collectNodeTypes(Node parent, Set<AbstractNode> types) {
    for (Node child : parent.children) {
      types.add(child.instance);
      collectNodeTypes(child, types);
    }
  }

  private void onOutlineSelection(SelectionChangedEvent event) {
    if (syncingFromEditor)
      return;
    if (event.getSelection() instanceof StructuredSelection sel && sel.getFirstElement() instanceof NodeElement ne)
      editor.selectAndRevealNode(ne.node());
  }

  public void refresh() {
    if (!isAlive(viewer))
      return;
    MarkdownDocument ast = editor.getUpdateManager().getAst();
    if (ast == null || ast.getRoot() == null)
      return;
    NodeElement current = (NodeElement) viewer.getInput();
    IDocument document = editor.getUpdateManager().getDocument();
    if (current == null || current.node() != ast.getRoot() || current.doc() != document)
      viewer.setInput(new NodeElement(ast.getRoot(), document, null));
    else
      viewer.refresh();
  }

  public void selectNodeForOffset(int offset) {
    if (!isAlive(viewer) || !(viewer.getInput() instanceof NodeElement root))
      return;
    MarkdownDocument ast = editor.getUpdateManager().getAst();
    if (ast == null || ast.getRoot() == null)
      return;
    Node node = ast.find(offset, offset).getNode();
    if (node == null || node.instance == Elements.ROOT)
      return;
    NodeElement child = findNearestPresentAncestor(root, node);
    if (child == null)
      return;
    var sel = viewer.getSelection();
    if (sel instanceof StructuredSelection ssel && child.equals(ssel.getFirstElement()))
      return;
    Display.getDefault().asyncExec(() -> {
      syncingFromEditor = true;
      try {
        viewer.setSelection(new StructuredSelection(child), true);
      } finally {
        syncingFromEditor = false;
      }
    });
  }

  private NodeElement findNearestPresentAncestor(NodeElement root, Node node) {
    for (Node n = node; n != null && n.instance != Elements.ROOT; n = n.parent) {
      NodeElement match = root.find(n);
      if (match != null)
        return match;
    }
    return null;
  }

  private boolean isAlive(TreeViewer v) {
    return v != null && v.getControl() != null && !v.getControl().isDisposed();
  }

  @Override
  protected TreeViewer getTreeViewer() {
    return viewer;
  }

  @Override
  public Control getControl() {
    return container;
  }

  @Override
  public void setFocus() {
    if (isAlive(viewer))
      viewer.getControl().setFocus();
  }

  @Override
  public ISelection getSelection() {
    return isAlive(viewer) ? viewer.getSelection() : StructuredSelection.EMPTY;
  }

  @Override
  public void setSelection(ISelection selection) {
    if (isAlive(viewer))
      viewer.setSelection(selection);
  }
}
