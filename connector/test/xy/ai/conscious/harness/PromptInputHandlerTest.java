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

class PromptInputHandlerTest {

	private static final String[] CALL = { "```yaml", "id: c1", "tool: t", "```", "/call c1" };

	private SessionFixture session;

	@BeforeEach
	void setUp() {
		session = new SessionFixture();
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
}
