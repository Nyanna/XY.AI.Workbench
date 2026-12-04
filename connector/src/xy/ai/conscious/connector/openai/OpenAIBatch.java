package xy.ai.conscious.connector.openai;

import java.util.Collection;
import java.util.Collections;
import java.util.Date;
import java.util.List;
import xy.ai.conscious.batch.BatchState;
import xy.ai.conscious.connector.IAIBatch;
import xy.ai.conscious.connector.openapi.openai.components.Batch;
import xy.ai.conscious.connector.openapi.openai.components.BatchRequestCounts;
import xy.ai.conscious.model.AIAnswer;

public class OpenAIBatch implements IAIBatch {
	private String id;
	private Batch batch;

	private Date created = new Date();
	// string content of result file
	private String result;
	// string content of error file
	private String error;
	private List<AIAnswer> answers = Collections.emptyList();

	public OpenAIBatch(String id) {
		this(id, null);
	}

	public OpenAIBatch(String id, Batch batch) {
		this.id = id;
		this.batch = batch;
	}

	@Override
	public void setAnswers(List<AIAnswer> answ) {
		answers = answ;
	}

	@Override
	public Collection<AIAnswer> getAnswers() {
		return answers;
	}

	@Override
	public void updateBy(IAIBatch entry) {
		if (!(entry instanceof OpenAIBatch))
			throw new IllegalArgumentException("Tried to update incompatible batch entries");
		OpenAIBatch oi = (OpenAIBatch) entry;

		if (oi.batch != null)
			batch = oi.batch;
		if (oi.result != null)
			result = oi.result;
	}

	public void setBatch(Batch batch) {
		this.batch = batch;
	}

	@Override
	public String getID() {
		return batch != null && batch.getId() != null ? batch.getId() : id;
	}

	@Override
	public String getResult() {
		return result;
	}

	public void setResult(String result) {
		this.result = result;
	}

	@Override
	public String getError() {
		return error;
	}

	public void setError(String error) {
		this.error = error;
	}

	public String getErrorFileID() {
		return batch != null ? batch.getErrorFileId() : null;
	}

	public String getOutputFileID() {
		return batch != null ? batch.getOutputFileId() : null;
	}

	public String getInputFileID() {
		return batch != null ? batch.getInputFileId() : "none";
	}

	@Override
	public Date getExpires() {
		return batch != null && batch.getExpiresAt() != null ? new Date(batch.getExpiresAt()) : null;
	}

	@Override
	public int getTaskCount() {
		if (batch != null) {
			BatchRequestCounts count = batch.getRequestCounts();
			if (count != null && count.getTotal() != null)
				return count.getTotal().intValue();
		}
		return -1;
	}

	@Override
	public float getCompletion() {
		if (batch != null) {
			BatchRequestCounts count = batch.getRequestCounts();
			if (count != null && count.getTotal() != null) {
				long done = orZero(count.getFailed()) + orZero(count.getCompleted());
				return done > 0 ? count.getTotal() / done : 0f;
			}
		}
		return 0f;
	}

	@Override
	public String[] getRequestIDs() {
		return new String[0];
	}

	@Override
	public String getBatchStatusString() {
		if (batch != null && batch.getStatus() != null)
			return batch.getStatus().rawValue();
		return "n/a";
	}

	@Override
	public BatchState getState() {
		if (batch == null)
			return BatchState.Prepared;
		Date cd = null;
		BatchState cs = BatchState.Unknown;
		for (BatchState s : BatchState.values()) {
			if (BatchState.Prepared.equals(s))
				continue;
			Date nd = getDate(s);
			if (nd != null && (cd == null || nd.after(cd))) {
				cd = nd;
				cs = s;
			}
		}
		return cs;
	}

	@Override
	public Date getStateDate() {
		return getDate(getState());
	}

	private Date getDate(BatchState state) {
		if (batch == null)
			return BatchState.Prepared.equals(state) ? created : null;
		switch (state) {
		case Prepared:
			return created;
		case Created:
			return batch.getCreatedAt() != null ? new Date(batch.getCreatedAt()) : null;
		case Cancelling:
			return seconds(batch.getCancellingAt());
		case Cancelled:
			return seconds(batch.getCancelledAt());
		case Proccessing:
			return seconds(batch.getInProgressAt());
		case Completed:
			return seconds(batch.getCompletedAt());
		case Failed:
			return seconds(batch.getFailedAt());
		case Expired:
			return seconds(batch.getExpiredAt());
		case Finalizing:
			return seconds(batch.getFinalizingAt());
		default:
			return null;
		}
	}

	private static Date seconds(Long epochSeconds) {
		return epochSeconds != null ? new Date(epochSeconds * 1000) : null;
	}

	private static long orZero(Long value) {
		return value != null ? value : 0L;
	}

	@Override
	public int getDuration() {
		Date proc = getDate(BatchState.Proccessing);
		Date com = getDate(BatchState.Completed);
		if (proc != null && com != null)
			return (int) ((com.getTime() - proc.getTime()) / 1000);
		return 0;
	}

	@Override
	public boolean hasRequests() {
		return false;
	}
}
