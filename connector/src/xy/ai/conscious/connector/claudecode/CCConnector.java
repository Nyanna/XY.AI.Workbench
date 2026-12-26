package xy.ai.conscious.connector.claudecode;

import java.io.IOException;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;
import java.util.zip.CRC32;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.commands.Command;
import xy.ai.conscious.commands.ExitCommand;
import xy.ai.conscious.commands.ResumeCommand;
import xy.ai.conscious.connector.IAIConnector;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.IIncludeAdapter;
import xy.ai.conscious.harness.IncludeProcessor;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.Role;
import xy.ai.conscious.harness.SessionCallbacks;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.TimeStats;
import xy.ai.conscious.model.Model.KeyPattern;
import java.util.function.Consumer;
import xy.ai.conscious.connector.mcp.MCPCEndpoint;
import com.fasterxml.jackson.core.JsonProcessingException;
import xy.ai.conscious.harness.IncludeResolver;
import xy.ai.conscious.harness.SystemPromptRenderer;

public class CCConnector implements IAIConnector<CCRequest, CCResponse> {
  private static final int DEAD_TIMEOUT = 180_000;
  private static final long CONTROL_CHECK_INTERVAL_MS = 300;
  private static final long IDLE_WAIT_MS = 50;
  private final CCRequestBuilder requestBuilder = new CCRequestBuilder();
  private final ProtocolParser jsonParser = new ProtocolParser();
  private final MCPCEndpoint mcpc;
  private final CCControlClient controlClient;
  private final SessionCallbacks<String> callbacks = new SessionRequestCallbacks();
  private final CCSessionManager sessionManager;
  private final IncludeProcessor<String> includeProcessor;
  private final SystemPromptRenderer systemPromptRenderer;

  public CCConnector(CCSessionManager sessionManager, IIncludeAdapter includeAdapter, MCPCEndpoint mcpc) {
    this.sessionManager = sessionManager;
    this.includeProcessor = new IncludeProcessor<>(includeAdapter);
    this.systemPromptRenderer = new SystemPromptRenderer(new IncludeResolver(includeAdapter));
    this.mcpc = mcpc;
    this.controlClient = new CCControlClient(mcpc);
  }

  /**
   * Notified of every control request answer the control endpoint accepted.
   */
  public void addApprovalListener(Consumer<ControlApproval> listener) {
    controlClient.addApprovalListener(listener);
  }

  @Override
  public KeyPattern getSupportedKeyPattern() {
    return KeyPattern.ClaudeCode;
  }

  @Override
  public CCRequest createRequest(Prompt prompt, IProgress mon) {
    IProgress sub = mon.setTask("Create request", 1);
    Command command = prompt.arg.command;
    String promptText = null;
    if (command == null) {
      List<String> out = new ArrayList<>();
      for (String input : prompt.inputs) {
        if (input != null && !input.isBlank())
          includeProcessor.processText(input, List.of(), callbacks, out, includeProcessor);
      }
      promptText = out.stream().map(String::strip).filter(s -> !s.isBlank()).collect(Collectors.joining("\n"));
      if (promptText.isEmpty())
        throw new IllegalStateException("Prompt text is empty and no command");
    }
    sub.worked();
    String title = promptText == null ? null : promptText.substring(0, Math.min(100, promptText.length())).replace('\n', ' ');
    return new CCRequest(UUID.randomUUID().toString(), title, prompt.config, promptText, prompt.arg);
  }

  private static class SessionRequestCallbacks implements SessionCallbacks<String> {

    @Override
    public String message(Role role, String text) {
      return text;
    }
  }

