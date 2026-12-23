package xy.ai.conscious.connector.google;

import static xy.ai.conscious.connector.google.GeminiConnector.JSON;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;

import xy.ai.conscious.connector.openapi.gemini.lists.BodyToolsList;
import xy.ai.conscious.connector.openapi.gemini.lists.FunctionCallStep;
import xy.ai.conscious.connector.openapi.gemini.lists.FunctionResultStep;
import xy.ai.conscious.connector.openapi.gemini.lists.InputList;
import xy.ai.conscious.connector.openapi.gemini.lists.StepsList;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Candidate;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Content;
import xy.ai.conscious.connector.openapi.gemini_batch.components.ContentsList;
import xy.ai.conscious.connector.openapi.gemini_batch.components.FunctionCall;
import xy.ai.conscious.connector.openapi.gemini_batch.components.FunctionDeclaration;
import xy.ai.conscious.connector.openapi.gemini_batch.components.FunctionDeclarationsList;
import xy.ai.conscious.connector.openapi.gemini_batch.components.FunctionResponse;
import xy.ai.conscious.connector.openapi.gemini_batch.components.GenerateContentRequest;
import xy.ai.conscious.connector.openapi.gemini_batch.components.GenerateContentResponse;
import xy.ai.conscious.connector.openapi.gemini_batch.components.GenerationConfig;
import xy.ai.conscious.connector.openapi.gemini_batch.components.InlinedRequest;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Part;
import xy.ai.conscious.connector.openapi.gemini_batch.components.PartsList;
import xy.ai.conscious.connector.openapi.gemini_batch.components.ThinkingConfig;
import xy.ai.conscious.connector.openapi.gemini_batch.components.ThinkingLevelEnum;
import xy.ai.conscious.connector.openapi.gemini_batch.components.Tool;
import xy.ai.conscious.connector.openapi.gemini_batch.components.ToolsList;
import xy.ai.conscious.harness.SessionAnswerBuilder;
import xy.ai.conscious.model.AIAnswer;

/** Explicit wire-schema conversion. The queue retains only the interaction representation. */
class GeminiBatchMapping {
  static InlinedRequest inline(GeminiRequest source) {
    var interaction = source.body.getCreateModelInteractionParams();
    GenerateContentRequest batch = new GenerateContentRequest();
    var input = interaction.getInput();
    batch.setContents(contents(input == null ? null : input.getStepsList()));

    String instruction = interaction.getSystemInstruction();
    if (instruction != null) {
      Content system = new Content();
      system.setParts(singlePart(textPart(instruction)));
      batch.setSystemInstruction(system);
    }
    if (interaction.getTools() != null)
      batch.setTools(tools(interaction.getTools()));

    var settings = source.getPrompt().config;
    GenerationConfig generation = new GenerationConfig();
    generation.setCandidateCount(1L);
    generation.setSeed(Long.parseLong(source.getID()));
    if (settings.temperature != null)
      generation.setTemperature(settings.temperature);
    if (settings.topP != null)
      generation.setTopP(settings.topP);
    var original = interaction.getGenerationConfig();
    if (original != null) {
      if (original.getMaxOutputTokens() != null)
        generation.setMaxOutputTokens(original.getMaxOutputTokens());
      var level = original.getThinkingLevel();
      if (level != null) {
        ThinkingConfig thinking = new ThinkingConfig();
        thinking.setThinkingLevel(ThinkingLevelEnum.valueOf(level.name()));
        generation.setThinkingConfig(thinking);
      }
    }
    batch.setGenerationConfig(generation);

    InlinedRequest inline = new InlinedRequest();
    inline.setRequest(batch);
    // The generated metadata field is an open JSON object.
    inline.setMetadata(JSON.createObjectNode().put("key", source.getID()));
    return inline;
  }

  private static ContentsList contents(StepsList steps) {
    ContentsList contents = new ContentsList();
    if (steps == null)
      return contents;
    for (int i = 0; i < steps.size(); i++) {
      var step = steps.get(i);
      // The generated branch predicates overlap; the discriminator selects the getter.
      String type = step.node().path("type").asText();
      switch (type) {
        case "user_input" -> append(contents, "user", textParts(step.getUserInputStep().getContent()));
        case "model_output" -> append(contents, "model", textParts(step.getModelOutputStep().getContent()));
        case "function_call" -> append(contents, "model", singlePart(callPart(step.getFunctionCallStep())));
        case "function_result" -> append(contents, "user", singlePart(resultPart(step.getFunctionResultStep())));
        // Interactions thought signatures are not reused as Batch Part signatures.
        case "thought" -> append(contents, "model", textParts(step.getThoughtStep().getSummary()));
        default -> throw new IllegalArgumentException("Unsupported Gemini step for Batch: " + type);
      }
    }
    return contents;
  }

