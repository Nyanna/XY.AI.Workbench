package xy.ai.workbench.editor.md;

import org.eclipse.jface.text.rules.IToken;

import xy.ai.conscious.tools.Scanner;

public class PrefixLineRule extends AbstractRule {
	private static final int MAX_READ = 200;
	private char[] prefix;
	private int maxRead;


	public PrefixLineRule(String prefix, IToken token) {
		this(prefix, token, MAX_READ);
	}
	
	public PrefixLineRule(String prefix, IToken token, int maxRead) {
		super(token);
		this.prefix = ("\n" + prefix).toCharArray();
		this.maxRead = maxRead;
	}

	@Override
	protected boolean evaluateMatch(Scanner s) {
		if (!s.isNextSequenceBounded(prefix))
			return s.reset();

		boolean nl = false;
		while (s.getReadCount() <= maxRead && s.readNext() && !(nl = s.isNewLine()))
			; // consume
		if (nl)
			s.unread();
		return true;
	}
}