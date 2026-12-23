package xy.ai.conscious.connector.google;

import java.io.IOException;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.util.ArrayList;
import java.util.Collection;
import java.util.HashSet;
import java.util.List;
import java.util.Objects;
import java.util.Set;
import java.util.stream.Collectors;
import com.fasterxml.jackson.databind.JsonNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.batch.BatchState;
import xy.ai.conscious.batch.NewBatch;
import xy.ai.conscious.connector.IAIBatch;
import xy.ai.conscious.connector.IAIBatchConnector;
import xy.ai.conscious.connector.openapi.gemini_batch.V1Client;
import xy.ai.conscious.connector.openapi.gemini_batch.V1ClientImpl;
import xy.ai.conscious.connector.openapi.gemini_batch.components.GenerateContentBatch;
import xy.ai.conscious.connector.openapi.gemini_batch.components.GenerateContentResponse;
import xy.ai.conscious.connector.openapi.gemini_batch.components.InlinedRequests;
import xy.ai.conscious.connector.openapi.gemini_batch.components.InputConfig;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Operation;
import xy.ai.conscious.connector.openapi.gemini_batch.components.RequestsList;
import xy.ai.conscious.connector.openapi.gemini_batch.request.v1.models.model_batchgeneratecontent.post.json.BatchGenerateContentRequest;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.IModelRequest;
import xy.ai.conscious.model.Model.KeyPattern;

public class GeminiBatchConnector implements IAIBatchConnector {

  private record Connection(V1Client api, String apiKey) {
  }
  private final HttpClient http = HttpClient.newHttpClient();
  private volatile Connection current;

  public GeminiBatchConnector(ConfigManager cfg) {
    cfg.addKeyObs(key -> {
      if (KeyPattern.Gemini.matches(key))
        current = connection(key);
    }, true);
  }

  private Connection connection(String key) {
    return new Connection(new V1ClientImpl(GeminiConnector.BASE_URL, http) {

      @Override
      protected void customizeRequest(HttpRequest.Builder builder) {
        builder.header("x-goog-api-key", key);
      }
    }, key);
  }

  private Connection connection() {
    Connection connection = current;
    if (connection == null)
      throw new IllegalStateException("No Gemini API key configured for Batch");
    return connection;
  }

  @Override
  public List<IAIBatch> updateBatches(IProgress mon) {
    V1Client api = connection().api();
    List<IAIBatch> result = new ArrayList<>();
    Set<String> seen = new HashSet<>();
    String pageToken = null;
    do {
      var response = api.ListBatches(null, 100L, pageToken, null);
      var ok = response.getCode200();
      var page = ok == null ? null : ok.getJson();
      if (page == null)
        throw httpFailure("ListBatches", response.statusCode());
      var operations = page.getOperations();
      if (operations != null)
        for (int i = 0; i < operations.size(); i++) result.add(new GeminiBatch(operations.get(i)));
      pageToken = page.getNextPageToken();
      if (pageToken != null && !pageToken.isBlank() && !seen.add(pageToken))
        throw new IllegalStateException("Gemini ListBatches returned a repeated page token");
    } while (pageToken != null && !pageToken.isBlank());
    return result;
  }

  @Override
  public IAIBatch cancelBatch(IAIBatch entry, IProgress mon) {
    if (entry.getState() != BatchState.Proccessing)
      return null;
    V1Client api = connection().api();
    var response = api.CancelBatch(segment(entry.getID(), "batches/"));
    if (!"200".equals(response.statusCode()) && !"204".equals(response.statusCode()))
      throw httpFailure("CancelBatch", response.statusCode());
    return getBatch(api, entry.getID());
  }