  @Override
  public CCResponse executeRequest(CCRequest req, IProgress mon) {
    IProgress sub = mon.setTask(String.format("CCCon: prompt [%s]", req.getID()), 2);
    CCSession session = null;
    TimeStats ts = new TimeStats();
    ts.start();
    String relativeFilePath = req.arg.project.relativize(Paths.get(req.arg.absoluteFilePath)).toString();
    FrozenConfig fc = req.config;
    CCSessionParameters params = new CCSessionParameters(req.arg.project, fc.rawSystemPrompt(), fc.tools, fc.model, fc.reasoning, fc.profile, fc.keys, fc.cacheMode, relativeFilePath);
    params.setTitle(req.title);
    Command command = req.arg.command;
    // A follow-up (e.g. auto-approved answer) stays in the session it originates from; only a fresh,
    // user-triggered prompt falls back to the session currently selected in the UI.
    String selectedUuid = req.arg.sessionUuid != null ? req.arg.sessionUuid : sessionManager.getSelectedSessionUuid();
    if (command instanceof ResumeCommand rc) {
      sub.setTaskName("Importing session");
      sessionManager.importSession(rc.parameter(0), params);
      return new CCResponse(req.id, "Session created");
    }
    if (command instanceof ExitCommand) {
      session = sessionManager.getSession(selectedUuid, params);
      sub.setTaskName("Terminating CLI process");
      session.terminate();
      return new CCResponse(req.id, "Session closed!");
    }
    if (command instanceof AnswerCommand ac) {
      // resolve the session first: do not answer the control request if its session is gone
      session = sessionManager.getSession(selectedUuid, params);
      ts.control(() -> controlClient.answer(ac.parameter(0), ac.action(), ac.parameter(2), ac.yaml()));
    } else if (command instanceof CallCommand cc) {
      if (req.arg.yaml == null || req.arg.yaml.isBlank())
        throw new IllegalArgumentException("No preceding ```yaml block found before /call");
      try {
        cc.validateId(controlClient.fromYaml(req.arg.yaml).path("id").asText(null));
      } catch (JsonProcessingException e) {
        throw new IllegalArgumentException("YAML Error", e);
      }
      session = sessionManager.getSession(selectedUuid, params);
      if (!ts.control(() -> controlClient.submitEdit(req.arg.yaml)))
        throw new IllegalArgumentException("Invalid or incomplete edit YAML block");
    } else if (command == null) {
      sub.setTaskName("Acquiring session");
      session = sessionManager.requestSession(selectedUuid, params);
    } else
      throw new UnsupportedOperationException("Unsupported command: " + command.prefix());
    try {
      if (req.arg.sessionUuid == null)
        req.arg.sessionUuid = session.getSessionUuid();
      session.setInPrompt(true);
      String promptJson = null;
      if (command == null) {
        if (AgentProfile.MCPC.equals(session.getParameters().agentProfile) && !ts.control(() -> mcpc.isMCPCAvailable()))
          throw new IllegalStateException("MCPC not reachable for AgentProfile");
        promptJson = requestBuilder.buildPromptJson(req.promptText);
      }
      sub.setTaskName("Waiting for answer");
      session.prepare(fc, systemPromptRenderer);
      return readUntilResult(req, session, promptJson, sub.subProgress(), ts);
    } catch (IOException e) {
      throw new IllegalStateException("Claude Code CLI error", e);
    } finally {
      session.setInPrompt(false);
    }
  }

