package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.api.IActiveEditor.Selection;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.commands.PromptCommand;
import xy.ai.conscious.model.Model;
import java.util.List;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.openai.OpenAIConnector;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.core.InputMode;

class PromptInputHandlerTest {
  private static final String[] CALL = { "```yaml", "id: c1", "tool: t", "```", "/call c1" };
  private SessionFixture session;

  @BeforeEach
  void setUp() {
    session = new SessionFixture();
  }

  @Test
  void manualCursorCommandUsesTheYamlBeforeTheCursor() {
    session.cfg.setInputMode(InputMode.Selection, true);
    String command = "/answer c1 allow";
    session.editor.selection = new Selection(new String[] { command }, null);
    session.editor.buffer = new String[] { "```yaml", "result: accepted", "```", command, "after the cursor" };
    session.editor.cursorLine = 3;
    Prompt prompt = session.handler.buildPrompt(SessionFixture.executor(), false);
    AnswerCommand answer = assertInstanceOf(AnswerCommand.class, prompt.arg.command);
    assertEquals(List.of(command), prompt.inputs);
    assertEquals("result: accepted\n", answer.yaml());
  }

  @Test
  void singleLineFollowUpDoesNotTakeYamlFromAnotherActiveFile() {
    Prompt origin = session.sessionPrompt();
    String command = "/answer c1 allow";
    session.editor.activeFile = SessionFixture.PROJECT.resolve("another.md").toString();
    session.editor.buffer = new String[] { "```yaml", "result: unrelated", "```", command };
    session.editor.cursorLine = 3;
    Prompt prompt = session.handler.followUp(origin, new Selection(new String[] { command }, null));
    AnswerCommand answer = assertInstanceOf(AnswerCommand.class, prompt.arg.command);
    assertEquals(SessionFixture.FILE, prompt.arg.absoluteFilePath);
    assertNull(prompt.arg.yaml);
    assertNull(answer.yaml());
  }

  @Test
  void promptFollowUpIsBuiltFromTheSessionFile() {
    Prompt origin = session.sessionPrompt();
    session.editor.file = new String[] { "question", "ToolResult:", "result" };
    Prompt prompt = session.handler.followUp(origin, new Selection(new String[] { "/prompt" }, null));
    assertEquals(1, prompt.inputs.size());
    assertEquals("question\nToolResult:\nresult\n/prompt", prompt.inputs.get(0));
    assertInstanceOf(PromptCommand.class, prompt.arg.command);
    assertEquals(SessionFixture.FILE, prompt.arg.absoluteFilePath);
    assertEquals(true, prompt.arg.processorEnabled);
  }

  @Test
  void promptFollowUpKeepsTheConfigOfTheSession() {
    Prompt origin = session.sessionPrompt();
    session.editor.file = new String[] { "question" };
    session.cfg.setModel(Model.CC_HAIKU);
    Prompt prompt = session.handler.followUp(origin, new Selection(new String[] { "/prompt" }, null));
    assertSame(Model.NONE, prompt.config.model);
  }

  @Test
  void promptFollowUpFailsWithoutFileContent() {
    Prompt origin = session.sessionPrompt();
    session.editor.file = null;
    assertThrows(IllegalStateException.class, () -> session.handler.followUp(origin, new Selection(new String[] { "/prompt" }, null)));
  }

  @Test
  void callFollowUpRemembersTheSessionPrompt() {
    Prompt origin = session.sessionPrompt();
    Prompt call = session.handler.followUp(origin, new Selection(CALL, null));
    assertInstanceOf(CallCommand.class, call.arg.command);
    assertSame(origin, call.arg.origin);
  }

  @Test
  void otherFollowUpsHaveNoOrigin() {
    Prompt follow = session.handler.followUp(session.sessionPrompt(), new Selection(new String[] { "continue" }, null));
    assertNull(follow.arg.origin);
  }

