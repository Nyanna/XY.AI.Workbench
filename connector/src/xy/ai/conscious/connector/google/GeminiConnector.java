package xy.ai.conscious.connector.google;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ThreadLocalRandom;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.IAIConnector;
import xy.ai.conscious.connector.mcp.MCPCEndpoint;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.connector.openapi.gemini.V1Client;
import xy.ai.conscious.connector.openapi.gemini.V1ClientImpl;
import xy.ai.conscious.connector.openapi.gemini.components.GenerationConfig;
import xy.ai.conscious.connector.openapi.gemini.components.Interaction;
import xy.ai.conscious.connector.openapi.gemini.components.OneOfBodyInput;
import xy.ai.conscious.connector.openapi.gemini.components.ThinkingLevelEnum;
import xy.ai.conscious.connector.openapi.gemini.request.v1.interactions.post.json.CreateModelInteractionParams;
import xy.ai.conscious.connector.openapi.gemini.request.v1.interactions.post.json.OneOfBody;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.Role;
import xy.ai.conscious.harness.SessionAnswerBuilder;
import xy.ai.conscious.harness.SessionCallbacks;
import xy.ai.conscious.harness.SessionProcessor;
import xy.ai.conscious.harness.ToolCall;
import xy.ai.conscious.harness.ToolResult;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.conscious.model.CacheMode;
import xy.ai.conscious.model.Model.KeyPattern;
import xy.ai.conscious.model.Reasoning;
import xy.ai.conscious.harness.SessionRenderer;
import xy.ai.conscious.connector.openapi.gemini.lists.UserInputStep;
import xy.ai.conscious.connector.openapi.gemini.components.ModelEnum;
import xy.ai.conscious.connector.openapi.gemini.components.OneOfInput;
import xy.ai.conscious.connector.openapi.gemini.components.TextContent;
import xy.ai.conscious.connector.openapi.gemini.enums.TypeEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.BodyStepsElementTypeEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.BodyToolsList;
import xy.ai.conscious.connector.openapi.gemini.lists.ElementTypeEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.Function;
import xy.ai.conscious.connector.openapi.gemini.lists.FunctionCallStep;
import xy.ai.conscious.connector.openapi.gemini.lists.FunctionResultEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.FunctionResultStep;
import xy.ai.conscious.connector.openapi.gemini.lists.InputList;
import xy.ai.conscious.connector.openapi.gemini.lists.ModelOutputStep;
import xy.ai.conscious.connector.openapi.gemini.lists.OneOfResult;
import xy.ai.conscious.connector.openapi.gemini.lists.OneOfStepsElement;
import xy.ai.conscious.connector.openapi.gemini.lists.OneOfToolsElement;
import xy.ai.conscious.connector.openapi.gemini.lists.StepsElementTypeEnum;
import xy.ai.conscious.connector.openapi.gemini.lists.ThoughtStep;
import xy.ai.conscious.connector.openapi.gemini.lists.ToolsElementTypeEnum;

public class GeminiConnector implements IAIConnector<GeminiRequest, GeminiResponse> {
  static final String BASE_URL = "https://generativelanguage.googleapis.com";
  static final ObjectMapper JSON = new ObjectMapper();
  private final MCPClient mcpClient;
  private final MCPCEndpoint mcpc;
  private final SessionProcessor<OneOfStepsElement> sessionProcessor;

