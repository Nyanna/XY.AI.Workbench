package xy.ai.conscious.connector.google;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.zip.CRC32C;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.JsonNodeFactory;

import xy.ai.conscious.connector.openapi.gemini.components.OneOfBodyInput;
import xy.ai.conscious.connector.openapi.gemini.lists.ElementTypeEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.OneOfStepsElement;
import xy.ai.conscious.model.StatusStats;

/** Resolves the replay start from result markers in an already converted transcript. */
class GeminiHistory extends GeminiConnector.SessionConversion {

  private final List<Anchor> anchors = new ArrayList<>();
  private final String initialChecksum;
  private int stepCount;
  private Anchor previous;
  private String checksumPrefix;
  
  private record Anchor(int stepIndex, String gnid, String checksum, String status) {
  }

  GeminiHistory(String scope) {
    initialChecksum = hash("workbench-gemini-crc32c-v1", scope);
  }

  @Override
  OneOfStepsElement emit(OneOfStepsElement step) {
    stepCount++;
    return step;
  }

  @Override
  public void resultLine(StatusStats status) {
    if (status != null && status.gnid != null && status.hash != null)
      anchors.add(new Anchor(stepCount, status.gnid, status.hash, status.status));
  }

  @Override
  OneOfBodyInput input(List<OneOfStepsElement> steps) {
    String chain = initialChecksum;
    int prefixEnd = anchors.isEmpty() ? steps.size() : anchors.get(0).stepIndex();
    if (prefixEnd > 0)
      chain = hash(chain, contentHash(steps.subList(0, prefixEnd), false));

    previous = null;
    int replayStart = 0;
    for (int i = 0; i < anchors.size(); i++) {
      Anchor anchor = anchors.get(i);
      int end = i + 1 < anchors.size() ? anchors.get(i + 1).stepIndex() : steps.size();
      chain = resultChecksum(chain, anchor.gnid(), steps.subList(anchor.stepIndex(), end));
      if (chain.equals(anchor.checksum())) {
        previous = anchor;
        replayStart = end;
      }
    }
    checksumPrefix = chain;
    return super.input(steps.subList(replayStart, steps.size()));
  }

  @Override
  public String getPreviousInteractionId() {
    return previous == null ? null : previous.gnid();
  }

  @Override
  String checksumPrefix() {
    return checksumPrefix;
  }

  static String resultChecksum(String prefix, String gnid, List<OneOfStepsElement> messages) {
    return hash(prefix, gnid, contentHash(messages, true));
  }

  private static String contentHash(List<OneOfStepsElement> messages, boolean answerBlock) {
    var content = JsonNodeFactory.instance.arrayNode();
    for (OneOfStepsElement step : messages) {
      JsonNode node = canonical(step.node());
      // Normalize answer text independently of presentation roles, without changing replay.
      if (answerBlock && "user_input".equals(node.path("type").asText()))
        new OneOfStepsElement(node).getModelOutputStep().setType(ElementTypeEnum.MODEL_OUTPUT);
      content.add(node);
    }
    return hash(content.toString());
  }

  private static JsonNode canonical(JsonNode node) {
    if (node.isArray()) {
      var array = JsonNodeFactory.instance.arrayNode();
      node.forEach(child -> array.add(canonical(child)));
      return array;
    }
    if (node.isObject()) {
      var object = JsonNodeFactory.instance.objectNode();
      var fields = new ArrayList<Map.Entry<String, JsonNode>>();
      @SuppressWarnings("deprecation")
	  Iterator<Entry<String, JsonNode>> fields2 = node.fields();
	  fields2.forEachRemaining(fields::add);
      fields.sort(Map.Entry.comparingByKey());
      fields.forEach(field -> object.set(field.getKey(), canonical(field.getValue())));
      return object;
    }
    return node;
  }

  private static String hash(String... parts) {
    CRC32C checksum = new CRC32C();
    for (String part : parts) {
      byte[] bytes = part.getBytes(StandardCharsets.UTF_8);
      checksum.update(bytes.length >>> 24);
      checksum.update(bytes.length >>> 16);
      checksum.update(bytes.length >>> 8);
      checksum.update(bytes.length);
      checksum.update(bytes, 0, bytes.length);
    }
    return HexFormat.of().toHexDigits((int) checksum.getValue());
  }
}
