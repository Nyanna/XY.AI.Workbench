package xy.ai.conscious.connector.openai;

import xy.ai.conscious.connector.openapi.openai.responses.Responses;
import xy.ai.conscious.model.IModelResponse;

public class OpenAIResponse implements IModelResponse {
	public Responses response;
	public final String id;

	public OpenAIResponse(Responses response, String id) {
		this.response = response;
		this.id = id;
	}
}
