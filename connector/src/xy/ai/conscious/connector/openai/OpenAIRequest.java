package xy.ai.conscious.connector.openai;

import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.AllOfBody;
import xy.ai.conscious.model.AbstractModelRequest;

public class OpenAIRequest extends AbstractModelRequest {
	public AllOfBody request;
	private final String id;

	public OpenAIRequest(AllOfBody request, String id) {
		this.request = request;
		this.id = id;
	}

	@Override
	public String getID() {
		return id;
	}
}
