package xy.ai.conscious.connector.mcp;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

import org.junit.jupiter.api.Test;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.JsonNodeFactory;

import xy.ai.conscious.commands.CommandRegistry;
import xy.ai.conscious.core.IEditorInterface;

class MCPConnectorToolChangeTest {

  private static final class RecordingClient extends MCPClient {
    final List<String> calls = new ArrayList<>();

    private JsonNode record(String op, Collection<String> ids) {
      calls.add(op + ":" + String.join(",", ids));
      ArrayNode active = JsonNodeFactory.instance.arrayNode();
      active.add("alpha").add("beta");
      return active;
    }

    @Override
    public JsonNode enableTools(String sessionKey, Collection<String> ids) {
      return record("enable", ids);
    }

    @Override
    public JsonNode disableTools(String sessionKey, Collection<String> ids) {
      return record("disable", ids);
    }
  }

  private final RecordingClient client = new RecordingClient();
  private final MCPConnector connector = new MCPConnector(client, null);

  private MCPResponse run(String line) {
    return connector.executeRequest(new MCPRequest("request", null, null, null, CommandRegistry.detect(line), null), null);
  }

  @Test
  void enableCallsClientAndReportsAsLineComment() {
    MCPResponse response = run("/tool enable id1,id2");
    assertEquals(List.of("enable:id1,id2"), client.calls);
    assertEquals("request", response.id);
    assertEquals(IEditorInterface.LINE_COMMENT + " tools enabled: id1, id2\n" + IEditorInterface.LINE_COMMENT + " active tools: alpha, beta", response.resultText);
  }

  @Test
  void disableCallsClientAndReportsAsLineComment() {
    MCPResponse response = run("/tool disable id3");
    assertEquals(List.of("disable:id3"), client.calls);
    assertEquals(IEditorInterface.LINE_COMMENT + " tools disabled: id3\n" + IEditorInterface.LINE_COMMENT + " active tools: alpha, beta", response.resultText);
  }
}
