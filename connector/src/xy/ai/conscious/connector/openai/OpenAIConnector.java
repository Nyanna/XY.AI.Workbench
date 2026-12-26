package xy.ai.conscious.connector.openai;

import java.util.List;
import java.util.Optional;
import java.util.Random;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.BooleanNode;
import com.fasterxml.jackson.databind.node.DoubleNode;
import com.fasterxml.jackson.databind.node.LongNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.fasterxml.jackson.databind.node.TextNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.IAIConnector;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.connector.openapi.openai.components.AnyOfModel;
import xy.ai.conscious.connector.openapi.openai.components.FunctionTool;
import xy.ai.conscious.connector.openapi.openai.components.FunctionToolCall;
import xy.ai.conscious.connector.openapi.openai.components.InputElementContentList;
import xy.ai.conscious.connector.openapi.openai.components.ModelResponseProperties;
import xy.ai.conscious.connector.openapi.openai.components.OneOfContentElement;
import xy.ai.conscious.connector.openapi.openai.components.OneOfToolsElement;
import xy.ai.conscious.connector.openapi.openai.components.OutputMessage;
import xy.ai.conscious.connector.openapi.openai.components.ReasoningItem;
import xy.ai.conscious.connector.openapi.openai.components.ResponseProperties;
import xy.ai.conscious.connector.openapi.openai.components.ToolsList;
import xy.ai.conscious.connector.openapi.openai.enums.ToolChoiceTypeEnum;
import xy.ai.conscious.connector.openapi.openai.enums.TypeEnum;
import xy.ai.conscious.connector.openapi.openai.lists.EasyInputMessage;
import xy.ai.conscious.connector.openapi.openai.lists.OneOfContent;
import xy.ai.conscious.connector.openapi.openai.lists.RoleEnum;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfEffort;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfLine;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfParallelToolCalls;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfParam;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfParameters;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfReasoning;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfSummary;
import xy.ai.conscious.connector.openapi.openai.operators.AnyOfTemperature;
import xy.ai.conscious.connector.openapi.openai.operators.EffortEnum;
import xy.ai.conscious.connector.openapi.openai.operators.SummaryEnum;
import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.AllOfBody;
import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.CreateResponseAllOfPart;
import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.OneOfInput;
import xy.ai.conscious.connector.openapi.openai.responses.Responses;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.AnyOfError;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.AnyOfIncompleteDetails;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.AnyOfInstructions;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.OneOfElement;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.OutputList;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.ResponseAllOfPart;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.ResponseErrorAnyOfPart;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.ResponseUsage;
import xy.ai.conscious.connector.openapi.openai.responses.code200.json.ResponsesCode200Json;
import xy.ai.conscious.core.LOG;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.Role;
import xy.ai.conscious.harness.SessionAnswerBuilder;
import xy.ai.conscious.harness.SessionCallbacks;
import xy.ai.conscious.harness.SessionProcessor;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.model.Reasoning;
import java.util.ArrayList;
import xy.ai.conscious.connector.openapi.openai.components.InputElementTypeEnum;
import xy.ai.conscious.connector.openapi.openai.enums.OutputElementTypeEnum;
import xy.ai.conscious.connector.openapi.openai.lists.FunctionCallOutputItemParam;
import xy.ai.conscious.connector.openapi.openai.lists.OneOfOutput;
import xy.ai.conscious.harness.SessionRenderer;
import xy.ai.conscious.harness.ToolCall;
import xy.ai.conscious.harness.ToolResult;
import xy.ai.conscious.connector.mcp.MCPCEndpoint;
import xy.ai.conscious.api.ext.IMCPCLauncher;
import xy.ai.conscious.connector.openai.OpenAIBearerResolver.ExpiredTokenException;
import java.nio.file.Path;

public class OpenAIConnector implements IAIConnector<OpenAIRequest, OpenAIResponse> {
  static final String BASE_URL = "https://api.openai.com/v1";
  static final String TOOL_NAMESPACE = "mcp";
  private static final String REFRESH_LAUNCH_NAME = "Refresh OpenAI";
  private final MCPClient mcpClient;
  private final MCPCEndpoint mcpc;
  private final IMCPCLauncher launcher;
  private final ObjectMapper mapper = new ObjectMapper();
  private final OpenAIBearerResolver bearerResolver = OpenAIBearerResolver.shared();
  private final SessionProcessor<ObjectNode> sessionProcessor;

