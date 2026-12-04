package xy.ai.conscious.commands;

/**
 * Starts the prompt turn of the session. Only effective with an enabled
 * session processor, which removes the line from the model input.
 */
public class PromptCommand extends Command {

	public static final String CMD_PROMPT = "/prompt";

	public PromptCommand() {
		super();
	}

	@Override
	public String prefix() {
		return PromptCommand.CMD_PROMPT;
	}

	@Override
	public boolean matches(String line) {
		return line != null && prefix().equalsIgnoreCase(line.strip());
	}

	@Override
	public Command parse(String line) {
		return new PromptCommand();
	}

	@Override
	public ProcessorAction processorAction() {
		return ProcessorAction.REMOVE;
	}
}
