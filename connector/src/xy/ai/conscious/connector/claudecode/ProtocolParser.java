package xy.ai.conscious.connector.claudecode;

import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Iterator;
import java.util.Map;
import java.util.Map.Entry;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.core.AgentProfile;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.model.TokenStats;
import xy.ai.conscious.model.ModelMessage;

public class ProtocolParser {
  public static final String SYSTEM_INIT = "SystemInit: ";
  public static final String REASONING_TOKEN = "ReasoningToken: ";
  public static final String TOKEN_STATS = "Token Usage: ";
  private static final String TEXT_CACHE_PREEFIX = "text\0";
  private static final int TOOL_INPUT_MAX_LENGTH = 120;
  private final HookParser postProcessor = new HookParser();

  public void parseLine(CCResponse resp, CCSession session, IProgress sub, String line) {
    JsonNode node;
    try {
      node = JsonUtil.readTree(line);
    } catch (JsonProcessingException pe) {
      throw new IllegalStateException("Could not parse CLI line as JSON (length=" + line.length() + "): " + JsonUtil.abbreviate(line), pe);
    }
    String type = JsonUtil.plainText(node.path("type"));
    try {
      if ("result".equals(type)) {
        sub.setTaskName("Received final result");
        parseResult(resp, node);
      } else if ("tool_use".equals(type)) {
        sub.setTaskName("Received tool use request");
        parseToolUse(resp, node);
      } else if ("system".equals(type)) {
        String subtype = JsonUtil.plainText(node.path("subtype"));
        if ("init".equals(subtype)) {
          sub.setTaskName("Received system init metadata");
          parseSystemInitEvent(resp, node);
          updateLastParsedMessage(resp, session);
        }
      } else if ("stream_event".equals(type)) {
        String eventType = JsonUtil.plainText(node.path("event").path("type"));
        if ("message_delta".equals(eventType)) {
          collectMessageDeltaEvent(resp, node);
          updateLastParsedMessage(resp, session);
        }
      } else if ("rate_limit_event".equals(type))
        parseRateLimitEvent(node);
      else if ("assistant".equals(type)) {
        boolean recordToolUse = !AgentProfile.MCPC.equals(session.getParameters().agentProfile);
        parseAssistantEvents(node, resp, true, recordToolUse, sub.subProgress());
        updateLastParsedMessage(resp, session);
      }
    } catch (Exception ex) {
      LOG.error("Failed to process CLI event (type=" + type + ", length=" + line.length() + "): " + JsonUtil.abbreviate(line), ex);
      throw ex;
    }
  }

  private void updateLastParsedMessage(CCResponse resp, CCSession session) {
    if (!resp.events.isEmpty()) {
      String last = null;
      for (String v : resp.events.values()) last = v;
      session.setLastParsedMessage(last);
    }
  }

  private void parseResult(CCResponse resp, JsonNode node) {
    boolean isError = node.path("is_error").asBoolean(false) || "error".equals(node.path("subtype").asText());
    StringBuilder res = new StringBuilder();
    // plainText yields the logical result value without JSON quoting/escaping
    // (and handles a structured result node), instead of a bare asText().
    String resultText = postProcessor.process(JsonUtil.plainText(node.path("result")));
    resp.events.remove(TEXT_CACHE_PREEFIX + resultText);
    extractUsage(resp, node);
    appendEvents(resp.events, res);
    if (!resultText.isEmpty())
      res.append(resultText.strip()).append("\n");
    // Some subtypes (e.g. "error_during_execution") carry no "result" field but
    // report the failure(s) in an "errors" array instead.
    String errorsText = joinErrors(node.path("errors"));
    if (!errorsText.isEmpty())
      res.append(errorsText.strip()).append("\n");
    resp.resultText = res.toString();
    resp.isError = isError;
    resp.showStats = true;
  }

