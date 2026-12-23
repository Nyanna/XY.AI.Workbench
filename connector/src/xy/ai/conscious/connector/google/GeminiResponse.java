package xy.ai.conscious.connector.google;

import xy.ai.conscious.connector.openapi.gemini.components.Interaction;
import xy.ai.conscious.model.IModelResponse;

public class GeminiResponse implements IModelResponse {
  final String requestId;
  final Interaction interaction;
  final String checksumPrefix;

  GeminiResponse(String requestId, Interaction interaction, String checksumPrefix) {
    this.requestId = requestId;
    this.interaction = interaction;
    this.checksumPrefix = checksumPrefix;
  }
}