  @Override
  public void loadBatch(IAIBatch entry, IProgress mon) {
    GeminiBatch batch = (GeminiBatch) entry;
    Connection connection = connection();
    IProgress sub = mon.setTask("Load Gemini Batch", 2);
    sub.setTaskName("Retrieve Batch");
    batch.updateBy(getBatch(connection.api(), batch.getID()));
    sub.worked();
    sub.setTaskName("Retrieve outputs");
    String fileName = batch.output().path("responsesFile").asText(null);
    if (fileName != null && !fileName.isBlank() && batch.getResult() == null)
      batch.setResult(GeminiBatchDownload.readJsonl(http, connection.apiKey(), fileName));
    if (batch.jobError().isObject())
      batch.setError(errorText(batch.jobError()));
    if (batch.getResult() == null && (inlineResponses(batch).isArray() || batch.getError() != null))
      convertAnswers(batch, sub);
    sub.worked();
  }

  private static GeminiBatch getBatch(V1Client api, String id) {
    var response = api.GetBatch(segment(id, "batches/"));
    var ok = response.getCode200();
    Operation operation = ok == null ? null : ok.getJson();
    if (operation == null)
      throw httpFailure("GetBatch", response.statusCode());
    return new GeminiBatch(operation);
  }

  @Override
  public String requestsToJson(Collection<IModelRequest> requests) {
    return requests.stream().map(GeminiBatchConnector::geminiRequest).map(GeminiBatchMapping::inline).map(Object::toString).collect(Collectors.joining("\n"));
  }

  @Override
  public IAIBatch submitBatch(NewBatch entry, IProgress mon) {
    IProgress sub = mon.setTask("Submit Gemini Batch", 2);
    List<GeminiRequest> queue = entry.getRequests().stream().map(GeminiBatchConnector::geminiRequest).toList();
    if (queue.isEmpty())
      throw new IllegalArgumentException("Cannot submit an empty Gemini Batch");
    GeminiRequest first = queue.get(0);
    String model = segment(first.getPrompt().config.model.apiName, "models/");
    String key = first.getPrompt().config.keys;
    if (key == null || !KeyPattern.Gemini.matches(key))
      throw new IllegalArgumentException("No Gemini API key in queued request");
    Connection connection = connection();
    if (!key.equals(connection.apiKey()))
      throw new IllegalStateException("The configured Gemini Batch API key changed after the requests were queued");
    RequestsList requests = new RequestsList();
    Set<String> ids = new HashSet<>();
    for (GeminiRequest request : queue) {
      if (!model.equals(segment(request.getPrompt().config.model.apiName, "models/")))
        throw new IllegalArgumentException("A Gemini Batch must use a single model");
      if (!Objects.equals(key, request.getPrompt().config.keys))
        throw new IllegalArgumentException("A Gemini Batch must use a single API key");
      if (!ids.add(request.getID()))
        throw new IllegalArgumentException("Duplicate request ID in Gemini Batch: " + request.getID());
      requests.add(GeminiBatchMapping.inline(request));
    }
    // Preserve the workbench's request IDs in the name for older inline responses.
    String displayName = entry.getRequestIntIDs().stream().map(i -> String.format("%08x", i)).collect(Collectors.joining());
    InlinedRequests inline = new InlinedRequests();
    inline.setRequests(requests);
    InputConfig input = new InputConfig();
    input.setRequests(inline);
    GenerateContentBatch batch = new GenerateContentBatch();
    batch.setDisplayName(displayName);
    batch.setInputConfig(input);
    BatchGenerateContentRequest request = new BatchGenerateContentRequest();
    request.setBatch(batch);
    sub.worked();
    sub.setTaskName("Create Batch");
    var response = connection.api().BatchGenerateContent(model, request);
    var ok = response.getCode200();
    var operation = ok == null ? null : ok.getJson();
    if (operation == null)
      throw httpFailure("BatchGenerateContent", response.statusCode());
    GeminiBatch result = new GeminiBatch(new Operation(operation.node()));
    result.setRequestIDs(entry.getRequestIDs());
    sub.worked();
    return result;
  }