  private void extractUsage(CCResponse resp, JsonNode node) {
    JsonNode modelUsage = node.path("modelUsage");
    if (modelUsage.isObject()) {
      @SuppressWarnings("deprecation")
      Iterator<Entry<String, JsonNode>> fields = modelUsage.fields();
      TokenStats stats = new TokenStats();
      boolean hasCacheRead = fields.hasNext();
      while (fields.hasNext()) {
        JsonNode usage = fields.next().getValue();
        JsonNode cacheRead = usage.path("cacheReadInputTokens");
        hasCacheRead &= cacheRead.isIntegralNumber() && cacheRead.canConvertToLong();
        stats.inputToken += usage.path("inputTokens").asLong(0);
        stats.outputToken += usage.path("outputTokens").asLong(0);
        stats.cacheRead += cacheRead.asLong(0);
        stats.cacheCreate += usage.path("cacheCreationInputTokens").asLong(0);
      }
      resp.stats.add(stats);
      resp.hasResultCacheRead = hasCacheRead;
    }
  }

  public static void appendEvents(Map<String, String> events, StringBuilder resultText) {
    if (!events.isEmpty())
      for (String line : events.values()) resultText.append(line).append("\n");
  }

  private void parseToolUse(CCResponse resp, JsonNode node) {
    String toolName = node.path("name").asText("");
    String toolUseId = node.path("id").asText("");
    JsonNode input = node.path("input");
    String inputStr;
    if (input.isObject() && input.size() == 1) {
      @SuppressWarnings("deprecation")
      String val = JsonUtil.plainText(input.fields().next().getValue());
      inputStr = "`" + val + "`";
    } else
      inputStr = JsonUtil.compact(input);
    resp.setToolUse(commented("Tool: " + toolName + "\nInput: " + inputStr + "\nID: " + toolUseId), toolUseId);
  }

  private void parseAssistantEvents(JsonNode node, CCResponse resp, boolean recordText, boolean recordToolUse, IProgress mon) {
    IProgress sub = mon.setTask("Received Claude message", 1);
    JsonNode content = node.path("message").path("content");
    if (content.isArray())
      for (JsonNode block : content) {
        String blockType = block.path("type").asText();
        if ("thinking".equals(blockType)) {
          // Some versions use "thinking" field, others fall back to "text"
          String text = block.path("thinking").asText("");
          if (text.isEmpty())
            text = block.path("text").asText("");
          if (!text.isEmpty() && resp.events.putIfAbsent("thinking\0" + text, IEditorInterface.THINKING + "\n" + text) == null)
            resp.messages.add(new ModelMessage(ModelMessage.Kind.Thinking, text));
          sub.setTaskName("Claude is thinking");
        } else if (recordText && "text".equals(blockType)) {
          String text = block.path("text").asText("");
          if (!text.isEmpty() && resp.events.putIfAbsent(TEXT_CACHE_PREEFIX + text, IEditorInterface.TEXT + "\n " + text) == null)
            resp.messages.add(new ModelMessage(ModelMessage.Kind.Text, text));
        } else if (recordToolUse && "tool_use".equals(blockType)) {
          String toolName = block.path("name").asText("");
          String text = " " + toolName + "\n";
          JsonNode inputs = block.path("input");
          if (inputs.isObject()) {
            var inputNames = inputs.fieldNames();
            while (inputNames.hasNext()) {
              String inputName = inputNames.next();
              String value = JsonUtil.plainText(inputs.path(inputName));
              if (value.length() > TOOL_INPUT_MAX_LENGTH)
                value = value.substring(0, TOOL_INPUT_MAX_LENGTH) + "…";
              text += inputName + ": " + value.replace('\n', ' ') + "\n";
            }
          }
          if (!text.isEmpty()) {
            resp.events.putIfAbsent("tool\0" + text, IEditorInterface.TOOLUSE + text);
            sub.setTaskName("Claude uses tool: " + toolName);
          }
        }
      }
    sub.worked();
  }

  private void collectMessageDeltaEvent(CCResponse resp, JsonNode node) {
    long thinkingTokens = 0;
    JsonNode usage = node.path("event").path("usage");
    if (usage.isObject()) {
      JsonNode outputTokensDetails = usage.path("output_tokens_details");
      if (outputTokensDetails.isObject()) {
        thinkingTokens = outputTokensDetails.path("thinking_tokens").asLong(0);
        if (thinkingTokens > 0) {
          String key = "reasoning\0" + thinkingTokens;
          String value = REASONING_TOKEN + thinkingTokens;
          resp.events.putIfAbsent(key, value);
          resp.stats.reasoningToken += thinkingTokens;
        }
      }
    }
  }

