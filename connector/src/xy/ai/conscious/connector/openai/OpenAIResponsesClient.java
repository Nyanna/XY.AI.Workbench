package xy.ai.conscious.connector.openai;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.connector.openapi.openai.BatchesResponsesClientImpl;
import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.AllOfBody;
import xy.ai.conscious.connector.openapi.openai.responses.Responses;
import xy.ai.conscious.api.IExecutor.IProgress;

/**
 * Responses client that authenticates with a bearer token and, if requested, consumes the
 * server-sent event stream and folds it into the regular non-streaming response document.
 */
class OpenAIResponsesClient extends BatchesResponsesClientImpl {
  private static final ObjectMapper MAPPER = new ObjectMapper();
  private final String bearer;
  private final boolean stream;
  private final String sessionId;
  private final IProgress progress;

  OpenAIResponsesClient(String baseUrl, String bearer, boolean stream, String sessionId, IProgress progress) {
    super(baseUrl);
    this.bearer = bearer;
    this.stream = stream;
    this.sessionId = sessionId;
    this.progress = progress;
  }

  @Override
  protected void customizeRequest(HttpRequest.Builder builder) {
    builder.header("Authorization", "Bearer " + bearer);
    // the ChatGPT backend derives cache affinity from this header, independent of prompt_cache_key
    if (stream && sessionId != null)
      builder.header("session-id", sessionId);
  }

  @Override
  public Responses createResponse(AllOfBody request) {
    if (!stream)
      return super.createResponse(request);
    HttpRequest.Builder builder = HttpRequest.newBuilder().uri(URI.create(baseUrl + "/responses")).header("Content-Type", "application/json").header("Accept", "text/event-stream").POST(HttpRequest.BodyPublishers.ofString(request.toString()));
    customizeRequest(builder);
    try {
      HttpResponse<Stream<String>> http = httpClient.send(builder.build(), HttpResponse.BodyHandlers.ofLines());
      try (Stream<String> lines = http.body()) {
        if (http.statusCode() != 200)
          return Responses.from(lines.collect(Collectors.joining("\n")), http.statusCode(), http.headers().firstValue("Content-Type").orElse(null));
        return Responses.from(fold(lines, progress).toString(), 200, "application/json");
      }
    } catch (IOException | InterruptedException e) {
      throw new RuntimeException("request failed: createResponse", e);
    }
  }

  private static JsonNode fold(Stream<String> lines, IProgress progress) {
    ArrayNode items = MAPPER.createArrayNode();
    JsonNode finalResponse = null;
    String lastTaskName = null;
    for (var it = lines.iterator(); it.hasNext(); ) {
      String line = it.next();
      if (!line.startsWith("data:"))
        continue;
      String data = line.substring(5).trim();
      if (data.isEmpty() || data.equals("[DONE]"))
        continue;
      JsonNode event;
      try {
        event = MAPPER.readTree(data);
      } catch (IOException e) {
        throw new RuntimeException("invalid stream event: " + data, e);
      }
      String type = event.path("type").asText();
      if (progress != null && !type.isBlank()) {
        String taskName = streamTaskName(type, event);
        if (!taskName.equals(lastTaskName)) {
          progress.setTaskName(taskName);
          lastTaskName = taskName;
        }
      }
      switch(type) {
        case "response.output_item.done":
          items.add(event.path("item"));
          break;
        case "response.completed":
        case "response.incomplete":
        case "response.failed":
          finalResponse = event.path("response");
          break;
        case "error":
          ObjectNode failed = MAPPER.createObjectNode();
          failed.put("status", "failed");
          ObjectNode error = failed.putObject("error");
          error.put("code", event.path("code").asText("server_error"));
          error.put("message", event.path("message").asText(""));
          finalResponse = failed;
          break;
        default:
          break;
      }
    }
    if (finalResponse == null || !finalResponse.isObject())
      throw new RuntimeException("stream ended without a final response");
    ObjectNode result = (ObjectNode) finalResponse;
    if (result.path("output").isEmpty())
      result.set("output", items);
    return result;
  }

  private static String streamTaskName(String type, JsonNode event) {
    String detail = switch(type) {
      case "response.output_text.delta", "response.refusal.delta", "response.reasoning_summary_text.delta" ->
        event.path("delta").asText("");
      case "response.output_item.added", "response.output_item.done" ->
        {
          JsonNode item = event.path("item");
          yield item.path("name").asText(item.path("type").asText(""));
        }
      case "error" ->
        event.path("code").asText("");
      default ->
        "";
    };
    detail = detail.replaceAll("[\\p{Cc}\\p{Zl}\\p{Zp}]+", " ").strip();
    String label = "OpenAI: " + type + (detail.isEmpty() ? "" : " — " + detail);
    int maxLength = 120;
    return label.codePointCount(0, label.length()) > maxLength ? label.substring(0, label.offsetByCodePoints(0, maxLength - 1)) + "…" : label;
  }
}