  public OpenAIConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<ObjectNode> sessionProcessor, IMCPCLauncher launcher) {
    this.mcpClient = mcpClient;
    this.mcpc = mcpc;
    this.sessionProcessor = sessionProcessor;
    this.launcher = launcher;
  }

  @Override
  public KeyPattern getSupportedKeyPattern() {
    return KeyPattern.OpenAI;
  }

  /**
   * Resolves {@code oaiapp_*} client ids to a bearer token; other keys are returned unchanged.
   */
  public String resolveBearer(String key) {
    return bearerResolver.resolve(key);
  }

  @Override
  public OpenAIRequest createRequest(Prompt prompt, IProgress mon) {
    IProgress sub = mon.setTask("BuildRequest", 1);
    FrozenConfig fc = prompt.config;
    AllOfBody requestBody = new AllOfBody(mapper.createObjectNode());
    String reqId = Integer.toString(new Random().nextInt(Integer.MAX_VALUE));
    ResponseProperties props = requestBody.getResponseProperties();
    props.setModel(new AnyOfModel(TextNode.valueOf(fc.model.apiName)));
    boolean oauth = OpenAIBearerResolver.isOAuth(fc.keys);
    if (oauth)
      ((ObjectNode) requestBody.node()).put("stream", true);
    else
      props.setMaxToolCalls(new AnyOfLine(LongNode.valueOf(0)));
    CreateResponseAllOfPart part = requestBody.getCreateResponseAllOfPart();
    if (!oauth && fc.maxOutputTokens != null)
      part.setMaxOutputTokens(new AnyOfLine(LongNode.valueOf(fc.maxOutputTokens)));
    part.setParallelToolCalls(new AnyOfParallelToolCalls(BooleanNode.FALSE));
    // stateless: reasoning items are replayed from the session via encrypted_content
    part.setStore(new AnyOfParallelToolCalls(BooleanNode.FALSE));
    String systemText = sessionProcessor.renderSystemPrompt(fc);
    if (systemText != null && !systemText.isBlank())
      part.setInstructions(new AnyOfParam(TextNode.valueOf(systemText)));
    ModelResponseProperties modelProps = requestBody.getCreateModelResponsePropertiesAllOf().getModelResponseProperties();
    if (!oauth) {
      modelProps.setSafetyIdentifier(new AnyOfParam(TextNode.valueOf(reqId)));
      // temperature or top_p, the API recommends altering only one of them
      if (fc.model.cap.isSupportTemperature(fc.reasoning) && fc.temperature != null)
        modelProps.setTemperature(new AnyOfTemperature(DoubleNode.valueOf(fc.temperature)));
      if (fc.model.cap.isSupportTopP(fc.reasoning) && fc.topP != null)
        modelProps.setTopP(new AnyOfTemperature(DoubleNode.valueOf(fc.topP)));
    }
    xy.ai.conscious.connector.openapi.openai.operators.Reasoning reasoning = new xy.ai.conscious.connector.openapi.openai.operators.Reasoning();
    EffortEnum effort = toEffort(fc.reasoning);
    if (effort != null)
      reasoning.setEffort(new AnyOfEffort(TextNode.valueOf(effort.rawValue())));
    reasoning.setSummary(new AnyOfSummary(TextNode.valueOf(SummaryEnum.AUTO.rawValue())));
    part.setReasoning(new AnyOfReasoning(reasoning.node()));
    if (effort != null && effort != EffortEnum.NONE)
      ((ObjectNode) requestBody.node()).putArray("include").add("reasoning.encrypted_content");
    ArrayNode input = mapper.createArrayNode();
    SessionRequestCallbacks callbacks = new SessionRequestCallbacks(oauth);
    if (prompt.inputs != null && !prompt.inputs.isEmpty())
      for (ObjectNode item : sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callbacks)) input.add(item);
    callbacks.assertFullfilledTool();
    String cacheKey = callbacks.cacheSource == null ? prompt.sessionId() : prompt.sessionIdForPath(callbacks.cacheSource.toString());
    modelProps.setPromptCacheKey(new AnyOfParam(TextNode.valueOf(cacheKey)));
    if (input.size() > 0)
      part.setInput(new OneOfInput(input));
    if (fc.tools != null && !fc.tools.isEmpty()) {
      if (!mcpc.isMCPCAvailable())
        throw new IllegalStateException("MCPC not reachable for tools");
      appendTools(requestBody, fc.tools, oauth);
    }
    sub.worked();
    return new OpenAIRequest(requestBody, reqId, cacheKey);
  }

  private void appendTools(AllOfBody requestBody, List<String> tools, boolean oauth) {
    ToolsList toolsList = new ToolsList(mapper.createArrayNode());
    for (String toolName : tools) {
      JsonNode tool = mcpClient.findTool(toolName);
      if (tool == null)
        continue;
      ObjectNode toolNode = mapper.createObjectNode();
      FunctionTool ft = new FunctionTool(toolNode);
      ft.setType(ToolChoiceTypeEnum.FUNCTION);
      ft.setName(tool.path("name").asText(toolName));
      ft.setDescription(new AnyOfParam(TextNode.valueOf(tool.path("description").asText(""))));
      ft.setParameters(new AnyOfParameters(tool.path("inputSchema")));
      ft.setStrict(new AnyOfParallelToolCalls(BooleanNode.FALSE));
      toolsList.add(new OneOfToolsElement(toolNode));
    }
    if (toolsList.size() == 0)
      return;
    if (oauth) {
      ObjectNode namespace = mapper.createObjectNode();
      namespace.put("type", "namespace");
      namespace.put("name", TOOL_NAMESPACE);
      namespace.put("description", "Tools provided by the workbench");
      ArrayNode nested = namespace.putArray("tools");
      for (int i = 0; i < toolsList.size(); i++) nested.add(toolsList.get(i).node());
      ToolsList wrapped = new ToolsList(mapper.createArrayNode());
      wrapped.add(new OneOfToolsElement(namespace));
      toolsList = wrapped;
    }
    requestBody.getResponseProperties().setTools(toolsList);
  }

  private final class SessionRequestCallbacks extends SessionCallbacks.Request<ObjectNode> {
    private final boolean oauth;
    private String lastCallId;
    private Path cacheSource;
    private boolean hasInput;

    SessionRequestCallbacks(boolean oauth) {
      this.oauth = oauth;
    }

    @Override
    public void restoreCache(Path source) {
      // Before the first input item, later includes (including recursive ones) win.
      if (!hasInput)
        cacheSource = source;
    }

    @Override
    public ObjectNode message(Role role, String text) {
      hasInput = true;
      ObjectNode node = mapper.createObjectNode();
      EasyInputMessage msg = new EasyInputMessage(node);
      msg.setType(TypeEnum.MESSAGE);
      msg.setRole(role == Role.Agent ? RoleEnum.ASSISTANT : RoleEnum.USER);
      msg.setContent(new OneOfContent(TextNode.valueOf(text)));
      return node;
    }

    @Override
    protected ObjectNode renderToolCall(ToolCall call) {
      hasInput = true;
      ObjectNode node = mapper.createObjectNode();
      FunctionToolCall ftc = new FunctionToolCall(node);
      ftc.setType(InputElementTypeEnum.FUNCTION_CALL);
      ftc.setCallId(lastCallId = call.id);
      ftc.setName(call.name);
      if (oauth)
        ftc.setNamespace(TOOL_NAMESPACE);
      ftc.setArguments(call.arguments == null ? "{}" : call.arguments.toString());
      return node;
    }

    @Override
    protected ObjectNode renderToolResult(ToolResult result) {
      hasInput = true;
      ObjectNode node = mapper.createObjectNode();
      FunctionCallOutputItemParam out = new FunctionCallOutputItemParam(node);
      out.setType(OutputElementTypeEnum.FUNCTION_CALL_OUTPUT);
      out.setCallId(new AnyOfParam(TextNode.valueOf(result.id != null ? result.id : lastCallId != null ? lastCallId : "")));
      out.setOutput(new OneOfOutput(TextNode.valueOf(result.content == null ? "" : result.content)));
      return node;
    }

    @Override
    public ObjectNode reasoning(Role role, List<String> texts, String meta) {
      hasInput = true;
      if (meta != null && !meta.isBlank())
        try {
          JsonNode item = mapper.readTree(meta);
          // sessions stored before reasoning replay carry an empty meta object
          if (item.isObject() && item.has("type"))
            return (ObjectNode) item;
        } catch (Exception e) {
          LOG.error("Invalid Thinking Meta JSON, falling back to plain text: " + e.getMessage(), e);
        }
      return message(role, SessionRenderer.reasoning(texts, null));
    }
  }

  private EffortEnum toEffort(Reasoning reasoning) {
    if (reasoning == null)
      return null;
    switch(reasoning) {
      case Disabled:
        return EffortEnum.NONE;
      case minimal:
        return EffortEnum.MINIMAL;
      case low:
        return EffortEnum.LOW;
      case medium:
        return EffortEnum.MEDIUM;
      case high:
        return EffortEnum.HIGH;
      case xhigh:
        return EffortEnum.XHIGH;
      case max:
        return EffortEnum.MAX;
      default:
        return null;
    }
  }

  @Override
  public OpenAIResponse executeRequest(OpenAIRequest req, IProgress mon) {
    String keys = req.getPrompt().config.keys;
    boolean oauth = OpenAIBearerResolver.isOAuth(keys);
    String bearer;
    try {
      bearer = resolveBearer(keys);
    } catch (ExpiredTokenException e) {
      return retryAfterRefresh(req, keys, null, mon);
    }
    Responses response = send(req, bearer, oauth, mon);
    if (oauth && "401".equals(response.statusCode()))
      return retryAfterRefresh(req, keys, bearer, mon);
    return new OpenAIResponse(response, req.getID());
  }

  private Responses send(OpenAIRequest req, String bearer, boolean oauth, IProgress mon) {
    String cacheKey = req.cacheKey == null ? req.getPrompt().sessionId() : req.cacheKey;
    var client = new OpenAIResponsesClient(BASE_URL, bearer, oauth, cacheKey, mon);
    return client.createResponse(req.request);
  }

  private OpenAIResponse retryAfterRefresh(OpenAIRequest req, String key, String rejectedBearer, IProgress mon) {
    mon.setTaskName("Refresh OpenAI OAuth token");
    String bearer = refreshBearer(key, rejectedBearer);
    mon.setTaskName("Retry OpenAI request");
    Responses response = send(req, bearer, true, mon);
    String failure = "OpenAI request failed after OAuth refresh: ";
    if (!"200".equals(response.statusCode())) {
      String body = response.body();
      throw new IllegalStateException(failure + "HTTP " + response.statusCode() + (body == null || body.isBlank() ? "" : ": " + body));
    }
    ResponsesCode200Json code200 = response.getCode200();
    if (code200 == null || !code200.isJson() || code200.getJson() == null)
      throw new IllegalStateException(failure + "unexpected response content");
    ResponseAllOfPart part = code200.getJson().getResponseAllOfPart();
    AnyOfError error = part.getError();
    if (error != null && !error.isNull())
      throw new IllegalStateException(failure + error.node().path("message").asText("response reported an error"));
    AnyOfIncompleteDetails incomplete = part.getIncompleteDetails();
    if (incomplete != null && !incomplete.isNull())
      throw new IllegalStateException(failure + "incomplete response: " + incomplete.node().path("reason").asText("unknown reason"));
    return new OpenAIResponse(response, req.getID());
  }

  private synchronized String refreshBearer(String key, String rejectedBearer) {
    try {
      // A concurrent request may already have refreshed the token.
      String current = bearerResolver.reload(key);
      if (!current.equals(rejectedBearer))
        return current;
    } catch (ExpiredTokenException e) {
      // The token on disk still needs refreshing.
    }
    launcher.runLaunchConfiguration(REFRESH_LAUNCH_NAME);
    return bearerResolver.reload(key);
  }

  @Override
  public AIAnswer convertResponse(OpenAIResponse response, IProgress mon) {
    Responses resp = response.response;
    IProgress sub = mon.setTask("Convert Respone", 1);
    AIAnswer res = new AIAnswer(response.id);
    if (!"200".equals(resp.statusCode())) {
      String body = resp.body();
      LOG.error("OpenAI request failed: HTTP " + resp.statusCode() + (body.isEmpty() ? "" : " - " + body));
      res.answer = "HTTP " + resp.statusCode() + (body.isEmpty() ? "" : ": " + body);
      sub.worked();
      return res;
    }
    ResponsesCode200Json code200 = resp.getCode200();
    if (code200 == null || !code200.isJson() || code200.getJson() == null) {
      LOG.error("Unexpected OpenAI response content type: " + (code200 == null ? "none" : code200.contentType()));
      sub.worked();
      return res;
    }
    ResponseAllOfPart part = code200.getJson().getResponseAllOfPart();
    ResponseUsage usage = part.getUsage();
    if (usage != null) {
      if (usage.getInputTokens() != null)
        res.stats.inputToken = usage.getInputTokens();
      if (usage.getOutputTokens() != null)
        res.stats.outputToken = usage.getOutputTokens();
      if (usage.getTotalTokens() != null)
        res.stats.totalToken = usage.getTotalTokens();
      var ind = usage.getInputTokensDetails();
      if (ind != null) {
        Long cacheRead = ind.getCachedTokens();
        res.stats.cacheRead = Optional.ofNullable(cacheRead).orElse(0L);
        res.hasResultCacheRead = cacheRead != null;
        res.stats.cacheCreate = Optional.ofNullable(ind.getCacheWriteTokens()).orElse(0L);
      }
      var outd = usage.getOutputTokensDetails();
      if (outd != null)
        res.stats.reasoningToken = Optional.ofNullable(outd.getReasoningTokens()).orElse(0L);
    }
    // cached tokens are part of the input tokens
    res.stats.inputToken -= res.stats.cacheRead;
    AnyOfInstructions instructions = part.getInstructions();
    if (instructions != null && !instructions.isNull() && instructions.getOneOfInstructions() != null && instructions.getOneOfInstructions().isString())
      res.instructions = instructions.getOneOfInstructions().getString();
    AnyOfIncompleteDetails incomplete = part.getIncompleteDetails();
    if (incomplete != null && !incomplete.isNull())
      LOG.error("Incomplete: " + incomplete.node());
    AnyOfError error = part.getError();
    if (error != null && !error.isNull() && error.isResponseErrorAnyOfPart()) {
      ResponseErrorAnyOfPart err = error.getResponseErrorAnyOfPart();
      res.answer = err.getCode().rawValue() + ": " + err.getMessage();
      LOG.error("Error: " + err.getCode().rawValue() + " " + err.getMessage());
    } else {
      SessionAnswerBuilder answer = new SessionAnswerBuilder();
      OutputList output = part.getOutput();
      if (output != null)
        for (int i = 0; i < output.size(); i++) {
          OneOfElement el = output.get(i);
          if (el.isOutputMessage()) {
            OutputMessage msg = el.getOutputMessage();
            InputElementContentList content = msg.getContent();
            StringBuilder text = new StringBuilder();
            for (int j = 0; content != null && j < content.size(); j++) {
              OneOfContentElement c = content.get(j);
              if (c.isOutputTextContent())
                text.append(c.getOutputTextContent().getText());
              else if (c.isRefusalContent())
                LOG.error("Refusal: " + c.getRefusalContent().getRefusal());
            }
            answer.text(text.toString());
          } else if (el.isFunctionToolCall()) {
            FunctionToolCall call = el.getFunctionToolCall();
            JsonNode args;
            try {
              args = mapper.readTree(call.getArguments());
            } catch (Exception e) {
              args = mapper.createObjectNode();
            }
            answer.toolCall(call.getCallId(), call.getName(), args);
          } else if (el.isReasoningItem()) {
            ReasoningItem reasoning = el.getReasoningItem();
            // the item is kept as meta with its texts replaced by placeholders, so it can be replayed byte-exact
            JsonNode meta = reasoning.node().deepCopy();
            List<String> texts = new ArrayList<>();
            extractTexts(meta.path("summary"), texts);
            extractTexts(meta.path("content"), texts);
            answer.reasoning(texts, meta.toString());
          } else
            LOG.info("Other output!");
        }
      res.answer = answer.toString();
      res.messages.addAll(answer.messages());
    }
    sub.worked();
    return res;
  }

  private static void extractTexts(JsonNode array, List<String> texts) {
    for (JsonNode el : array) if (el instanceof ObjectNode obj) {
      texts.add(obj.path("text").asText(""));
      obj.put("text", SessionRenderer.reasoningPlaceholder(texts.size() - 1));
    }
  }
}
