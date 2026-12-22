package xy.ai.conscious.connector.mcp;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import org.junit.jupiter.api.Test;
import com.fasterxml.jackson.databind.JsonNode;
import xy.ai.conscious.commands.CommandRegistry;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.connector.claudecode.YamlRenderer;

class MCPConnectorDenialTest {
  private static final String CALL_ID = "call_0c5bebd8c5764677a3042245a2b4777a";
  private final MCPConnector connector = new MCPConnector(null, null);

  @Test
  void denyWithoutReasonReturnsDefaultToolResult() throws Exception {
    assertDenial(" deny", null, "Tool execution denied");
  }

  @Test
  void denyWithReasonReturnsExactTextWithoutReadingYaml() throws Exception {
    String reason = "Not permitted: \"read  only\"";
    assertDenial("\tdeny  " + reason, "[", reason);
  }

  @Test
  void ordinaryCallStillRequiresYaml() {
    assertThrows(IllegalArgumentException.class, () -> connector.executeRequest(request("", null), null));
  }

  private void assertDenial(String suffix, String yaml, String expected) throws Exception {
    MCPResponse response = connector.executeRequest(request(suffix, yaml), null);
    assertEquals("request", response.id);
    String prefix = IEditorInterface.TOOLRESULT + "\n```yaml\n";
    String closingFence = "\n```";
    assertTrue(response.resultText.startsWith(prefix));
    assertTrue(response.resultText.endsWith(closingFence));
    JsonNode result = new YamlRenderer().readTree(response.resultText.substring(prefix.length(), response.resultText.length() - closingFence.length()));
    assertEquals(CALL_ID, result.path("id").asText());
    assertEquals(expected, result.path("result").asText());
  }

  private MCPRequest request(String suffix, String yaml) {
    return new MCPRequest("request", null, null, null, CommandRegistry.detect("/call " + CALL_ID + suffix), yaml);
  }
}
