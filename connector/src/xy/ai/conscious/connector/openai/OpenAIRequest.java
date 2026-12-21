package xy.ai.conscious.connector.openai;

import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.AllOfBody;
import xy.ai.conscious.model.AbstractModelRequest;

public class OpenAIRequest extends AbstractModelRequest {
  public AllOfBody request;
  private final String id;
  final String cacheKey;

  public OpenAIRequest(AllOfBody request, String id) {
    this(request, id, null);
  }

  OpenAIRequest(AllOfBody request, String id, String cacheKey) {
    this.request = request;
    this.id = id;
    this.cacheKey = cacheKey;
  }

  @Override
  public String getID() {
    return id;
  }
}
