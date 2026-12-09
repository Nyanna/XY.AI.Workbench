package xy.ai.conscious.autoapprove;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.api.IActiveEditor.Selection;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.SessionFixture;
import xy.ai.conscious.harness.SessionRenderer;
import xy.ai.conscious.harness.ToolResult;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.Model;

class AutoApproverResumeTest {
  private static final String[] CALL = { "```yaml", "id: c1", "tool: t", "```", "/call c1" };
  private SessionFixture session;
  private AutoApprover approver;

  @BeforeEach
  void setUp() {
    session = new SessionFixture();
    approver = new AutoApprover();
  }

  private static AIAnswer resultOf(Prompt prompt) {
    AIAnswer answer = new AIAnswer("a1");
    answer.prompt = prompt;
    answer.answer = SessionRenderer.toolResult(new ToolResult("c1", "done"));
    return answer;
  }

  /**
   * The prompt of an approved call, as the prompt handler runs it: switched to the MCP model.
   */
  private Prompt callOf(Prompt origin) {
    Prompt call = session.handler.followUp(origin, new Selection(CALL, null));
    call.config.model = Model.MCP_TOOLS;
    return call;
  }

  @Test
  void answerOfACallStartsThePromptOfTheSession() {
    Prompt origin = session.sessionPrompt();
    FollowUp followUp = approver.evaluate(resultOf(callOf(origin)), 1).followUp();
    assertNotNull(followUp);
    assertSame(origin, followUp.origin());
    assertArrayEquals(new String[] { "/prompt" }, followUp.selection().selection());
  }

  @Test
  void answerOfAManualCallStartsThePromptOfTheSession() {
    session.editor.buffer = new String[] { "run it", "```yaml", "id: c1", "tool: t", "```", "/call c1" };
    Prompt call = session.handler.buildPrompt(SessionFixture.executor(), false);
    call.config.model = Model.MCP_TOOLS;
    FollowUp followUp = approver.evaluate(resultOf(call), 1).followUp();
    assertNotNull(followUp);
    assertSame(Model.NONE, followUp.origin().config.model);
    assertArrayEquals(new String[] { "/prompt" }, followUp.selection().selection());
  }

  @Test
  void nothingStartsWithoutTheProcessor() {
    Prompt origin = session.sessionPrompt();
    origin.arg.processorEnabled = false;
    assertNull(approver.evaluate(resultOf(callOf(origin)), 1).followUp());
  }

  @Test
  void answerOfARegularPromptStartsNothing() {
    assertNull(approver.evaluate(resultOf(session.sessionPrompt()), 1).followUp());
  }

  @Test
  void disabledApproverStartsNothing() {
    approver.setEnabled(false);
    assertNull(approver.evaluate(resultOf(callOf(session.sessionPrompt())), 1).followUp());
  }
}
