package xy.ai.conscious.autoapprove.rules;

import xy.ai.conscious.autoapprove.ApprovalContext;
import xy.ai.conscious.autoapprove.ApprovalItem;
import xy.ai.conscious.autoapprove.ApprovalItem.Kind;

public class LargeResultRule implements IApprovalRule {

	public static final String ID = LargeResultRule.class.getSimpleName();
	public static final String MAX_LENGTH_SETTING = "maxLength";
	public static final int MAX_LENGTH = 64 * 1024;

	private final RuleSettings defaults;

	public LargeResultRule() {
		this(MAX_LENGTH);
	}

	public LargeResultRule(long maxLength) {
		this.defaults = new RuleSettings().addNumber(MAX_LENGTH_SETTING, maxLength);
	}

	@Override
	public String id() {
		return ID;
	}

	@Override
	public RuleSettings getDefaultSetting() {
		return defaults.clone();
	}

	@Override
	public Vote vote(ApprovalContext ctx) {
		ApprovalItem item = ctx.item();
		if (item == null || (item.kind() != Kind.ControlResult && item.kind() != Kind.ToolResult))
			return Vote.abstain();
		long maxLength = ctx.settings(ID).getNumber(MAX_LENGTH_SETTING);
		int length = item.resultLength();
		if (length <= maxLength)
			return Vote.abstain();
		return Vote.deny("The result is too large (" + length + " characters; maximum " + maxLength + "). Narrow the request to return less data.");
	}
}
