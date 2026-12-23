package xy.ai.conscious.connector.google;

import java.time.Duration;
import java.time.Instant;
import java.time.format.DateTimeParseException;
import java.util.Collection;
import java.util.Date;
import java.util.List;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.MissingNode;
import xy.ai.conscious.connector.IAIBatch;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Operation;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.batch.BatchState;

public class GeminiBatch implements IAIBatch {
  private final String id;
  private final Instant created = Instant.now();
  private Operation operation;
  private String[] requestIDs = new String[0];
  private String result;
  private String error;
  private List<AIAnswer> answers = List.of();

  public GeminiBatch(String id) {
    this.id = id;
  }

  GeminiBatch(Operation operation) {
    this(requireName(operation));
    this.operation = operation;
  }

  private static String requireName(Operation operation) {
    String name = operation.getName();
    if (name == null || name.isBlank())
      throw new IllegalStateException("Gemini Batch operation has no resource name");
    return name;
  }

  void setRequestIDs(String[] ids) {
    requestIDs = ids.clone();
  }

  JsonNode metadata() {
    JsonNode metadata = operation == null ? null : operation.getMetadata();
    return metadata == null ? MissingNode.getInstance() : metadata;
  }

  JsonNode jobError() {
    return operation == null ? MissingNode.getInstance() : operation.node().path("error");
  }

  JsonNode output() {
    JsonNode response = operation == null ? null : operation.getResponse();
    if (response != null) {
      JsonNode output = response.path("output");
      if (output.isObject())
        return output;
      if (response.hasNonNull("responsesFile") || response.hasNonNull("inlinedResponses"))
        return response;
    }
    return metadata().path("output");
  }

  @Override
  public void setAnswers(List<AIAnswer> answers) {
    this.answers = List.copyOf(answers);
  }

  @Override
  public Collection<AIAnswer> getAnswers() {
    return answers;
  }

  @Override
  public void updateBy(IAIBatch entry) {
    if (!(entry instanceof GeminiBatch other) || !id.equals(other.id))
      throw new IllegalArgumentException("Incompatible Gemini Batch entry");
    if (other.operation != null)
      operation = other.operation;
    if (other.requestIDs.length > 0)
      setRequestIDs(other.requestIDs);
    if (other.result != null)
      result = other.result;
    if (other.error != null)
      error = other.error;
  }

  @Override
  public String getID() {
    return id;
  }

  @Override
  public String getResult() {
    return result;
  }

  void setResult(String result) {
    this.result = result;
  }

  @Override
  public String getError() {
    return error;
  }

  void setError(String error) {
    this.error = error;
  }

  @Override
  public Date getExpires() {
    return null;
  }

  @Override
  public int getTaskCount() {
    int count = metadata().path("batchStats").path("requestCount").asInt(-1);
    if (count >= 0)
      return count;
    int known = getRequestIDs().length;
    return known == 0 ? -1 : known;
  }

  @Override
  public float getCompletion() {
    if (getState() == BatchState.Completed)
      return 1f;
    JsonNode stats = metadata().path("batchStats");
    long total = stats.path("requestCount").asLong();
    if (total <= 0)
      return 0f;
    double done = (double) stats.path("successfulRequestCount").asLong() + stats.path("failedRequestCount").asLong();
    return (float) Math.max(0, Math.min(1, done / total));
  }

  @Override
  public String[] getRequestIDs() {
    if (requestIDs.length > 0)
      return requestIDs.clone();
    // Recover IDs for existing Workbench batches after a restart. External
    // display names aren't necessarily encoded request IDs.
    String name = metadata().path("displayName").asText("");
    if (name.length() % 8 != 0 || !name.matches("[0-9a-fA-F]+"))
      return new String[0];
    String[] ids = new String[name.length() / 8];
    for (int i = 0; i < ids.length; i++) ids[i] = Long.toString(Long.parseLong(name.substring(i * 8, i * 8 + 8), 16));
    return ids;
  }

  @Override
  public String getBatchStatusString() {
    return metadata().path("state").asText("n/a");
  }

  @Override
  public BatchState getState() {
    if (operation == null)
      return BatchState.Prepared;
    // Read the wire value: the generated enum cannot decode legacy JOB_STATE_* or new values.
    return switch(getBatchStatusString()) {
      case "BATCH_STATE_PENDING", "BATCH_STATE_RUNNING", "JOB_STATE_PENDING", "JOB_STATE_RUNNING", "JOB_STATE_QUEUED", "JOB_STATE_PAUSED", "JOB_STATE_UPDATING" ->
        BatchState.Proccessing;
      case "BATCH_STATE_SUCCEEDED", "JOB_STATE_SUCCEEDED", "JOB_STATE_PARTIALLY_SUCCEEDED" ->
        BatchState.Completed;
      case "BATCH_STATE_FAILED", "JOB_STATE_FAILED" ->
        BatchState.Failed;
      case "BATCH_STATE_CANCELLED", "JOB_STATE_CANCELLED" ->
        BatchState.Cancelled;
      case "BATCH_STATE_CANCELLING", "JOB_STATE_CANCELLING" ->
        BatchState.Cancelling;
      case "BATCH_STATE_EXPIRED", "JOB_STATE_EXPIRED" ->
        BatchState.Expired;
      default ->
        {
          if (jobError().isObject())
            yield jobError().path("code").asInt() == 1 ? BatchState.Cancelled : BatchState.Failed;
          if (Boolean.FALSE.equals(operation.getDone()))
            yield BatchState.Proccessing;
          yield operation.getResponse() != null ? BatchState.Completed : BatchState.Unknown;
        }
    };
  }

  @Override
  public Date getStateDate() {
    Instant date = switch(getState()) {
      case Completed, Failed, Cancelled, Expired ->
        time("endTime");
      default ->
        null;
    };
    if (date == null)
      date = time("updateTime");
    if (date == null)
      date = time("createTime");
    return Date.from(date == null ? created : date);
  }

  @Override
  public int getDuration() {
    Instant start = time("createTime");
    Instant end = time("endTime");
    if (start == null || end == null)
      return 0;
    return (int) Math.max(0, Math.min(Integer.MAX_VALUE, Duration.between(start, end).toSeconds()));
  }

  private Instant time(String field) {
    String value = metadata().path(field).asText(null);
    try {
      return value == null ? null : Instant.parse(value);
    } catch (DateTimeParseException e) {
      return null;
    }
  }

  @Override
  public boolean hasRequests() {
    return false;
  }
}
