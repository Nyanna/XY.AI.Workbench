package xy.ai.conscious.harness;

import java.nio.file.Path;
import java.util.List;
import xy.ai.conscious.api.IActiveEditor;
import xy.ai.conscious.api.IExecutor;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.model.Model;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.core.SessionConfig;

/**
 * A session over one file with a non-MCP model, converter mode and a stubbed editor.
 */
public final class SessionFixture {
  public static final String FILE = "/work/project/session.md";
  public static final Path PROJECT = Path.of("/work/project");
  public final ConfigManager cfg = new ConfigManager(new MCPClient(), new IFileCache() {
  });
  public final StubEditor editor = new StubEditor();
  public final PromptInputHandler handler;

  public SessionFixture() {
    cfg.applyConfig(new SessionConfig());
    cfg.setKey("key");
    cfg.setModel(Model.NONE);
    cfg.setInputMode(InputMode.Converter, true);
    handler = new PromptInputHandler(cfg, editor);
  }

  /**
   * The prompt the session runs with: frozen config of the moment, processor enabled.
   */
  public Prompt sessionPrompt() {
    PromptArguments arg = new PromptArguments();
    arg.setEditor(editor);
    arg.absoluteFilePath = FILE;
    arg.project = PROJECT;
    arg.processorEnabled = true;
    return new Prompt(List.of("doc"), false, FrozenConfig.from(cfg), arg);
  }

  public static IExecutor executor() {
    return new IExecutor() {

      @Override
      public void asyncExec(Runnable run) {
        run.run();
      }

      @Override
      public void syncExec(Runnable run) {
        run.run();
      }

      @Override
      public void schedule(String name, IMonitoredRunnable run, long delay) {
      }
    };
  }

  public static final class StubEditor implements IActiveEditor {
    /**
     * Content of the active editor.
     */
    public String[] buffer;
    /**
     * Content of {@link SessionFixture#FILE}; null if unavailable.
     */
    public String[] file;

    @Override
    public Selection getSelection() {
      return null;
    }

    @Override
    public Selection getFileContent() {
      return buffer == null ? null : new Selection(buffer, null);
    }

    @Override
    public Selection getFileContent(String absoluteFilePath) {
      return FILE.equals(absoluteFilePath) && file != null ? new Selection(file, null) : null;
    }

    @Override
    public String resolveAbsoluteFilePath() {
      return FILE;
    }

    @Override
    public Path resolveProjectPath() {
      return PROJECT;
    }

    @Override
    public Object getLastTextEditor() {
      return this;
    }
  }
}
