package xy.ai.conscious.connector.google;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.google.genai.Client;
import com.google.genai.types.Content;
import com.google.genai.types.FunctionCall;
import com.google.genai.types.FunctionDeclaration;
import com.google.genai.types.GenerateContentConfig;
import com.google.genai.types.GenerateContentConfig.Builder;
import com.google.genai.types.GenerateContentResponse;
import com.google.genai.types.GenerateContentResponseUsageMetadata;
import com.google.genai.types.HarmBlockThreshold;
import com.google.genai.types.HarmCategory;
import com.google.genai.types.ModalityTokenCount;
import com.google.genai.types.Part;
import com.google.genai.types.SafetySetting;
import com.google.genai.types.ThinkingConfig;
import com.google.genai.types.Tool;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.IAIConnector;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.SessionAnswerBuilder;
import xy.ai.conscious.harness.SessionCallbacks;
import xy.ai.conscious.harness.SessionProcessor;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.connector.mcp.MCPCEndpoint;
import xy.ai.conscious.harness.Role;

public class GeminiConnector implements IAIConnector<GeminiRequest, GeminiResponse> {
  private final MCPClient mcpClient;
  private final MCPCEndpoint mcpc;
  private final ObjectMapper mapper = new ObjectMapper();
  private final SessionProcessor<Void> sessionProcessor;

  public GeminiConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<Void> sessionProcessor) {
    this.mcpClient = mcpClient;
    this.mcpc = mcpc;
    this.sessionProcessor = sessionProcessor;
  }

  @Override
  public KeyPattern getSupportedKeyPattern() {
    return KeyPattern.Gemini;
  }

  @Override
  public GeminiRequest createRequest(Prompt prompt, IProgress mon) {
    IProgress sub = mon.setTask("BuildRequest", 1);
    FrozenConfig fc = prompt.config;
    boolean batchFix = prompt.batch;
    int id = new Random().nextInt(Integer.MAX_VALUE);
    List<SafetySetting> safetySettings = List.of(SafetySetting.builder().category(HarmCategory.Known.HARM_CATEGORY_HATE_SPEECH).threshold(HarmBlockThreshold.Known.BLOCK_NONE).build(), SafetySetting.builder().category(HarmCategory.Known.HARM_CATEGORY_DANGEROUS_CONTENT).threshold(HarmBlockThreshold.Known.BLOCK_NONE).build());
    // not supported
    Map<String, String> labels = new HashMap<>();
    labels.put(GeminiRequest.CUSTOM_ID, id + "");
    Builder config = GenerateContentConfig.builder().seed(id).thinkingConfig(ThinkingConfig.builder().thinkingBudget(getThinkingBudget(fc.reasoning, fc))).candidateCount(1).temperature(fc.temperature.floatValue()).topP(fc.topP.floatValue()).maxOutputTokens(fc.maxOutputTokens.intValue());
    if (!batchFix)
      config.safetySettings(safetySettings);
    List<Content> proccessedInputs = new ArrayList<>();
    if (fc.systemPrompt != null && !fc.systemPrompt.isBlank()) {
      Content systemInstruction = Content.fromParts(Part.fromText(fc.systemPrompt));
      if (!batchFix)
        config.systemInstruction(systemInstruction);
      else
        proccessedInputs.add(systemInstruction.toBuilder().role("model").build());
    }
    if (prompt.inputs != null && !prompt.inputs.isEmpty()) {
      SessionCallbacks.Request<Void> cb = new SessionCallbacks.Request<>() {

        @Override
        public Void message(Role role, String text) {
          proccessedInputs.add(Content.builder().parts(Part.fromText(text)).role("model").build());
          return null;
        }
      };
      sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, cb);
      cb.assertFullfilledTool();
    }
    if (fc.tools != null && !fc.tools.isEmpty()) {
      if (!mcpc.isMCPCAvailable())
        throw new IllegalStateException("MCPC not reachable for tools");
      appendTools(config, fc.tools);
    }
    GenerateContentConfig contentConfig = config.build();
    sub.worked();
    return new GeminiRequest(fc.model, proccessedInputs, contentConfig, id + "");
  }

  private void appendTools(Builder config, List<String> tools) {
    List<FunctionDeclaration> declarations = new ArrayList<>();
    for (String toolName : tools) {
      JsonNode tool = mcpClient.findTool(toolName);
      if (tool == null)
        continue;
      JsonNode inputSchema = tool.path("inputSchema");
      Object schema = inputSchema.isObject() ? mapper.convertValue(inputSchema, Object.class) : Map.of();
      declarations.add(FunctionDeclaration.builder().name(tool.path("name").asText(toolName)).description(tool.path("description").asText("")).parametersJsonSchema(schema).build());
    }
    if (!declarations.isEmpty())
      config.tools(List.of(Tool.builder().functionDeclarations(declarations).build()));
  }

  private Integer getThinkingBudget(Reasoning reasoning, FrozenConfig fc) {
    switch(reasoning) {
      case Budget:
        return fc.reasoningBudget;
      case Unlimited:
        return -1;
      case Disabled:
        return 0;
      default:
    }
    throw new IllegalArgumentException("Unsupported reasoning setting");
  }

  @Override
  public GeminiResponse executeRequest(GeminiRequest req, IProgress mon) {
    var client = Client.builder().apiKey(req.getPrompt().config.keys).build();
    GenerateContentResponse res = client.models.generateContent(req.model.apiName, req.prompt, req.config);
    return new GeminiResponse(req.getID(), res);
  }

  @Override
  public AIAnswer convertResponse(GeminiResponse resp, IProgress mon) {
    GenerateContentResponse cresp = resp.response;
    IProgress sub = mon.setTask("Convert Respone", 1);
    AIAnswer res = new AIAnswer(resp.id);
    SessionAnswerBuilder answer = new SessionAnswerBuilder();
    answer.text(cresp.text());
    List<FunctionCall> calls = cresp.functionCalls();
    if (calls != null)
      for (FunctionCall call : calls) {
        JsonNode args = call.args().isPresent() ? mapper.valueToTree(call.args().get()) : mapper.createObjectNode();
        answer.toolCall("", call.name().orElse("unknown"), args);
      }
    res.answer = answer.toString();
    res.messages.addAll(answer.messages());
    if (cresp.usageMetadata().isPresent()) {
      GenerateContentResponseUsageMetadata usage = cresp.usageMetadata().get();
      res.stats.inputToken = usage.promptTokenCount().orElse(-1).intValue();
      res.stats.reasoningToken = usage.thoughtsTokenCount().orElse(-1).intValue();
      res.stats.totalToken = usage.totalTokenCount().orElse(-1).intValue();
      if (usage.promptTokensDetails().isPresent()) {
        List<ModalityTokenCount> details = usage.promptTokensDetails().get();
        details.isEmpty();
      }
    }
    switch(cresp.finishReason().knownEnum()) {
      case STOP:
        // no error
        break;
      case BLOCKLIST:
      case FINISH_REASON_UNSPECIFIED:
      case IMAGE_SAFETY:
      case LANGUAGE:
      case MALFORMED_FUNCTION_CALL:
      case MAX_TOKENS:
      case OTHER:
      case PROHIBITED_CONTENT:
      case RECITATION:
      case SAFETY:
      case SPII:
      case UNEXPECTED_TOOL_CALL:
      default:
        res.answer += "Error: " + cresp.finishReason().knownEnum().name();
    }
    sub.worked();
    return res;
  }
}