  public GeminiConnector(MCPClient mcpClient, MCPCEndpoint mcpc, SessionProcessor<OneOfStepsElement> sessionProcessor) {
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
    IProgress sub = mon.setTask("Build Gemini request", 1);
    FrozenConfig fc = prompt.config;
    String id = Integer.toString(ThreadLocalRandom.current().nextInt(Integer.MAX_VALUE));
    OneOfBody body = new OneOfBody(JSON.createObjectNode());
    CreateModelInteractionParams request = body.getCreateModelInteractionParams();
    setModel(request, fc.model.apiName);
    String systemText = sessionProcessor.renderSystemPrompt(fc);
    if (systemText != null && !systemText.isBlank())
      request.setSystemInstruction(systemText);
    GenerationConfig generation = new GenerationConfig();
    if (fc.maxOutputTokens != null)
      generation.setMaxOutputTokens(fc.maxOutputTokens);
    ThinkingLevelEnum level = thinkingLevel(fc);
    if (level != null)
      generation.setThinkingLevel(level);
    request.setGenerationConfig(generation);
    appendTools(request, fc.tools);
    // Multiple independent inputs are not a single document with a well-defined EOF.
    boolean resume = !prompt.batch && fc.cacheMode != CacheMode.Disabled && prompt.arg.processorEnabled && prompt.inputs != null && prompt.inputs.stream().filter(s -> s != null && !s.isBlank()).count() == 1;
    SessionConversion callback = resume ? new GeminiHistory(prompt.sessionId()) : new SessionConversion();
    List<OneOfStepsElement> steps = sessionProcessor.process(prompt.inputs, prompt.arg.processorEnabled, callback);
    request.setInput(callback.input(steps));
    request.setPreviousInteractionId(callback.getPreviousInteractionId());
    request.setStore(resume);
    sub.worked();
    return new GeminiRequest(id, body, callback.checksumPrefix());
  }

  static class SessionConversion implements SessionCallbacks<OneOfStepsElement> {
    private final Map<String, String> calls;

    SessionConversion() {
      calls = new HashMap<>();
    }

    OneOfBodyInput input(List<OneOfStepsElement> steps) {
      OneOfBodyInput input = new OneOfBodyInput(JSON.createArrayNode());
      steps.forEach(input.getStepsList()::add);
      return input;
    }

    OneOfStepsElement emit(OneOfStepsElement step) {
      return step;
    }

    String getPreviousInteractionId() {
      return null;
    }

    String checksumPrefix() {
      return null;
    }

    @Override
    public OneOfStepsElement message(Role role, String value) {
      return appendText(role, value);
    }

    private OneOfStepsElement appendText(Role role, String value) {
      OneOfInput part = new OneOfInput(JSON.createObjectNode());
      TextContent text = part.getTextContent();
      text.setType(TypeEnum.TEXT);
      text.setText(value);
      InputList content = new InputList();
      content.add(part);
      OneOfStepsElement element = new OneOfStepsElement(JSON.createObjectNode());
      if (role == Role.Agent) {
        ModelOutputStep step = element.getModelOutputStep();
        step.setType(ElementTypeEnum.MODEL_OUTPUT);
        step.setContent(content);
      } else {
        UserInputStep step = element.getUserInputStep();
        step.setType(StepsElementTypeEnum.USER_INPUT);
        step.setContent(content);
      }
      return emit(element);
    }

    @Override
    public OneOfStepsElement toolCall(ToolCall call) {
      OneOfStepsElement element = new OneOfStepsElement(JSON.createObjectNode());
      FunctionCallStep step = element.getFunctionCallStep();
      step.setType(BodyStepsElementTypeEnum.FUNCTION_CALL);
      step.setName(call.name);
      if (call.id != null && !call.id.isBlank()) {
        calls.put(call.id, call.name);
        step.setId(call.id);
      }
      step.setArguments(call.arguments == null ? JSON.createObjectNode() : call.arguments);
      return emit(element);
    }

    @Override
    public OneOfStepsElement toolResult(ToolResult result) {
      String name = calls.get(result.id);
      if (name == null && result.node != null)
        name = result.node.path("tool").asText(null);
      if (name == null)
        return appendText(Role.User, SessionRenderer.toolResult(result));
      OneOfStepsElement element = new OneOfStepsElement(JSON.createObjectNode());
      FunctionResultStep step = element.getFunctionResultStep();
      step.setType(FunctionResultEnum.FUNCTION_RESULT);
      step.setCallId(result.id);
      step.setName(name);
      JsonNode value = result.node == null ? null : result.node.get("result");
      // The generated result union accepts a JSON object or a JSON string node.
      JsonNode payload = value != null && value.isObject() ? value : result.content == null ? JSON.getNodeFactory().nullNode() : JSON.getNodeFactory().textNode(result.content);
      step.setResult(new OneOfResult(payload));
      return emit(element);
    }

