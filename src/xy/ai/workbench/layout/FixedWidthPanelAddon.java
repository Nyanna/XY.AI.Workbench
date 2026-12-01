package xy.ai.workbench.layout;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.eclipse.e4.core.di.annotations.Optional;
import org.eclipse.e4.ui.di.UIEventTopic;
import org.eclipse.e4.ui.di.UISynchronize;
import org.eclipse.e4.ui.model.application.ui.MUIElement;
import org.eclipse.e4.ui.model.application.ui.advanced.MArea;
import org.eclipse.e4.ui.model.application.ui.advanced.MPerspective;
import org.eclipse.e4.ui.model.application.ui.advanced.MPerspectiveStack;
import org.eclipse.e4.ui.model.application.ui.basic.MPartSashContainer;
import org.eclipse.e4.ui.model.application.ui.basic.MPartSashContainerElement;
import org.eclipse.e4.ui.model.application.ui.basic.MWindow;
import org.eclipse.e4.ui.workbench.UIEvents;
import org.eclipse.e4.ui.workbench.modeling.EModelService;
import org.eclipse.swt.events.ControlListener;
import org.eclipse.swt.graphics.Rectangle;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.Shell;
import org.eclipse.ui.IPageLayout;
import org.osgi.service.event.Event;
import jakarta.inject.Inject;

/**
 * Keeps the size of configured panels (along the axis of the sash they share
 * with the editor area) constant; the remaining space goes to the other
 * children of that sash.
 * <p>
 * SashLayout distributes space proportionally to the containerData weights.
 * Weights are therefore rewritten in pixel units, so that they sum up to the
 * available space. Sizes are computed top-down from the root sash composite,
 * because nested sash rectangles are still stale while the root composite is
 * being resized (resize events precede the layout).
 * <p>
 * A size is pinned in the persisted state of the fixed sash child. It is
 * re-pinned whenever its containerData differs from the last value written by
 * this addon, i.e. when the user dragged the sash.
 */
public class FixedWidthPanelAddon {
  private static final List<String> FIXED_ELEMENT_IDS = List.of("org.eclipse.ui.navigator.ProjectExplorer", "xy.ai.workbench.view.AISessionView");
  private static final String PINNED_SIZE_KEY = "xy.ai.workbench.fixedPanelSize";
  private static final String APPLIED_DATA_KEY = "xy.ai.workbench.appliedContainerData";
  private static final String LISTENER_KEY = FixedWidthPanelAddon.class.getName();
  private static final int DEFAULT_SASH_WIDTH = 5;
  private static final int MAX_SASH_WIDTH = 20;
  private static final int MIN_GROWING_SIZE = 50;
  private static final int DEFAULT_WEIGHT = 100;
  @Inject
  private EModelService modelService;
  @Inject
  private UISynchronize uiSync;
  private final Set<MWindow> pendingWindows = new HashSet<>();
  private boolean adjusting;

  @Inject
  @Optional
  private void handleWidgetSet(@UIEventTopic(UIEvents.UIElement.TOPIC_WIDGET) Event event) {
    Object element = event.getProperty(UIEvents.EventTags.ELEMENT);
    if (element instanceof MWindow window && window.getWidget() != null)
      scheduleApply(window);
    else if (element instanceof MPartSashContainer container && !(container instanceof MArea) && container.getWidget() instanceof Composite composite && !composite.isDisposed()) {
      attachResizeListener(container, composite);
      scheduleApply(container);
    }
  }

  @Inject
  @Optional
  private void handleContainerData(@UIEventTopic(UIEvents.UIElement.TOPIC_CONTAINERDATA) Event event) {
    handleSashChildChange(event);
  }

  @Inject
  @Optional
  private void handleVisible(@UIEventTopic(UIEvents.UIElement.TOPIC_VISIBLE) Event event) {
    handleSashChildChange(event);
  }

  @Inject
  @Optional
  private void handleToBeRendered(@UIEventTopic(UIEvents.UIElement.TOPIC_TOBERENDERED) Event event) {
    handleSashChildChange(event);
  }

  @Inject
  @Optional
  private void handleChildren(@UIEventTopic(UIEvents.ElementContainer.TOPIC_CHILDREN) Event event) {
    if (!adjusting && event.getProperty(UIEvents.EventTags.ELEMENT) instanceof MPartSashContainer container)
      scheduleApply(container);
  }

  @Inject
  @Optional
  private void handlePerspectiveSwitch(@UIEventTopic(UIEvents.ElementContainer.TOPIC_SELECTEDELEMENT) Event event) {
    if (event.getProperty(UIEvents.EventTags.ELEMENT) instanceof MPerspectiveStack stack)
      scheduleApply(stack);
  }

  private void handleSashChildChange(Event event) {
    if (adjusting || !(event.getProperty(UIEvents.EventTags.ELEMENT) instanceof MUIElement element))
      return;
    // MElementContainer<MUIElement> is not convertible to MPartSashContainer
    Object parent = element.getParent();
    if (parent instanceof MPartSashContainer)
      scheduleApply(element);
  }

