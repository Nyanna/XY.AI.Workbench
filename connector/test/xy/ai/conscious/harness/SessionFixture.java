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
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.function.Consumer;
import xy.ai.conscious.api.IExecutor.IMonitoredRunnable;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.AdaptingConnector;
import xy.ai.conscious.connector.mcp.MCPResponse;
import xy.ai.conscious.connector.openai.OpenAIRequest;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.IModelRequest;
import xy.ai.conscious.model.IModelResponse;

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

  final class Recording implements IEditorInterface {
    final List<String> events = new ArrayList<>();
    final List<Prompt> prompts = new ArrayList<>();
    final Deque<IMonitoredRunnable> jobs = new ArrayDeque<>();
    final IExecutor executor = new IExecutor() {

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
        jobs.add(run);
      }
    };
    Consumer<IModelRequest> onExecute = req -> {
    };
    Consumer<AIAnswer> onReplace = ans -> {
    };
    final AdaptingConnector connector = new AdaptingConnector(cfg, null, null, null, null) {

      @Override
      public IModelRequest createRequest(Prompt prompt, IProgress mon) {
        prompts.add(prompt);
        return new OpenAIRequest(null, Integer.toString(prompts.size()));
      }

      @Override
      public IModelResponse executeRequest(IModelRequest req, IProgress mon) {
        events.add("execute:" + req.getID());
        onExecute.accept(req);
        return new MCPResponse(req.getID(), "offline answer");
      }

      @Override
      public AIAnswer convertResponse(IModelResponse resp, IProgress mon) {
        MCPResponse result = (MCPResponse) resp;
        AIAnswer answer = new AIAnswer(result.id);
        answer.answer = result.resultText;
        return answer;
      }
    };
    final PromptHandler handler = new PromptHandler(cfg, editor, connector, null, this, null);
    String createdPath = PROJECT.resolve("created.md").toString();
    RuntimeException createFailure;

    @Override
    public String createTargetFile(IExecutor exec, String originPath) {
      events.add("create:" + originPath);
      if (createFailure != null)
        throw createFailure;
      return createdPath;
    }

    void runNext() throws Exception {
      jobs.remove().run(new IProgress() {
      });
    }

    @Override
    public void insertTag(IExecutor exec, IModelRequest req, IProgress mon) {
      events.add("insert:" + req.getID());
    }

    @Override
    public void replaceTag(AIAnswer ans, IProgress mon) {
      events.add("replace:" + ans.id);
      onReplace.accept(ans);
    }
  }

  public static final class StubEditor implements IActiveEditor {
    public String activeFile = FILE;
    public String[] buffer;
    public Selection selection;
    public Integer cursorLine;
    /**
     * Content of {@link SessionFixture#FILE}; null if unavailable.
     */
    public String[] file;

    @Override
    public Selection getSelection() {
      return selection;
    }

    @Override
    public Selection getFileContent() {
      return buffer == null ? null : new Selection(buffer, cursorLine);
    }

    @Override
    public Selection getFileContent(String absoluteFilePath) {
      return FILE.equals(absoluteFilePath) && file != null ? new Selection(file, null) : null;
    }

    @Override
    public String resolveAbsoluteFilePath() {
      return activeFile;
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