    @Override
    public OneOfStepsElement includedFile(ToolResult result) {
      return appendText(Role.User, SessionRenderer.toolResult(result));
    }

    @Override
    public OneOfStepsElement reasoning(Role role, List<String> texts, String meta) {
      if (meta != null && !meta.isBlank())
        try {
          JsonNode node = JSON.readTree(meta);
          if (node != null && node.isObject()) {
            OneOfStepsElement element = new OneOfStepsElement(node);
            ThoughtStep thought = element.getThoughtStep();
            if (thought.getType() == xy.ai.conscious.connector.openapi.gemini.lists.TypeEnum.THOUGHT && thought.getSignature() != null)
              return emit(element);
          }
        } catch (java.io.IOException | IllegalArgumentException ignored) {
          // Opaque reasoning from other providers is not a replayable Gemini thought.
        }
      return appendText(role, SessionRenderer.reasoning(texts, "{}"));
    }
  }

  private static void setModel(CreateModelInteractionParams request, String model) {
    try {
      request.setModel(ModelEnum.fromValue(model));
    } catch (IllegalArgumentException unknownModel) {
      // The Workbench discovers model IDs dynamically; the generated enum is a snapshot.
      ((ObjectNode) request.node()).put("model", model);
    }
  }

  private void appendTools(CreateModelInteractionParams request, List<String> tools) {
    if (tools == null || tools.isEmpty())
      return;
    if (!mcpc.isMCPCAvailable())
      throw new IllegalStateException("MCPC not reachable for tools");
    BodyToolsList declarations = new BodyToolsList();
    for (String toolName : tools) {
      JsonNode tool = mcpClient.findTool(toolName);
      if (tool == null)
        continue;
      OneOfToolsElement declaration = new OneOfToolsElement(JSON.createObjectNode());
      Function function = declaration.getFunction();
      function.setType(ToolsElementTypeEnum.FUNCTION);
      function.setName(tool.path("name").asText(toolName));
      function.setDescription(tool.path("description").asText(""));
      JsonNode schema = tool.path("inputSchema");
      if (schema.isObject())
        function.setParameters(schema);
      declarations.add(declaration);
    }
    if (declarations.size() > 0)
      request.setTools(declarations);
  }

  private static ThinkingLevelEnum thinkingLevel(FrozenConfig config) {
    if (config.reasoning == null)
      return null;
    return switch(config.reasoning) {
      case minimal ->
        ThinkingLevelEnum.MINIMAL;
      case low ->
        ThinkingLevelEnum.LOW;
      case medium ->
        ThinkingLevelEnum.MEDIUM;
      case high ->
        ThinkingLevelEnum.HIGH;
      case xhigh ->
        ThinkingLevelEnum.XHIGH;
      case Disabled ->
        {
          var allowed = config.model.cap.getReasonings();
          if (allowed.length == 0 || (allowed.length == 1 && allowed[0] == Reasoning.Disabled))
            // Non-thinking model: there is no reasoning setting to send.
            yield null;
          throw new IllegalArgumentException("Gemini cannot disable reasoning on this model with a thinking level");
        }
      default ->
        throw new IllegalArgumentException("Unsupported Gemini reasoning: " + config.reasoning + "; configure a thinking level, not a token budget or an alias");
    };
  }

  V1Client client(String apiKey) {
    return new V1ClientImpl(BASE_URL) {

      @Override
      protected void customizeRequest(java.net.http.HttpRequest.Builder builder) {
        builder.header("x-goog-api-key", apiKey);
      }
    };
  }