  private static PartsList textParts(InputList source) {
    PartsList parts = new PartsList();
    if (source != null)
      for (int i = 0; i < source.size(); i++) {
        var part = source.get(i);
        if (part != null && part.isTextContent()) {
          String text = part.getTextContent().getText();
          if (text != null)
            parts.add(textPart(text));
        }
      }
    return parts;
  }

  private static Part textPart(String text) {
    Part part = new Part();
    part.setText(text);
    return part;
  }

  private static Part callPart(FunctionCallStep source) {
    FunctionCall call = new FunctionCall();
    if (source.getId() != null)
      call.setId(source.getId());
    if (source.getName() != null)
      call.setName(source.getName());
    if (source.getArguments() != null)
      call.setArgs(source.getArguments());
    Part part = new Part();
    part.setFunctionCall(call);
    return part;
  }

  private static Part resultPart(FunctionResultStep source) {
    FunctionResponse result = new FunctionResponse();
    if (source.getCallId() != null)
      result.setId(source.getCallId());
    if (source.getName() != null)
      result.setName(source.getName());
    var value = source.getResult();
    if (value != null && value.isParametersAnyDict()) {
      result.setResponse(value.getParametersAnyDict());
    } else if (value != null || source.node().has("result")) {
      // Batch requires an object, even for an Interactions string, list or explicit null.
      result.setResponse(JSON.createObjectNode().set("result", value == null ? null : value.node()));
    }
    Part part = new Part();
    part.setFunctionResponse(result);
    return part;
  }

  private static PartsList singlePart(Part part) {
    PartsList parts = new PartsList();
    parts.add(part);
    return parts;
  }

  private static void append(ContentsList contents, String role, PartsList parts) {
    if (parts.size() > 0) {
      Content content = new Content();
      content.setRole(role);
      content.setParts(parts);
      contents.add(content);
    }
  }

  private static ToolsList tools(BodyToolsList source) {
    FunctionDeclarationsList functions = new FunctionDeclarationsList();
    for (int i = 0; i < source.size(); i++) {
      var function = source.get(i).getFunction();
      FunctionDeclaration declaration = new FunctionDeclaration();
      if (function.getName() != null)
        declaration.setName(function.getName());
      if (function.getDescription() != null)
        declaration.setDescription(function.getDescription());
      JsonNode schema = function.getParameters();
      // parametersJsonSchema is not generated. Do not restrict the MCP schema
      // to the different, typed parameters field.
      if (schema != null && !schema.isNull())
        ((ObjectNode) declaration.node()).set("parametersJsonSchema", schema);
      functions.add(declaration);
    }
    Tool tool = new Tool();
    tool.setFunctionDeclarations(functions);
    ToolsList tools = new ToolsList();
    tools.add(tool);
    return tools;
  }

  static AIAnswer answer(String id, GenerateContentResponse response) {
    AIAnswer result = new AIAnswer(id);
    SessionAnswerBuilder builder = new SessionAnswerBuilder();
    var candidates = response.getCandidates();
    Candidate candidate = candidates != null && candidates.size() > 0 ? candidates.get(0) : null;
    if (candidate != null) {
      Content content = candidate.getContent();
      PartsList parts = content == null ? null : content.getParts();
      if (parts != null)
        for (int i = 0; i < parts.size(); i++) {
          Part part = parts.get(i);
          var call = part.getFunctionCall();
          if (call != null)
            builder.toolCall(call.getId() == null ? "" : call.getId(), call.getName() == null ? "unknown" : call.getName(), call.getArgs());
          else if (!Boolean.TRUE.equals(part.getThought()))
            builder.text(part.getText());
        }
    }
    GeminiConnector.copyAnswer(result, builder);
    // This Batch schema does not expose a usageMetadata getter.
    JsonNode usage = response.node().path("usageMetadata");
    result.stats.inputToken = usage.path("promptTokenCount").asLong();
    result.stats.outputToken = usage.path("candidatesTokenCount").asLong();
    result.stats.reasoningToken = usage.path("thoughtsTokenCount").asLong();
    result.stats.totalToken = usage.path("totalTokenCount").asLong();
    String finish = finishReason(candidate);
    if (finish != null && !finish.isEmpty() && !"STOP".equals(finish))
      result.answer += "\nGemini Batch finish reason: " + finish;
    return result;
  }

  private static String finishReason(Candidate candidate) {
    if (candidate == null)
      return null;
    try {
      var reason = candidate.getFinishReason();
      return reason == null ? null : reason.rawValue();
    } catch (IllegalArgumentException unknownReason) {
      return candidate.node().path("finishReason").asText(null);
    }
  }
}
