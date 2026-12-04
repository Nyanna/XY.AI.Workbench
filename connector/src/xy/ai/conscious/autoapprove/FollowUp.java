package xy.ai.conscious.autoapprove;

import xy.ai.conscious.api.IActiveEditor.Selection;
import xy.ai.conscious.harness.Prompt;

public record FollowUp(Prompt origin, Selection selection) {
}
