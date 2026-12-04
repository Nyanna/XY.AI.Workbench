https://learn.chatgpt.com/docs/app-server

CC Sessions werden zu AI Sessions, Zeigt danna auch DeepSeek an
Thread status vom appserver, cancel und abort wird vom connector implementiert
ebenso mirror file
https://developers.openai.com/siwc/token-sharing-open-source?utm_source=chatgpt.com

- analog deepseek connector, openai hat erweiterte Features
- Klassennamen sind fast identisch
Unterstützt weitere parameter wie parallel_tool_calls, store, stream_options, context_management, ResponseProperties, ModelResponseProperties, reasoning settings, verbosity, reasoning effort

- What sampling temperature to use, between 0 and 2. Higher values like 0.8 will make the output more random, while lower values like 0.2 will make it more focused and deterministic. We generally recommend altering this or top_p but not both.
- An alternative to sampling with temperature, called nucleus sampling, where the model considers the results of the tokens with top_p probability mass. So 0.1 means only the tokens comprising the top 10% probability mass are considered.

We generally recommend altering this or temperature but not both.

auch batch umstellen