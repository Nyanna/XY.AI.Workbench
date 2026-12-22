package xy.ai.workbench.eclipse;

import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import org.eclipse.core.resources.IFile;
import org.eclipse.ui.IEditorPart;
import org.eclipse.ui.IMemento;
import org.eclipse.ui.ide.ResourceUtil;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.autoapprove.rules.RuleSettings;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.core.OutputMode;
import xy.ai.conscious.core.SessionConfig;
import xy.ai.workbench.ActiveEditorListener;
import xy.ai.workbench.MementoConverter;
import org.eclipse.ui.IEditorInput;
import org.eclipse.ui.IFileEditorInput;
import java.io.File;
import java.io.Reader;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import org.eclipse.ui.XMLMemento;
import org.eclipse.ui.IWorkbench;
import org.eclipse.ui.IWorkbenchListener;

public class ConfigManagerAdapter extends ConfigManager {
  private ConfigManager cm;
  private String activeEditorKey;
  private Map<String, SessionConfig> editorConfigs = new HashMap<>();
  private SessionConfig defaultCfg = new SessionConfig();
  private static final long AUTOSAVE_INTERVAL_MS = 10 * 60 * 1000L;
  private long lastAutosave;
  private SessionConfig shutdownCfg;
  private boolean shutdownListenerAttached;
  private boolean restored;
  private File autosaveFile;

  public ConfigManagerAdapter(ActiveEditorListener editorListener, MCPClient mcpClient, IFileCache cache) {
    super(mcpClient, cache);
    cm = this;
    cfg = defaultCfg;
    editorListener.addTextEditorObserver(e -> activateEditor(e));
  }

  public ConfigManager getManager() {
    return cm;
  }

  private void activateEditor(IEditorPart editor) {
    String key = resolveKey(editor);
    if (Objects.equals(activeEditorKey, key))
      return;
    activeEditorKey = key;
    // an editor gets its own copy of the active config when it first appears and keeps it from then on
    SessionConfig target = key == null ? defaultCfg : editorConfigs.computeIfAbsent(key, k -> new SessionConfig(cfg));
    cm.applyConfig(target);
  }

  private static String resolveKey(IEditorPart editor) {
    if (editor == null)
      return null;
    IEditorInput input = editor.getEditorInput();
    IFile file = input instanceof IFileEditorInput ? ((IFileEditorInput) input).getFile() : ResourceUtil.getFile(input);
    return file != null ? file.getFullPath().toString() : null;
  }

  public void saveConfig(IMemento memento) {
    MementoConverter.saveConfig(memento, shutdownCfg != null ? shutdownCfg : cfg);
  }

  /**
   * Eclipse closes all editors while shutting down, which switches the active
   * config to the default. The config shown right before that is the one to keep.
   */
  public void attachShutdownListener(IWorkbench workbench) {
    if (shutdownListenerAttached)
      return;
    shutdownListenerAttached = true;
    workbench.addWorkbenchListener(new IWorkbenchListener() {

      @Override
      public boolean preShutdown(IWorkbench wb, boolean forced) {
        shutdownCfg = cfg;
        return true;
      }

      @Override
      public void postShutdown(IWorkbench wb) {
      }
    });
  }

  @Override
  public synchronized void promptTriggered() {
    long now = System.currentTimeMillis();
    if (autosaveFile == null || now - lastAutosave < AUTOSAVE_INTERVAL_MS)
      return;
    lastAutosave = now;
    try {
      XMLMemento root = XMLMemento.createWriteRoot("config");
      MementoConverter.saveConfig(root, cfg);
      try (Writer w = Files.newBufferedWriter(autosaveFile.toPath(), StandardCharsets.UTF_8)) {
        root.save(w);
      }
    } catch (Exception e) {
      LOG.error("Unable to autosave config: " + e.getMessage(), e);
    }
  }

  public void setAutosaveFile(File file) {
    this.autosaveFile = file;
  }