  @Override
  public void convertAnswers(IAIBatch entry, IProgress mon) {
    GeminiBatch batch = (GeminiBatch) entry;
    List<AIAnswer> answers = new ArrayList<>();
    Set<String> seen = new HashSet<>();
    String jsonl = batch.getResult();
    if (jsonl != null)
      // JSONL uses explicit keys; row order is not used to match requests.
      jsonl.lines().filter(line -> !line.isBlank()).forEachOrdered(line -> {
        try {
          addAnswer(answers, seen, GeminiConnector.JSON.readTree(line), null);
        } catch (IOException e) {
          answers.add(error("batch_error", "Invalid JSONL row in Gemini Batch result"));
        }
      });
    else {
      JsonNode rows = inlineResponses(batch);
      String[] ids = batch.getRequestIDs();
      // Inline responses are returned in request order. Also require matching
      // cardinality and reject the positional fallback if an echoed key disagrees.
      boolean ordered = rows.isArray() && ids.length == rows.size();
      for (int i = 0; ordered && i < rows.size(); i++) {
        String echoed = responseKey(rows.get(i));
        ordered = echoed == null || echoed.equals(ids[i]);
      }
      if (rows.isArray())
        for (int i = 0; i < rows.size(); i++) addAnswer(answers, seen, rows.get(i), ordered ? ids[i] : null);
    }
    if (batch.getError() != null)
      answers.add(error("batch_error", batch.getError()));
    else if (batch.jobError().isObject())
      answers.add(error("batch_error", errorText(batch.jobError())));
    batch.setAnswers(answers);
  }

  private static JsonNode inlineResponses(GeminiBatch batch) {
    JsonNode inline = batch.output().path("inlinedResponses");
    return inline.isArray() ? inline : inline.path("inlinedResponses");
  }

  private static String responseKey(JsonNode row) {
    if (row == null)
      return null;
    String key = row.path("key").asText(null);
    if (key == null || key.isBlank())
      key = row.path("metadata").path("key").asText(null);
    return key == null || key.isBlank() ? null : key;
  }

  private static void addAnswer(List<AIAnswer> answers, Set<String> seen, JsonNode row, String fallbackId) {
    String id = responseKey(row);
    if (id == null)
      id = fallbackId;
    if (row == null || !row.isObject() || id == null) {
      answers.add(error("batch_error", "Gemini Batch returned a result without an identifiable request key"));
      return;
    }
    if (!seen.add(id)) {
      answers.add(error("batch_error", "Duplicate result key in Gemini Batch: " + id));
      return;
    }
    if (row.hasNonNull("error"))
      answers.add(error(id, errorText(row.get("error"))));
    else if (row.hasNonNull("response"))
      answers.add(GeminiBatchMapping.answer(id, new GenerateContentResponse(row.get("response"))));
    else if (row.hasNonNull("status"))
      answers.add(error(id, errorText(row.get("status"))));
    else
      answers.add(error(id, "Gemini Batch returned neither a response nor an error"));
  }

  private static AIAnswer error(String id, String message) {
    AIAnswer answer = new AIAnswer(id);
    answer.answer = message;
    return answer;
  }

  private static String errorText(JsonNode error) {
    String message = error.path("message").asText(error.toString());
    String code = error.path("code").asText(null);
    return code == null ? message : code + ": " + message;
  }

  private static GeminiRequest geminiRequest(IModelRequest request) {
    if (request instanceof GeminiRequest gemini)
      return gemini;
    throw new IllegalArgumentException("Non-Gemini request in Gemini Batch");
  }

  private static String segment(String name, String prefix) {
    String id = name.startsWith(prefix) ? name.substring(prefix.length()) : name;
    if (!id.matches("[A-Za-z0-9._-]+") || id.equals(".") || id.equals(".."))
      throw new IllegalArgumentException("Invalid Gemini resource name");
    return id;
  }

  private static IllegalStateException httpFailure(String method, String status) {
    return new IllegalStateException("Gemini " + method + " returned HTTP " + status);
  }
}
