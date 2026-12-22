package xy.ai.workbench.eclipse;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.io.File;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;
import org.eclipse.core.resources.IFile;
import org.eclipse.core.runtime.IPath;
import org.eclipse.ui.IFileEditorInput;
import org.eclipse.ui.IMemento;
import org.eclipse.ui.texteditor.ITextEditor;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.OutputMode;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.model.Reasoning;
import xy.ai.workbench.ActiveEditorListener;
import java.nio.file.Files;
import org.eclipse.ui.IWorkbench;
import org.eclipse.ui.IWorkbenchListener;
import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
import xy.ai.conscious.harness.FrozenConfig;

/**
 * Tests the editor dependent configuration handling of
 * {@link ConfigManagerAdapter}: switching between editors, the default config
 * (used while no file editor is active), copy-on-write of editor configs and
 * persisting / restoring the default config.
 * <p>
 * The Eclipse UI is replaced by dynamic proxies, no running workbench is
 * needed.
 */
class ConfigManagerAdapterTest {
  private static final Model MODEL = new Model("test-model", "Test Model", new Capabilities().key(KeyPattern.Misc).reasonings(Reasoning.low, Reasoning.high).outTokens(100, 1000).budget(10, 100).tempMax(1.0).agentProfiles(AgentProfile.code, AgentProfile.basic).cacheMode(CacheMode.Minutes_5, CacheMode.Disabled));
  private static final String EDITOR_A = "/project/A.java";
  private static final String EDITOR_B = "/project/B.java";

  /**
   * Captures the editor observer the adapter registers, so the test can simulate
   * editor changes without a workbench.
   */
  private static class CapturingListener extends ActiveEditorListener {
    Consumer<ITextEditor> observer;

    @Override
    public void addTextEditorObserver(Consumer<ITextEditor> obs) {
      this.observer = obs;
    }
  }

  /**
   * Client that does not connect anywhere.
   */
  private static class NoopClient extends MCPClient {

    @Override
    public void addConnectObserver(IConnectObserver observer) {
    }
  }
  private CapturingListener listener;
  private ConfigManagerAdapter cm;
  private Path tmp;

  @BeforeEach
  void setUp(@TempDir Path tmp) {
    this.tmp = tmp;
    listener = new CapturingListener();
    cm = newAdapter(listener);
    cm.setModel(MODEL);
  }

  private ConfigManagerAdapter newAdapter(CapturingListener l) {
    IFileCache cache = new IFileCache() {

      @Override
      public File getFile(String fileName) {
        return new File(tmp.toFile(), fileName);
      }
    };
    return new ConfigManagerAdapter(l, new NoopClient(), cache);
  }

  // ---------------------------------------------------------------- helpers
  private static Object objectMethod(Object proxy, Method m, Object[] args) {
    switch(m.getName()) {
      case "toString":
        return "proxy";
      case "hashCode":
        return System.identityHashCode(proxy);
      case "equals":
        return proxy == args[0];
      default:
        return null;
    }
  }

