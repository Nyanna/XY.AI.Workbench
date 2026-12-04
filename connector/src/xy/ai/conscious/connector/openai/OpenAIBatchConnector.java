package xy.ai.conscious.connector.openai;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Random;
import java.util.UUID;
import java.util.stream.Collectors;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.batch.AIBatchManager;
import xy.ai.conscious.batch.BatchState;
import xy.ai.conscious.batch.NewBatch;
import xy.ai.conscious.connector.IAIBatch;
import xy.ai.conscious.connector.IAIBatchConnector;
import xy.ai.conscious.connector.openapi.openai.BatchesResponsesClientImpl;
import xy.ai.conscious.connector.openapi.openai.components.AnyOfMetadata;
import xy.ai.conscious.connector.openapi.openai.components.Batch;
import xy.ai.conscious.connector.openapi.openai.components.BatchError;
import xy.ai.conscious.connector.openapi.openai.components.BatchErrors;
import xy.ai.conscious.connector.openapi.openai.components.DataList;
import xy.ai.conscious.connector.openapi.openai.request.batches.post.json.CompletionWindowEnum;
import xy.ai.conscious.connector.openapi.openai.request.batches.post.json.CreateBatchRequest;
import xy.ai.conscious.connector.openapi.openai.request.batches.post.json.EndpointEnum;
import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.AllOfBody;
import xy.ai.conscious.connector.openapi.openai.response.batches.batch_id.BatchesBatchIdResponse;
import xy.ai.conscious.connector.openapi.openai.response.batches.batch_id.cancel.BatchesBatchIdCancelResponse;
import xy.ai.conscious.connector.openapi.openai.response.batches.get.BatchesResponse;
import xy.ai.conscious.connector.openapi.openai.responses.Responses;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.IModelRequest;
import xy.ai.conscious.model.Model.KeyPattern;

/**
 * Batch connector on top of the OpenAPI generated
 * {@link BatchesResponsesClientImpl}. The generated client has no Files API, so
 * uploading the input file and downloading the output/error files is done here.
 */
public class OpenAIBatchConnector implements IAIBatchConnector {
  private final ObjectMapper mapper = new ObjectMapper();
  private final HttpClient http = HttpClient.newHttpClient();
  private volatile String apiKey;
  private final BatchesResponsesClientImpl client = new BatchesResponsesClientImpl(OpenAIConnector.BASE_URL, http) {

    @Override
    protected void customizeRequest(HttpRequest.Builder builder) {
      builder.header("Authorization", "Bearer " + requireKey());
    }
  };
  private OpenAIConnector connector;

  public OpenAIBatchConnector(ConfigManager cfg, OpenAIConnector connector) {
    this.connector = connector;
    cfg.addKeyObs(k -> {
      if (KeyPattern.OpenAI.matches(k))
        this.apiKey = k;
    }, true);
  }

  private String requireKey() {
    String key = apiKey;
    if (key == null)
      throw new IllegalStateException("No OpenAI key configured");
    return connector.resolveBearer(key);
  }

  @Override
  public List<IAIBatch> updateBatches(IProgress mon) {
    BatchesResponse res = client.listBatches(null, 100L);
    requireOk("listBatches", res.statusCode(), res.body());
    List<IAIBatch> batches = new ArrayList<>();
    var data = res.getCode200().getJson().getData();
    for (int i = 0; data != null && i < data.size(); i++) {
      Batch batch = data.get(i);
      batches.add(new OpenAIBatch(batch.getId(), batch));
    }
    return batches;
  }