  /**
   * @param promptJson sent once the session is idle and no control request is open; {@code null} to only read
   */
  private CCResponse readUntilResult(CCRequest req, CCSession session, String promptJson, IProgress mon, TimeStats ts) throws IOException {
    IProgress sub = mon.setTask("Reading Claude output", 10000);
    CCResponse resp = new CCResponse(req.id);
    String line;
    String unsent = promptJson;
    long lastDataAt = System.nanoTime();
    long lastControlAt = 0;
    boolean errDead = false;
    while (true) {
      long before = lastDataAt;
      // Sources are probed without blocking; a source is only read if it has data.
      // lastDataAt is set on receipt and after processing, so processing time never counts against the limit.
      if (!errDead)
        try {
          if (session.hasError()) {
            String errLine = ts.io(() -> session.readError());
            if (errLine != null) {
              lastDataAt = System.nanoTime();
              LOG.error("CLI stderr: " + errLine);
              resp.resultText = (resp.resultText == null ? "" : resp.resultText + "\n") + errLine;
            }
          }
        } catch (Exception ex2) {
          LOG.error("Error reading stderr: ", ex2);
          // avoid a hot loop on a broken stream
          errDead = true;
        }
      try {
        if (session.hasOutput() && (line = ts.io(() -> session.readLine())) != null) {
          lastDataAt = System.nanoTime();
          ts.received++;
          session.setLastRawLine(line);
          IProgress monInner = mon.setTask(abbreviateForStatus(line), 1);
          monInner.worked();
          jsonParser.parseLine(resp, session, sub, line);
          lastDataAt = System.nanoTime();
        }
      } catch (Exception ex) {
        LOG.error("Error reading line: ", ex);
        resp.resultText = ex.getMessage();
        lastDataAt = System.nanoTime();
      }
      boolean idle = lastDataAt == before;
      if (idle && !resp.isReady()) {
        // Check control endpoint (HTTP), rate limited to limit CPU spent on state lookups.
        // lastControlAt starts at 0, so the first idle pass always checks before an unsent prompt goes out.
        long now = System.currentTimeMillis();
        if (now - lastControlAt >= CONTROL_CHECK_INTERVAL_MS) {
          lastControlAt = now;
          ts.control(() -> {
            controlClient.checkControlEndpoint(resp, session.getID());
            return null;
          });
        }
        if (!resp.isReady())
          if (unsent != null) {
            writePrompt(session, unsent, ts);
            unsent = null;
            lastDataAt = System.nanoTime();
          } else {
            long silentMs = (System.nanoTime() - lastDataAt) / 1_000_000;
            if (silentMs > DEAD_TIMEOUT)
              throw new IOException("Stuck detection: no data from STDOUT/STDERR for " + silentMs / 1000 + " seconds (session " + session.getID() + ", received=" + ts.received + ", lastLine=" + abbreviateForStatus(String.valueOf(session.getLastRawLine())) + ")");
            try {
              Thread.sleep(IDLE_WAIT_MS);
            } catch (InterruptedException ie) {
              Thread.currentThread().interrupt();
              throw new IOException("Interrupted while waiting for Claude Code output (session " + session.getID() + ")", ie);
            }
          }
      }
      if (resp.isReady()) {
        if (unsent != null)
          // The previous turn is still open; a new message would desync request and result.
          resp.resultText = "Prompt not sent: the previous turn is still open (e.g. an unanswered control request).\n" + resp.resultText;
        resp.sessionId = session.getID();
        ts.stop();
        session.time.add(ts);
        resp.time.add(ts);
        resp.time.totalMs = session.time.totalMs;
        session.stats.add(resp.stats);
        session.stats.totalToken = session.stats.inputToken + session.stats.cacheCreate;
        return resp;
      }
      sessionManager.onSessionChanged(session);
    }
  }

  private static void writePrompt(CCSession session, String promptJson, TimeStats ts) throws IOException {
    long t0 = System.nanoTime();
    session.writeLine(promptJson);
    ts.ioMs += (System.nanoTime() - t0) / 1_000_000;
    ts.sent++;
  }

  private static String abbreviateForStatus(String s) {
    if (s == null)
      return "null";
    CRC32 crc = new CRC32();
    crc.update(s.getBytes());
    return String.format("Prompting... (%d/%d)", s.length(), crc.getValue());
  }

  @Override
  public AIAnswer convertResponse(CCResponse resp, IProgress mon) {
    AIAnswer answer = new AIAnswer(resp.id);
    answer.showStats = resp.showStats;
    answer.hasResultCacheRead = resp.hasResultCacheRead;
    answer.sessionId = resp.sessionId;
    answer.stats.inputToken = resp.stats.inputToken;
    answer.stats.outputToken = resp.stats.outputToken;
    answer.stats.reasoningToken = resp.stats.reasoningToken;
    answer.stats.cacheRead = resp.stats.cacheRead;
    answer.stats.cacheCreate = resp.stats.cacheCreate;
    answer.stats.totalToken = answer.stats.inputToken + answer.stats.cacheCreate + answer.stats.outputToken;
    answer.time.add(resp.time);
    answer.time.totalMs = resp.time.totalMs;
    answer.answer = resp.resultText;
    answer.messages.addAll(resp.messages);
    return answer;
  }
}