  @SuppressWarnings("unchecked")
  private static <T> T proxy(Class<T> type, java.lang.reflect.InvocationHandler handler) {
    return (T) Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[] { type }, handler);
  }

  /**
   * Text editor editing the workspace file with the given full path; a null path
   * yields an editor whose input is not a workspace file.
   */
  private static ITextEditor editor(String fullPath) {
    IFile file = null;
    if (fullPath != null) {
      IPath path = proxy(IPath.class, (p, m, a) -> m.getName().equals("toString") ? fullPath : objectMethod(p, m, a));
      file = proxy(IFile.class, (p, m, a) -> m.getName().equals("getFullPath") ? path : objectMethod(p, m, a));
    }
    IFile f = file;
    IFileEditorInput input = proxy(IFileEditorInput.class, (p, m, a) -> m.getName().equals("getFile") ? f : objectMethod(p, m, a));
    return proxy(ITextEditor.class, (p, m, a) -> m.getName().equals("getEditorInput") ? input : objectMethod(p, m, a));
  }

  private void activate(String fullPath) {
    listener.observer.accept(fullPath == null ? null : editor(fullPath));
  }

  /**
   * In-memory {@link IMemento}, supports what MementoConverter needs.
   */
  private static IMemento memento() {
    Map<String, String> strings = new HashMap<>();
    Map<String, IMemento> children = new HashMap<>();
    return proxy(IMemento.class, (p, m, a) -> {
      switch(m.getName()) {
        case "createChild":
          IMemento child = memento();
          children.put((String) a[0], child);
          return child;
        case "getChild":
          return children.get(a[0]);
        case "putString":
          strings.put((String) a[0], (String) a[1]);
          return null;
        case "getString":
          return strings.get(a[0]);
        default:
          return objectMethod(p, m, a);
      }
    });
  }

  // ------------------------------------------------------------ editor switch
  @Test
  void constructor_registersEditorObserver() {
    assertNotNull(listener.observer);
    assertTrue(cm.getManager() == cm);
  }

  @Test
  void switchEditor_notifiesObserversWithValuesOfTargetConfig() {
    activate(EDITOR_A);
    cm.setTemperature(0.9);
    cm.setSystemFree("free A");
    cm.setOuputMode(OutputMode.Chat);
    activate(null);
    List<Double> temps = new ArrayList<>();
    List<String> free = new ArrayList<>();
    List<OutputMode> outputs = new ArrayList<>();
    cm.addTemperatureObs(temps::add, false);
    cm.addSystemFreeObs(free::add, false);
    cm.addOutputModeObs(outputs::add, false);
    activate(EDITOR_A);
    assertEquals(List.of(0.9), temps);
    assertEquals(List.of("free A"), free);
    assertEquals(List.of(OutputMode.Chat), outputs);
    assertEquals(0.9, cm.getTemperature());
    assertEquals("free A", cm.getFreeText());
  }

  @Test
  void switchToSameEditor_isIgnored() {
    activate(EDITOR_A);
    cm.setTemperature(0.9);
    activate(null);
    List<Double> temps = new ArrayList<>();
    cm.addTemperatureObs(temps::add, false);
    // no editor is active: nothing to switch
    activate(null);
    assertTrue(temps.isEmpty());
    activate(EDITOR_A);
    assertEquals(1, temps.size());
    activate(EDITOR_A);
    assertEquals(1, temps.size());
  }

  @Test
  void switchToEditorsWithoutResolvableFile_usesDefaultConfig() {
    cm.setSystemFree("default");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    // editor whose input is no workspace file
    listener.observer.accept(editor(null));
    assertEquals("default", cm.getFreeText());
  }

  @Test
  void editorConfigs_areIndependentOfEachOther() {
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    activate(EDITOR_B);
    cm.setSystemFree("free B");
    assertEquals("free B", cm.getFreeText());
    activate(EDITOR_A);
    assertEquals("free A", cm.getFreeText());
    activate(EDITOR_B);
    assertEquals("free B", cm.getFreeText());
  }

  @Test
  void returningToEditor_restoresAllItsValues() {
    activate(EDITOR_A);
    cm.setTemperature(0.8);
    cm.setReasoning(Reasoning.high);
    cm.setOuputMode(OutputMode.Chat);
    activate(EDITOR_B);
    cm.setTemperature(0.2);
    cm.setReasoning(Reasoning.low);
    cm.setOuputMode(OutputMode.Append);
    activate(EDITOR_A);
    assertEquals(0.8, cm.getTemperature());
    assertEquals(Reasoning.high, cm.getReasoning());
    assertEquals(OutputMode.Chat, cm.getOuputMode());
  }

  // ----------------------------------------------------------- default config
  @Test
  void withoutEditor_changesAreStoredInDefaultConfig() {
    cm.setSystemFree("default");
    cm.setTemperature(0.3);
    activate(EDITOR_A);
    // editor without own config shows the values it started from
    assertEquals("default", cm.getFreeText());
    assertEquals(0.3, cm.getTemperature());
    activate(null);
    assertEquals("default", cm.getFreeText());
    assertEquals(0.3, cm.getTemperature());
  }

  @Test
  void firstChangeInEditor_createsOwnConfig_defaultStaysUnchanged() {
    cm.setSystemFree("default");
    cm.setTemperature(0.3);
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    cm.setTemperature(0.9);
    activate(null);
    assertEquals("default", cm.getFreeText());
    assertEquals(0.3, cm.getTemperature());
    activate(EDITOR_A);
    assertEquals("free A", cm.getFreeText());
    assertEquals(0.9, cm.getTemperature());
  }

  @Test
  void unchangedEditor_keepsConfigItStartedFrom_whenDefaultChanges() {
    cm.setSystemFree("default");
    activate(EDITOR_A);
    // the editor got its own copy when it first appeared, even without a change
    activate(null);
    cm.setSystemFree("changed default");
    activate(EDITOR_A);
    assertEquals("default", cm.getFreeText());
  }

  @Test
  void changeInOtherEditor_doesNotAffectEditorWithoutOwnChanges() {
    cm.setSystemFree("default");
    double temperature = cm.getTemperature();
    activate(EDITOR_A);
    activate(EDITOR_B);
    cm.setSystemFree("free B");
    cm.setTemperature(0.9);
    cm.setEnabledTools(new String[] { "tool" });
    activate(EDITOR_A);
    assertEquals("default", cm.getFreeText());
    assertEquals(temperature, cm.getTemperature());
    assertEquals(0, cm.getEnabledTools().length);
    activate(EDITOR_B);
    assertEquals("free B", cm.getFreeText());
    assertEquals(1, cm.getEnabledTools().length);
  }

  @Test
  void newEditor_startsFromActiveConfig_andIsIndependentAfterwards() {
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    activate(EDITOR_B);
    assertEquals("free A", cm.getFreeText());
    cm.setSystemFree("free B");
    activate(EDITOR_A);
    assertEquals("free A", cm.getFreeText());
  }

  @Test
  void changeInDefaultConfig_doesNotAffectExistingEditorConfig() {
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    activate(null);
    cm.setSystemFree("changed default");
    activate(EDITOR_A);
    assertEquals("free A", cm.getFreeText());
  }

  // ------------------------------------------------------------- persistence
  @Test
  void saveConfig_storesActiveConfigAsJson() {
    cm.setSystemFree("default");
    IMemento memento = memento();
    cm.saveConfig(memento);
    IMemento child = memento.getChild("cfg");
    assertNotNull(child);
    String json = child.getString("json");
    assertNotNull(json);
    assertTrue(json.contains("\"default\""), json);
  }

  @Test
  void saveConfig_withActiveEditor_storesEditorConfig() {
    cm.setSystemFree("base-text");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    IMemento memento = memento();
    cm.saveConfig(memento);
    String json = memento.getChild("cfg").getString("json");
    assertTrue(json.contains("free A"), json);
    assertTrue(!json.contains("base-text"), json);
  }

  @Test
  void loadConfig_restoresDefaultConfig() {
    var source = newAdapter(new CapturingListener());
    source.setModel(MODEL);
    source.setSystemFree("persisted");
    source.setTemperature(0.6);
    source.setOuputMode(OutputMode.Chat);
    IMemento memento = memento();
    source.saveConfig(memento);
    cm.loadConfig(memento);
    assertEquals("persisted", cm.getFreeText());
    assertEquals(0.6, cm.getTemperature());
    assertEquals(OutputMode.Chat, cm.getOuputMode());
  }

  @Test
  void setMcpcIgnoreAdditions_notifiesObserversAndReturnsValue() {
    List<String> seen = new ArrayList<>();
    cm.addMcpcIgnoreAdditionsObs(seen::add, true);
    assertEquals(1, seen.size());
    assertNull(seen.get(0));
    cm.setMcpcIgnoreAdditions("tests/\ndocs/");
    assertEquals("tests/\ndocs/", cm.getMcpcIgnoreAdditions());
    assertEquals(2, seen.size());
    assertEquals("tests/\ndocs/", seen.get(1));
    cm.setMcpcIgnoreAdditions("tests/\ndocs/");
    assertEquals(2, seen.size(), "unchanged value must not notify again");
  }

  @Test
  void editorConfigs_areIndependentForMcpcIgnoreAdditions() {
    activate(EDITOR_A);
    cm.setMcpcIgnoreAdditions("a/");
    activate(EDITOR_B);
    cm.setMcpcIgnoreAdditions("b/");
    assertEquals("b/", cm.getMcpcIgnoreAdditions());
    activate(EDITOR_A);
    assertEquals("a/", cm.getMcpcIgnoreAdditions());
    activate(EDITOR_B);
    assertEquals("b/", cm.getMcpcIgnoreAdditions());
  }

  @Test
  void saveAndLoad_restoresMcpcIgnoreAdditions() {
    var source = newAdapter(new CapturingListener());
    source.setModel(MODEL);
    source.setMcpcIgnoreAdditions("tests/\ndocs/");
    IMemento memento = memento();
    source.saveConfig(memento);
    cm.loadConfig(memento);
    assertEquals("tests/\ndocs/", cm.getMcpcIgnoreAdditions());
  }

  @Test
  void mcpcIgnoreAdditions_doNotAffectSessionHash() {
    cm.setMcpcIgnoreAdditions("tests/");
    String hashBefore = FrozenConfig.from(cm).getHash();
    cm.setMcpcIgnoreAdditions("docs/");
    FrozenConfig frozen = FrozenConfig.from(cm);
    assertEquals("docs/", frozen.mcpcIgnoreAdditions);
    assertEquals(hashBefore, frozen.getHash());
  }

  @Test
  void loadConfig_withActiveEditor_changesDefaultButKeepsEditorConfig() {
    var source = newAdapter(new CapturingListener());
    source.setModel(MODEL);
    source.setSystemFree("persisted");
    source.setTemperature(0.6);
    IMemento memento = memento();
    source.saveConfig(memento);
    cm.loadConfig(null);
    cm.setSystemFree("default");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    cm.setTemperature(0.9);
    cm.loadConfig(memento);
    // editor config is untouched and still the active one
    assertEquals("free A", cm.getFreeText());
    assertEquals(0.9, cm.getTemperature());
    // the persisted values ended up in the default config
    activate(null);
    assertEquals("persisted", cm.getFreeText());
    assertEquals(0.6, cm.getTemperature());
    // and the editor config is still intact
    activate(EDITOR_A);
    assertEquals("free A", cm.getFreeText());
    assertEquals(0.9, cm.getTemperature());
  }

  @Test
  void loadConfig_withoutPersistedData_keepsAllConfigs() {
    cm.loadConfig(null);
    cm.setSystemFree("default");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    cm.loadConfig(memento());
    cm.loadConfig(null);
    assertEquals("free A", cm.getFreeText());
    activate(null);
    assertEquals("default", cm.getFreeText());
  }

  @Test
  void saveAndLoad_roundTripOfDefaultConfig_ignoresEditorConfigs() {
    cm.setTemperature(0.3);
    activate(EDITOR_A);
    cm.setTemperature(0.9);
    activate(null);
    IMemento memento = memento();
    cm.saveConfig(memento);
    var restored = newAdapter(new CapturingListener());
    restored.setModel(MODEL);
    restored.loadConfig(memento);
    assertEquals(0.3, restored.getTemperature());
  }

  private List<IWorkbenchListener> attachShutdownListener(ConfigManagerAdapter adapter) {
    List<IWorkbenchListener> listeners = new ArrayList<>();
    IWorkbench workbench = proxy(IWorkbench.class, (p, m, a) -> {
      if (m.getName().equals("addWorkbenchListener")) {
        listeners.add((IWorkbenchListener) a[0]);
        return null;
      }
      return objectMethod(p, m, a);
    });
    adapter.attachShutdownListener(workbench);
    adapter.attachShutdownListener(workbench);
    return listeners;
  }

  private String savedJson(ConfigManagerAdapter adapter) {
    IMemento memento = memento();
    adapter.saveConfig(memento);
    return memento.getChild("cfg").getString("json");
  }

  @Test
  void attachShutdownListener_registersOnlyOnce() {
    assertEquals(1, attachShutdownListener(cm).size());
  }

  @Test
  void shutdown_savesConfigActiveBeforeEditorsAreClosed() {
    List<IWorkbenchListener> listeners = attachShutdownListener(cm);
    cm.setSystemFree("base-text");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    listeners.get(0).preShutdown(null, false);
    activate(null);
    String json = savedJson(cm);
    assertTrue(json.contains("free A"), json);
    assertTrue(!json.contains("base-text"), json);
  }

  @Test
  void shutdown_afterAllEditorsWereClosed_savesDefaultConfig() {
    List<IWorkbenchListener> listeners = attachShutdownListener(cm);
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    activate(null);
    cm.setSystemFree("default-text");
    listeners.get(0).preShutdown(null, false);
    String json = savedJson(cm);
    assertTrue(json.contains("default-text"), json);
    assertTrue(!json.contains("free A"), json);
  }

  @Test
  void withoutShutdown_editorDeactivationSavesDefaultConfig() {
    attachShutdownListener(cm);
    cm.setSystemFree("base-text");
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    activate(null);
    String json = savedJson(cm);
    assertTrue(json.contains("base-text"), json);
  }

  @Test
  void promptTriggered_withoutAutosaveFile_doesNothing() {
    assertDoesNotThrow(() -> cm.promptTriggered());
  }

  @Test
  void promptTriggered_savesActiveConfig_restoredWhenMementoHasNoConfig() {
    File file = new File(tmp.toFile(), "autosave.xml");
    cm.setAutosaveFile(file);
    activate(EDITOR_A);
    cm.setSystemFree("free A");
    cm.promptTriggered();
    assertTrue(file.isFile());
    var restored = newAdapter(new CapturingListener());
    restored.setAutosaveFile(file);
    restored.loadConfig(memento());
    assertEquals("free A", restored.getFreeText());
  }

  @Test
  void promptTriggered_withinInterval_doesNotSaveAgain() {
    File file = new File(tmp.toFile(), "autosave.xml");
    cm.setAutosaveFile(file);
    cm.setSystemFree("first");
    cm.promptTriggered();
    cm.setSystemFree("second");
    cm.promptTriggered();
    var restored = newAdapter(new CapturingListener());
    restored.setAutosaveFile(file);
    restored.loadConfig(null);
    assertEquals("first", restored.getFreeText());
  }

  @Test
  void loadConfig_mementoTakesPrecedenceOverAutosave() {
    File file = new File(tmp.toFile(), "autosave.xml");
    cm.setAutosaveFile(file);
    cm.setSystemFree("autosaved");
    cm.promptTriggered();
    cm.setSystemFree("from memento");
    IMemento memento = memento();
    cm.saveConfig(memento);
    var restored = newAdapter(new CapturingListener());
    restored.setAutosaveFile(file);
    restored.loadConfig(memento);
    assertEquals("from memento", restored.getFreeText());
  }

  @Test
  void loadConfig_withCorruptAutosave_keepsConfig() throws Exception {
    File file = new File(tmp.toFile(), "autosave.xml");
    Files.writeString(file.toPath(), "<not-xml");
    cm.setSystemFree("kept");
    cm.setAutosaveFile(file);
    cm.loadConfig(null);
    assertEquals("kept", cm.getFreeText());
  }
}