  /**
   * Deferred and coalesced: SashLayout sets the weights of both sash neighbours
   * one after another while dragging, only afterwards they are consistent.
   */
  private void scheduleApply(MUIElement element) {
    MWindow window = element instanceof MWindow w ? w : modelService.getTopLevelWindowFor(element);
    if (window == null || !pendingWindows.add(window))
      return;
    uiSync.asyncExec(() -> {
      pendingWindows.remove(window);
      applyWindow(window);
    });
  }

  private void applyWindow(MWindow window) {
    if (!(window.getWidget() instanceof Shell shell) || shell.isDisposed())
      return;
    MPerspective perspective = modelService.getActivePerspective(window);
    MUIElement searchRoot = perspective != null ? perspective : window;
    for (MPartSashContainer container : modelService.findElements(searchRoot, null, MPartSashContainer.class, null)) {
      if (container instanceof MArea || !(container.getWidget() instanceof Composite composite) || composite.isDisposed())
        continue;
      attachResizeListener(container, composite);
      applyRoot(container, composite);
    }
  }

  /**
   * The resize event of the root sash composite arrives before its SashLayout
   * runs, so weights set here are used by the very next layout pass.
   */
  private void attachResizeListener(MPartSashContainer container, Composite composite) {
    if (composite.getData(LISTENER_KEY) != null)
      return;
    composite.setData(LISTENER_KEY, Boolean.TRUE);
    composite.addControlListener(ControlListener.controlResizedAdapter(e -> {
      if (!adjusting && container.getWidget() == composite)
        applyRoot(container, composite);
    }));
  }

  private void applyRoot(MPartSashContainer root, Composite composite) {
    Rectangle area = composite.getClientArea();
    if (area.width <= 0 || area.height <= 0)
      return;
    Map<MPartSashContainer, Set<MPartSashContainerElement>> fixedChildren = collectFixedChildren(root);
    if (fixedChildren.isEmpty())
      return;
    // before the shell is shown the client area may be a preliminary size
    boolean pinAllowed = composite.isVisible();
    adjusting = true;
    try {
      layoutLevel(root, area.width, area.height, fixedChildren, pinAllowed);
    } finally {
      adjusting = false;
    }
  }

  private Map<MPartSashContainer, Set<MPartSashContainerElement>> collectFixedChildren(MPartSashContainer root) {
    Map<MPartSashContainer, Set<MPartSashContainerElement>> result = new HashMap<>();
    MUIElement editorArea = findInLayout(root, IPageLayout.ID_EDITOR_AREA);
    if (editorArea == null)
      return result;
    for (String id : FIXED_ELEMENT_IDS) {
      MUIElement fixedElement = findInLayout(root, id);
      FixedChild fixedChild = fixedElement != null ? findFixedSashChild(fixedElement, editorArea) : null;
      if (fixedChild != null)
        result.computeIfAbsent(fixedChild.container(), k -> new HashSet<>()).add(fixedChild.child());
    }
    return result;
  }

  /**
   * Prefers the placeholder in the layout over the shared element (parent null).
   */
  private MUIElement findInLayout(MUIElement root, String id) {
    for (MUIElement element : modelService.findElements(root, id, MUIElement.class, null)) if (element.getParent() != null && element.isToBeRendered())
      return element;
    return null;
  }

  private record FixedChild(MPartSashContainer container, MPartSashContainerElement child) {
  }

  private FixedChild findFixedSashChild(MUIElement fixedElement, MUIElement editorArea) {
    List<MUIElement> fixedChain = ancestorChain(fixedElement);
    List<MUIElement> editorChain = ancestorChain(editorArea);
    for (int i = 0; i < fixedChain.size(); i++) {
      int j = editorChain.indexOf(fixedChain.get(i));
      if (j < 0)
        continue;
      if (i > 0 && j > 0 && fixedChain.get(i) instanceof MPartSashContainer container && fixedChain.get(i - 1) instanceof MPartSashContainerElement child && child != editorChain.get(j - 1))
        return new FixedChild(container, child);
      return null;
    }
    return null;
  }

  private List<MUIElement> ancestorChain(MUIElement element) {
    List<MUIElement> chain = new ArrayList<>();
    for (MUIElement current = element; current != null; current = current.getParent()) chain.add(current);
    return chain;
  }

  /**
   * Mirrors SashLayout.tileSubNodes for the sizes along the container axis.
   */
  private void layoutLevel(MPartSashContainer container, int width, int height, Map<MPartSashContainer, Set<MPartSashContainerElement>> fixedChildren, boolean pinAllowed) {
    List<MPartSashContainerElement> visible = visibleChildren(container);
    if (visible.isEmpty())
      return;
    boolean horizontal = container.isHorizontal();
    int available = (horizontal ? width : height) - (visible.size() - 1) * sashWidth(container, visible);
    if (available <= 0)
      return;
    int[] sizes = currentSizes(visible, available);
    Set<MPartSashContainerElement> fixed = fixedChildren.get(container);
    if (fixed != null) {
      sizes = fixedSizes(visible, fixed, sizes, available, pinAllowed);
      applySizes(visible, sizes);
    }
    for (int i = 0; i < visible.size(); i++) if (visible.get(i) instanceof MPartSashContainer nested && nested.getWidget() instanceof Rectangle)
      layoutLevel(nested, horizontal ? sizes[i] : width, horizontal ? height : sizes[i], fixedChildren, pinAllowed);
  }