  private MementoConverter.Snapshot resolveSnapshot(IMemento memento) {
    MementoConverter.Snapshot snap = memento == null ? null : MementoConverter.loadConfig(memento);
    if (snap != null)
      return snap;
    File f = autosaveFile;
    if (f == null || !f.isFile())
      return null;
    try (Reader r = Files.newBufferedReader(f.toPath(), StandardCharsets.UTF_8)) {
      return MementoConverter.loadConfig(XMLMemento.createReadRoot(r));
    } catch (Exception e) {
      LOG.error("Unable to read autosaved config: " + e.getMessage(), e);
      return null;
    }
  }

  public void loadConfig(IMemento memento) {
    String savedKey = activeEditorKey;
    activeEditorKey = null;
    cfg = defaultCfg;
    try {
      MementoConverter.Snapshot snap = resolveSnapshot(memento);
      if (snap == null)
        return;
      /*
			 * Order matters: keys must be set (models resolved) before the model itself can
			 * be restored, and the model must be set before the remaining,
			 * capability-dependent settings are applied - otherwise setModel()'s own
			 * defaulting logic would clobber them.
			 */
      if (snap.keys != null)
        cm.setKey(snap.keys);
      if (snap.modelProvider != null) {
        Model resolved = Arrays.stream(cm.getEnabledModels()).filter(m -> m.matches(KeyPattern.valueOf(snap.modelProvider), snap.modelDisplayName)).findFirst().orElse(null);
        if (resolved != null)
          cm.setModel(resolved);
        else
          LOG.error("Unable to resolve persisted model " + snap.modelProvider + ":" + snap.modelDisplayName + ", no fallback applied");
      }
      if (snap.temperature != null)
        cm.setTemperature(snap.temperature);
      if (snap.topP != null)
        cm.setTopP(snap.topP);
      if (snap.maxOutputTokens != null)
        cm.setMaxOutputTokens(snap.maxOutputTokens);
      if (snap.reasoningBudget != null)
        cm.setReasoningBudget(snap.reasoningBudget);
      if (snap.reasoning != null)
        cm.setReasoning(Reasoning.valueOf(snap.reasoning));
      if (snap.cacheMode != null)
        cm.setCacheMode(CacheMode.valueOf(snap.cacheMode));
      if (snap.profile != null)
        cm.setProfile(AgentProfile.valueOf(snap.profile));
      if (snap.systemPrompt != null)
        cm.setSystemPrompt(snap.systemPrompt);
      if (snap.freeText != null)
        cm.setSystemFree(snap.freeText);
      if (snap.mcpcIgnoreAdditions != null)
        cm.setMcpcIgnoreAdditions(snap.mcpcIgnoreAdditions);
      if (snap.outputMode != null)
        cm.setOuputMode(OutputMode.valueOf(snap.outputMode));
      if (snap.inputModes != null)
        for (InputMode mode : InputMode.values()) if (mode.ordinal() < snap.inputModes.length)
          cm.setInputMode(mode, snap.inputModes[mode.ordinal()]);
      if (snap.enabledTools != null)
        cm.setEnabledTools(snap.enabledTools);
      if (snap.ruleSettings != null)
        cm.setRuleSettings(RuleSettings.importAll(snap.ruleSettings));
    } catch (Exception e) {
      LOG.error(e.getMessage(), e);
      LOG.info("Unable to restore config", e);
    } finally {
      activeEditorKey = savedKey;
      reseedEditorConfigs();
      cm.applyConfig(savedKey == null ? defaultCfg : editorConfigs.getOrDefault(savedKey, defaultCfg));
    }
  }

  private void reseedEditorConfigs() {
    if (restored)
      return;
    restored = true;
    // config is only editable through the panel, so all copies made before the restore are untouched
    editorConfigs.replaceAll((key, old) -> new SessionConfig(defaultCfg));
  }
}