  @Override
  public IAIBatch submitBatch(NewBatch entry, IProgress mon) {
    IProgress sub = mon.setTask("Submit batch", 3);
    sub.setTaskName("Convert to JSON");
    String json = requestsToJson(entry.getRequests());
    String reqIds = String.join(",", entry.getRequestIDs());
    sub.worked();
    sub.setTaskName("Upload file");
    String fileId = uploadBatchFile(json);
    sub.worked();
    sub.setTaskName("Execute request");
    ObjectNode meta = mapper.createObjectNode();
    meta.put(AIBatchManager.KEY_REQIDS, reqIds);
    CreateBatchRequest request = new CreateBatchRequest(mapper.createObjectNode());
    request.setInputFileId(fileId);
    request.setEndpoint(EndpointEnum.V1_RESPONSES);
    request.setCompletionWindow(CompletionWindowEnum._24H);
    request.setMetadata(new AnyOfMetadata(meta));
    var res = client.createBatch(request);
    requireOk("createBatch", res.statusCode(), res.body());
    Batch returned = res.getCode200().getJson();
    sub.worked();
    return new OpenAIBatch(returned.getId(), returned);
  }

  @Override
  public IAIBatch cancelBatch(IAIBatch entry, IProgress mon) {
    if (BatchState.Proccessing.equals(entry.getState())) {
      BatchesBatchIdCancelResponse res = client.cancelBatch(entry.getID());
      requireOk("cancelBatch", res.statusCode(), res.body());
      Batch batch = res.getCode200().getJson();
      return new OpenAIBatch(batch.getId(), batch);
    }
    return null;
  }

  @Override
  public void loadBatch(IAIBatch entry, IProgress mon) {
    OpenAIBatch oentry = ((OpenAIBatch) entry);
    IProgress sub = mon.setTask("Load batch", 3);
    sub.setTaskName("Retrieve Batch");
    BatchesBatchIdResponse res = client.retrieveBatch(oentry.getID());
    requireOk("retrieveBatch", res.statusCode(), res.body());
    Batch batch = res.getCode200().getJson();
    oentry.setBatch(batch);
    sub.worked();
    BatchErrors errors = batch.getErrors();
    if (errors != null && errors.getData() != null) {
      DataList erlst = errors.getData();
      for (int i = 0; i < erlst.size(); i++) oentry.setError(describe(erlst.get(i)));
    }
    sub.setTaskName("Retrieve Errors");
    if (oentry.getError() == null && batch.getErrorFileId() != null)
      oentry.setError(getFileAsString(batch.getErrorFileId()));
    sub.worked();
    sub.setTaskName("Retrieve Output");
    if (oentry.getResult() == null && batch.getOutputFileId() != null)
      oentry.setResult(getFileAsString(batch.getOutputFileId()));
    sub.worked();
  }

  private static String describe(BatchError berr) {
    String code = berr.getCode() != null ? berr.getCode() : "ukn";
    long line = berr.getLine() != null && berr.getLine().isInteger() ? berr.getLine().getInteger() : -1L;
    String message = berr.getMessage() != null ? berr.getMessage() : "";
    String param = berr.getParam() != null && berr.getParam().isString() ? berr.getParam().getString() : "";
    return String.format("Code: %s, Line: %s, Error: %s, Param: %s", code, line, message, param);
  }

  private static void requireOk(String operation, String statusCode, String body) {
    if (!"200".equals(statusCode))
      throw new IllegalStateException("OpenAI " + operation + " failed: HTTP " + statusCode + (body == null || body.isEmpty() ? "" : " - " + body));
  }