  private int[] fixedSizes(List<MPartSashContainerElement> visible, Set<MPartSashContainerElement> fixed, int[] current, int available, boolean pinAllowed) {
    int n = visible.size();
    int[] sizes = new int[n];
    int fixedSum = 0;
    long growingCurrentSum = 0;
    int growingCount = 0;
    for (int i = 0; i < n; i++) {
      if (fixed.contains(visible.get(i))) {
        sizes[i] = pinnedSize(visible.get(i), current[i], pinAllowed);
        fixedSum += sizes[i];
      } else {
        growingCurrentSum += current[i];
        growingCount++;
      }
    }
    if (growingCount == 0)
      return current;
    // shrink only temporarily, the pinned sizes stay untouched
    int maxFixed = Math.max(0, available - MIN_GROWING_SIZE);
    if (fixedSum > maxFixed) {
      int scaledSum = 0;
      for (int i = 0; i < n; i++) if (fixed.contains(visible.get(i))) {
        sizes[i] = (int) ((long) sizes[i] * maxFixed / fixedSum);
        scaledSum += sizes[i];
      }
      fixedSum = scaledSum;
    }
    int remaining = available - fixedSum;
    int distributed = 0;
    int lastGrowing = -1;
    for (int i = 0; i < n; i++) {
      if (fixed.contains(visible.get(i)))
        continue;
      sizes[i] = growingCurrentSum > 0 ? (int) (remaining * current[i] / growingCurrentSum) : remaining / growingCount;
      distributed += sizes[i];
      lastGrowing = i;
    }
    sizes[lastGrowing] += remaining - distributed;
    return sizes;
  }

  private int pinnedSize(MPartSashContainerElement child, int currentSize, boolean pinAllowed) {
    Object applied = child.getTransientData().get(APPLIED_DATA_KEY);
    boolean changedByUser = applied != null && !applied.equals(child.getContainerData());
    Integer pinned = parseInt(child.getPersistedState().get(PINNED_SIZE_KEY));
    if (pinned != null && pinned > 0 && !changedByUser)
      return pinned;
    if (pinAllowed && currentSize > 0)
      child.getPersistedState().put(PINNED_SIZE_KEY, Integer.toString(currentSize));
    return currentSize;
  }

  private void applySizes(List<MPartSashContainerElement> visible, int[] sizes) {
    for (int i = 0; i < visible.size(); i++) {
      MPartSashContainerElement child = visible.get(i);
      String data = Integer.toString(sizes[i]);
      if (!data.equals(child.getContainerData()))
        child.setContainerData(data);
      child.getTransientData().put(APPLIED_DATA_KEY, data);
    }
  }

  private int[] currentSizes(List<MPartSashContainerElement> visible, int available) {
    int n = visible.size();
    double totalWeight = 0;
    for (MPartSashContainerElement child : visible) totalWeight += weightOf(child);
    int[] sizes = new int[n];
    for (int i = 0; i < n; i++) sizes[i] = totalWeight > 0 ? (int) (available * weightOf(visible.get(i)) / totalWeight + 0.5) : available / n;
    return sizes;
  }

  /**
   * Measured from the gap between two laid out neighbours, as the sash width depends on SashLayout/CSS.
   */
  private int sashWidth(MPartSashContainer container, List<MPartSashContainerElement> visible) {
    if (visible.size() < 2)
      return DEFAULT_SASH_WIDTH;
    Rectangle a = boundsOf(visible.get(0).getWidget());
    Rectangle b = boundsOf(visible.get(1).getWidget());
    if (a == null || b == null || a.isEmpty() || b.isEmpty())
      return DEFAULT_SASH_WIDTH;
    int gap = container.isHorizontal() ? b.x - (a.x + a.width) : b.y - (a.y + a.height);
    return gap >= 0 && gap <= MAX_SASH_WIDTH ? gap : DEFAULT_SASH_WIDTH;
  }

  private static Rectangle boundsOf(Object widget) {
    if (widget instanceof Control control)
      return control.isDisposed() ? null : control.getBounds();
    return widget instanceof Rectangle rectangle ? rectangle : null;
  }

  private static List<MPartSashContainerElement> visibleChildren(MPartSashContainer container) {
    List<MPartSashContainerElement> visible = new ArrayList<>();
    for (MPartSashContainerElement child : container.getChildren()) if (child.isToBeRendered() && child.isVisible())
      visible.add(child);
    return visible;
  }

  private static int weightOf(MUIElement element) {
    Integer weight = parseInt(element.getContainerData());
    return weight != null ? weight : DEFAULT_WEIGHT;
  }

  private static Integer parseInt(String value) {
    if (value == null || value.isBlank())
      return null;
    try {
      return Integer.valueOf(value.trim());
    } catch (NumberFormatException e) {
      return null;
    }
  }
}
