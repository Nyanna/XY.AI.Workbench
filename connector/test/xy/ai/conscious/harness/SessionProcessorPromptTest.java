package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;

class SessionProcessorPromptTest {

	private static List<String> process(String input, boolean enabled) {
		List<String> messages = new ArrayList<>();
		new SessionProcessor<String>(null).process(input, enabled, null, (role, text) -> {
			messages.add(text);
			return text;
		});
		return messages;
	}

	@Test
	void enabledProcessorRemovesThePromptLine() {
		assertEquals(List.of("Hello"), process("Hello\n/prompt", true));
	}

	@Test
	void promptLineAloneLeavesNoMessage() {
		assertEquals(List.of(), process("/prompt", true));
	}

	@Test
	void disabledProcessorLeavesTheTextUntouched() {
		assertEquals(List.of("Hello\n/prompt"), process("Hello\n/prompt", false));
	}
}
