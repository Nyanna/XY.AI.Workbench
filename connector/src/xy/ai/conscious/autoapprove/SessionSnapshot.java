package xy.ai.conscious.autoapprove;

import java.time.Instant;
import xy.ai.conscious.model.TokenStats;

public record SessionSnapshot(String id, int turn, TokenStats tokens, Instant lastActivity, long previousPeakCacheRead) {
}