  @Test
  void manualCallGetsTheActiveConfigAsOrigin() {
    session.editor.buffer = new String[] { "run it", "ToolUse:", "```yaml", "id: c1", "tool: t", "```", "/call c1" };
    Prompt call = session.handler.buildPrompt(SessionFixture.executor(), false);
    assertInstanceOf(CallCommand.class, call.arg.command);
    Prompt origin = call.arg.origin;
    assertNotNull(origin);
    assertSame(Model.NONE, origin.config.model);
    assertEquals(SessionFixture.FILE, origin.arg.absoluteFilePath);
    assertEquals(true, origin.arg.processorEnabled);
  }

  @Test
  void manualCallOriginIsUnaffectedByTheModelSwitchOfTheCall() {
    session.editor.buffer = new String[] { "run it", "```yaml", "id: c1", "tool: t", "```", "/call c1" };
    Prompt call = session.handler.buildPrompt(SessionFixture.executor(), false);
    call.config.model = Model.MCP_TOOLS;
    assertSame(Model.NONE, call.arg.origin.config.model);
  }

  @Test
  void manualPlainPromptHasNoOrigin() {
    session.editor.buffer = new String[] { "just a question" };
    Prompt prompt = session.handler.buildPrompt(SessionFixture.executor(), false);
    assertNull(prompt.arg.origin);
  }

  @Test
  void manualConverterKeepsTheWholeDocumentAndRejectsAnExistingTag() {
    session.editor.buffer = new String[] { "question", "another line", "/prompt" };
    Prompt prompt = session.handler.buildPrompt(SessionFixture.executor(), false);
    assertEquals(List.of("question\nanother line\n/prompt"), prompt.inputs);
    assertInstanceOf(PromptCommand.class, prompt.arg.command);
    assertEquals(SessionFixture.FILE, prompt.arg.absoluteFilePath);
    session.editor.buffer[1] = "before " + IEditorInterface.getPromptTag("model", "123") + " after";
    assertThrows(IllegalStateException.class, () -> session.handler.buildPrompt(SessionFixture.executor(), false));
  }

  @Test
  void automaticPromptUsesTheSessionFileAfterTheCallResultIsWritten() throws Exception {
    var recording = session.new Recording();
    session.editor.buffer = CALL;
    session.editor.file = new String[] { "old session content" };
    recording.onReplace = answer -> {
      if ("1".equals(answer.id)) {
        session.editor.file = new String[] { "question", answer.answer };
        session.editor.buffer = new String[] { "unrelated active editor contents" };
        session.cfg.setModel(Model.CC_HAIKU);
      }
    };
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(List.of("insert:1", "execute:1", "replace:1"), recording.events);
    recording.runNext();
    assertEquals(List.of("insert:1", "execute:1", "replace:1", "insert:2", "execute:2", "replace:2"), recording.events);
    Prompt call = recording.prompts.get(0);
    assertInstanceOf(CallCommand.class, call.arg.command);
    assertEquals("id: c1\ntool: t\n", call.arg.yaml);
    assertSame(Model.MCP_TOOLS, call.config.model);
    Prompt followUp = recording.prompts.get(1);
    assertEquals(List.of("question\noffline answer\n/prompt"), followUp.inputs);
    assertEquals(SessionFixture.FILE, followUp.arg.absoluteFilePath);
    assertSame(Model.NONE, followUp.config.model);
  }

  @Test
  void openAIRequestKeepsMatchingCallAndResultAcrossInputParts() {
    var origin = session.sessionPrompt();
    var prompt = new Prompt(List.of("Tool:\n```yaml\nid: c1\ntool: t\n```", "ToolResult:\n```json\n{\"id\":\"c1\",\"result\":\"done\"}\n```"), false, origin.config, origin.arg);
    var connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);
    var request = connector.createRequest(prompt, new IProgress() {
    });
    var messages = request.request.node().path("input");
    assertEquals(2, messages.size());
    assertEquals("function_call", messages.get(0).path("type").asText());
    assertEquals("c1", messages.get(0).path("call_id").asText());
    assertEquals("function_call_output", messages.get(1).path("type").asText());
    assertEquals("c1", messages.get(1).path("call_id").asText());
    assertEquals("done", messages.get(1).path("output").asText());
  }
}