  @Override
  public GeminiResponse executeRequest(GeminiRequest req, IProgress mon) {
    var response = client(req.getPrompt().config.keys).CreateInteraction(req.body);
    var ok = response.getCode200();
    Interaction interaction = ok == null ? null : ok.getJson();
    if (interaction == null)
      throw new IllegalStateException("Gemini CreateInteraction returned HTTP " + response.statusCode());
    return new GeminiResponse(req.getID(), interaction, req.checksumPrefix);
  }

  @Override
  public AIAnswer convertResponse(GeminiResponse response, IProgress mon) {
    IProgress sub = mon.setTask("Convert Gemini interaction", 1);
    Interaction interaction = response.interaction;
    SessionAnswerBuilder answer = new SessionAnswerBuilder();
    var steps = interaction.getSteps();
    if (steps != null)
      for (int i = 0; i < steps.size(); i++) {
        var step = steps.get(i);
        // The generated oneOf predicates overlap, so use the wire discriminator
        // to select the typed accessor.
        switch(step.node().path("type").asText()) {
          case "model_output" ->
            {
              var content = step.getModelOutputStep();
              if (content != null && content.getContent() != null) {
                var parts = content.getContent();
                for (int p = 0; p < parts.size(); p++) {
                  var part = parts.get(p);
                  if (part != null && part.isTextContent())
                    answer.text(part.getTextContent().getText());
                }
              }
            }
          case "function_call" ->
            {
              var call = step.getFunctionCallStep();
              if (call != null)
                answer.toolCall(call.getId(), call.getName(), call.getArguments());
            }
          case "thought" ->
            {
              var thought = step.getThoughtStep();
              if (thought != null)
                renderThought(answer, thought);
            }
          default ->
            {
            }
        }
      }
    AIAnswer res = new AIAnswer(response.requestId);
    copyAnswer(res, answer);
    var usage = interaction.getUsage();
    if (usage != null) {
      res.stats.inputToken = count(usage.getTotalInputTokens());
      res.stats.outputToken = count(usage.getTotalOutputTokens());
      res.stats.reasoningToken = count(usage.getTotalThoughtTokens());
      res.stats.cacheRead = count(usage.getTotalCachedTokens());
      res.stats.totalToken = count(usage.getTotalTokens());
    }
    fillResultStatus(response, res);
    sub.worked();
    return res;
  }

  private void fillResultStatus(GeminiResponse response, AIAnswer answer) {
    try {
      var status = response.interaction.getStatus();
      answer.status.status = status == null ? null : status.rawValue();
    } catch (IllegalArgumentException unknownStatus) {
      // Preserve statuses added after the client was generated.
      answer.status.status = response.interaction.node().path("status").asText(null);
    }
    String gnid = response.interaction.getId();
    if (gnid == null || !gnid.matches("[^,\\s]+"))
      return;
    answer.status.gnid = gnid;
    if (response.checksumPrefix != null) {
      SessionConversion conversion = new SessionConversion();
      List<OneOfStepsElement> steps = sessionProcessor.process(List.of(answer.answer), true, conversion);
      answer.status.hash = GeminiHistory.resultChecksum(response.checksumPrefix, gnid, steps);
    }
  }

  private static void renderThought(SessionAnswerBuilder answer, ThoughtStep thought) {
    ThoughtStep meta = new OneOfStepsElement(thought.node().deepCopy()).getThoughtStep();
    List<String> texts = new ArrayList<>();
    InputList summary = meta.getSummary();
    if (summary != null)
      for (int i = 0; i < summary.size(); i++) {
        OneOfInput part = summary.get(i);
        if (part != null && part.isTextContent()) {
          TextContent text = part.getTextContent();
          String value = text.getText();
          if (value != null) {
            text.setText(SessionRenderer.reasoningPlaceholder(texts.size()));
            texts.add(value);
          }
        }
      }
    if (!texts.isEmpty() || thought.getSignature() != null)
      answer.reasoning(texts, meta.toString());
  }

  static long count(Long count) {
    return count == null ? 0 : count;
  }

  static void copyAnswer(AIAnswer result, SessionAnswerBuilder answer) {
    result.answer = answer.toString();
    result.messages.addAll(answer.messages());
  }
}
