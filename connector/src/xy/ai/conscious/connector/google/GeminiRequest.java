package xy.ai.conscious.connector.google;

import xy.ai.conscious.connector.openapi.gemini.request.v1.interactions.post.json.OneOfBody;
import xy.ai.conscious.model.AbstractModelRequest;

public class GeminiRequest extends AbstractModelRequest {
  final OneOfBody body;
  final String checksumPrefix;
  private final String id;

  GeminiRequest(String id, OneOfBody body, String checksumPrefix) {
    this.id = id;
    this.body = body;
    this.checksumPrefix = checksumPrefix;
  }

  @Override
  public String getID() {
    return id;
  }
}
