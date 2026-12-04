package xy.ai.conscious.commands;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;
import xy.ai.conscious.commands.Command.ProcessorAction;

class PromptCommandTest {

	@Test
	void matchesOnlyTheBareCommand() {
		PromptCommand command = new PromptCommand();
		assertTrue(command.matches("/prompt"));
		assertTrue(command.matches("  /PROMPT "));
		assertFalse(command.matches("/prompt now"));
		assertFalse(command.matches("/promptly"));
		assertFalse(command.matches(null));
	}

	@Test
	void isDetectedByRegistry() {
		assertInstanceOf(PromptCommand.class, CommandRegistry.detect("/prompt"));
	}

	@Test
	void processorRemovesTheLine() {
		assertEquals(ProcessorAction.REMOVE, new PromptCommand().processorAction());
	}
}