  private String uploadBatchFile(String content) {
    String boundary = "----xy" + UUID.randomUUID();
    ByteArrayOutputStream bos = new ByteArrayOutputStream();
    String head = "--" + boundary + "\r\nContent-Disposition: form-data; name=\"purpose\"\r\n\r\nbatch\r\n" + "--" + boundary + "\r\nContent-Disposition: form-data; name=\"file\"; filename=\"batch.jsonl\"\r\nContent-Type: application/jsonl\r\n\r\n";
    bos.writeBytes(head.getBytes(StandardCharsets.UTF_8));
    bos.writeBytes(content.getBytes(StandardCharsets.UTF_8));
    bos.writeBytes(("\r\n--" + boundary + "--\r\n").getBytes(StandardCharsets.UTF_8));
    HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + "/files")).header("Authorization", "Bearer " + requireKey()).header("Content-Type", "multipart/form-data; boundary=" + boundary).POST(HttpRequest.BodyPublishers.ofByteArray(bos.toByteArray())).build();
    HttpResponse<String> response = send(request);
    requireOk("uploadFile", Integer.toString(response.statusCode()), response.body());
    try {
      return mapper.readTree(response.body()).path("id").asText();
    } catch (JsonProcessingException e) {
      throw new IllegalStateException(e);
    }
  }

  private String getFileAsString(String fileId) {
    HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + "/files/" + URLEncoder.encode(fileId, StandardCharsets.UTF_8) + "/content")).header("Authorization", "Bearer " + requireKey()).GET().build();
    HttpResponse<String> response = send(request);
    requireOk("fileContent", Integer.toString(response.statusCode()), response.body());
    return response.body();
  }

  private HttpResponse<String> send(HttpRequest request) {
    try {
      return http.send(request, HttpResponse.BodyHandlers.ofString());
    } catch (IOException e) {
      throw new IllegalStateException(e);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
      throw new IllegalStateException(e);
    }
  }

  private String requestToJson(AllOfBody param) {
    try {
      return mapper.writeValueAsString(new BatchElement(param.node()));
    } catch (JsonProcessingException e) {
      throw new IllegalStateException(e);
    }
  }

  private static class BatchElement {
    @JsonProperty
    public String custom_id = new Random().nextInt(Integer.MAX_VALUE) + "_id";
    @JsonProperty
    public String method = "POST";
    @JsonProperty
    public String url = "/v1/responses";
    @JsonProperty
    public JsonNode body;

    public BatchElement(JsonNode body) {
      this.body = body;
    }
  }

  @Override
  public String requestsToJson(Collection<IModelRequest> reqs) {
    return requestsToJsonInner(reqs.stream().map(r -> ((OpenAIRequest) r).request).collect(Collectors.toList()));
  }

  private String requestsToJsonInner(Collection<AllOfBody> requests) {
    return requests.stream().map((r) -> requestToJson(r)).collect(Collectors.joining("\n"));
  }

  @Override
  public void convertAnswers(IAIBatch obj, IProgress mon) {
    List<AIAnswer> answ = new ArrayList<>();
    if (obj.getResult() != null) {
      String[] split = obj.getResult().split("\n");
      IProgress sub = mon.setTask("Convert Answers", split.length);
      sub.setTaskName("Convert Answers");
      for (String InputJson : split) {
        answ.add(convertToAnswer(InputJson, mon));
        sub.worked();
      }
      sub.done();
    }
    if (obj.getError() != null)
      try {
        answ.add(convertToAnswer(obj.getError(), mon));
      } catch (IllegalStateException e) {
        AIAnswer ans = new AIAnswer(obj.getID());
        ans.answer = obj.getError();
        answ.add(ans);
      }
    obj.setAnswers(answ);
  }

  private AIAnswer convertToAnswer(String bodyJson, IProgress mon) {
    try {
      ObjectNode tree = (ObjectNode) mapper.readTree(bodyJson);
      ObjectNode response = (ObjectNode) tree.get("response");
      ObjectNode body = (ObjectNode) response.get("body");
      String cbodyJson = mapper.writeValueAsString(body);
      return convertToAnswer1(cbodyJson, mon);
    } catch (JsonProcessingException e) {
      throw new IllegalStateException(e);
    }
  }

  private AIAnswer convertToAnswer1(String bodyJson, IProgress mon) throws JsonProcessingException {
    Responses resp = Responses.from(bodyJson, 200, "application/json");
    String id = mapper.readTree(bodyJson).path("safety_identifier").asText("none");
    return connector.convertResponse(new OpenAIResponse(resp, id), mon);
  }
}
