package xy.ai.conscious.connector.mcp;

import java.io.IOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse;
import java.net.http.HttpResponse.BodyHandlers;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.api.ext.IMCPCLauncher;
import xy.ai.conscious.api.ext.IMCPCLauncher.RestartResult;
import xy.ai.conscious.connector.claudecode.JsonUtil;
import xy.ai.conscious.core.LOG;

/**
 * Access to the MCPC control endpoint: availability check with a single launch attempt and the HTTP transport.
 * Instances are meant to be shared so that MCPC is launched at most once.
 */
public class MCPCEndpoint {
  private static final String CONTROL_URL = "http://localhost:9093/control/tool";
  private static final Duration TIMEOUT = Duration.ofSeconds(5);
  private final HttpClient http = HttpClient.newBuilder().connectTimeout(TIMEOUT).build();
  private final IMCPCLauncher launcher;
  private boolean launchAttempted;

  public MCPCEndpoint(IMCPCLauncher launcher) {
    this.launcher = launcher;
  }

  public boolean isMCPCAvailable() {
    if (ping())
      return true;
    synchronized (this) {
      if (launchAttempted)
        return false;
      launchAttempted = true;
    }
    if (launcher != null)
      return launcher.startMcpcLaunch(() -> ping());
    return false;
  }

  /**
   * Restarts MCPC if this instance launched it. A failed restart re-enables the
   * automatic launch of {@link #isMCPCAvailable()}.
   */
  public RestartResult restart() {
    if (launcher == null)
      return RestartResult.NOT_LAUNCHED;
    RestartResult result = launcher.restartMcpcLaunch(() -> ping());
    if (result != RestartResult.NOT_LAUNCHED)
      synchronized (this) {
        launchAttempted = result == RestartResult.RESTARTED;
      }
    return result;
  }

  private boolean ping() {
    try {
      send(JsonUtil.mapper().createObjectNode(), null);
      return true;
    } catch (IllegalStateException e) {
      return false;
    }
  }

  public JsonNode send(ObjectNode body, String sessionId) {
    try {
      String json = JsonUtil.write(body);
      String url = sessionId == null ? CONTROL_URL : CONTROL_URL + "?session=" + URLEncoder.encode(sessionId, StandardCharsets.UTF_8);
      HttpRequest request = HttpRequest.newBuilder().uri(URI.create(url)).timeout(TIMEOUT).header("Content-Type", "application/json").POST(BodyPublishers.ofString(json)).build();
      HttpResponse<String> response = http.send(request, BodyHandlers.ofString());
      if (response.statusCode() / 100 != 2) {
        LOG.error("control endpoint returned status " + response.statusCode());
        return null;
      }
      String responseBody = response.body();
      if (responseBody == null || responseBody.isBlank()) {
        LOG.error("control endpoint returned an empty body");
        return null;
      }
      return JsonUtil.readTree(responseBody);
    } catch (IOException | InterruptedException e) {
      LOG.error("Control endpoint unreachable", e);
      if (e instanceof InterruptedException)
        Thread.currentThread().interrupt();
      throw new IllegalStateException("Error on control endpoint", e);
    }
  }
}