  private void parseRateLimitEvent(JsonNode node) {
    try {
      JsonNode rateLimitInfo = node.path("rate_limit_info");
      String rateLimitType = rateLimitInfo.path("rateLimitType").asText();
      // Extract fields (use 0 for missing values)
      String status = rateLimitInfo.path("status").asText("unknown");
      long resetsAt = rateLimitInfo.path("resetsAt").asLong(0);
      double utilization = rateLimitInfo.path("utilization").asDouble(0.0);
      String errorCode = rateLimitInfo.path("errorCode").asText("");
      boolean canUserPurchaseCredits = rateLimitInfo.path("canUserPurchaseCredits").asBoolean(false);
      boolean hasChargeableSavedPaymentMethod = rateLimitInfo.path("hasChargeableSavedPaymentMethod").asBoolean(false);
      boolean isUsingOverage = rateLimitInfo.path("isUsingOverage").asBoolean(false);
      String overageStatus = rateLimitInfo.path("overageStatus").asText("");
      String overageDisabledReason = rateLimitInfo.path("overageDisabledReason").asText("");
      String resetsAtReadable = resetsAt > 0 ? new SimpleDateFormat("yyyy-MM-dd HH:mm:ss").format(new Date(resetsAt * 1000)) : "unknown";
      StringBuilder logMsg = new StringBuilder();
      logMsg.append("Rate Limit Event [").append(rateLimitType).append("]: ");
      logMsg.append("status=").append(status);
      logMsg.append(" | utilization=").append(String.format("%.2f%%", utilization * 100));
      logMsg.append(" | resets_at=").append(resetsAtReadable);
      if (!errorCode.isEmpty())
        logMsg.append(" | errorCode=").append(errorCode);
      if (canUserPurchaseCredits)
        logMsg.append(" | canUserPurchaseCredits=").append(canUserPurchaseCredits);
      if (hasChargeableSavedPaymentMethod)
        logMsg.append(" | hasChargeableSavedPaymentMethod=").append(hasChargeableSavedPaymentMethod);
      if (isUsingOverage)
        logMsg.append(" | isUsingOverage=").append(isUsingOverage);
      if (!overageStatus.isEmpty())
        logMsg.append(" | overageStatus=").append(overageStatus);
      if (!overageDisabledReason.isEmpty())
        logMsg.append(" | overageDisabledReason=").append(overageDisabledReason);
      LOG.info(logMsg.toString());
    } catch (Exception e) {
      LOG.error("Failed to process rate limit event", e);
      throw e;
    }
  }

  private void parseSystemInitEvent(CCResponse resp, JsonNode node) {
    Map<String, String> assistantEvents = resp.events;
    try {
      String cwd = node.path("cwd").asText("");
      String sessionId = node.path("session_id").asText("");
      String model = node.path("model").asText("");
      StringBuilder pluginNames = new StringBuilder();
      JsonNode plugins = node.path("plugins");
      if (plugins.isArray()) {
        boolean first = true;
        for (JsonNode plugin : plugins) {
          String name = plugin.path("name").asText("");
          if (!name.isEmpty()) {
            if (!first)
              pluginNames.append(", ");
            pluginNames.append(name);
            first = false;
          }
        }
      }
      String metadata = String.format("%s id=%s, cwd=%s, model=%s", SYSTEM_INIT, sessionId, cwd, model);
      assistantEvents.putIfAbsent("system_init\0metadata", metadata);
    } catch (Exception e) {
      LOG.error("Failed to parse system init event", e);
      throw e;
    }
  }

  private static String joinErrors(JsonNode errors) {
    if (!errors.isArray() || errors.isEmpty())
      return "";
    StringBuilder sb = new StringBuilder();
    for (JsonNode error : errors) {
      String text = JsonUtil.plainText(error);
      if (text.isEmpty())
        continue;
      if (sb.length() > 0)
        sb.append("\n");
      sb.append(text);
    }
    return sb.toString();
  }

  public static String commented(String input) {
    while (input.indexOf("\n\n") != -1) input = input.replace("\n\n", "\n");
    if (input.endsWith("\n"))
      input = input.substring(0, input.length() - 1);
    return "#:" + input.replace("\n", "\n#:");
  }
}
