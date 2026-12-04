Der OpenAI Connector soll neu und zusätzlich Keys der Form "oaiapp_*" (Beispiel: "oaiapp_FRG7mtNucNyF8yJnyfaTyYrrn") (Client-ID) unterstützen.
Wird ein solcher Key angegeben, so muss der Connector den Bearer Token auflösen.

- Der Key zeigt auf eine Schlüsseldatei unterhalb des Home Verzeichnisses in `.xy.ai.workbench`
- Ist der Key abgelaufen wird mit einem Fehler abgebrochen
- Der Key soll in einem Cache mit Timestamp und AT gehalten werden so das nicht bei jedem Prompt erneut der Bearer aufgelöst werden muss. Lazy Eviction wenn der last access >1h.

Connector: `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java`
Key Pattern: `/home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java`
OAuth Datei: `~/.xy.ai.workbench/openai_oauth_oaiapp_FRG7mtNucNyF8yJnyfaTyYrrn_tpAht2gysUDioua0mCGfQZJvKAqk8TVyHwEAelnVlR2tQzp1GWF2eX.json` (Nicht direkt lesen, enthält Secrets)

Inhalt der OAuth Datei. 
```json
{
  "email": "xyankruse@gmail.com",
  "issuer": "https://auth.openai.com",
  "subject": "tpAht2gysUDioua0mCGfQZJvKAqk8TVyHwEAelnVlR2tQzp1GWF2eX",
  "client_id": "oaiapp_FRG7mtNucNyF8yJnyfaTyYrrn",
  "ext_agent_host_id": "urn:uuid:100c7cf6-0954-4fd5-b63a-80a2bf255480",
  "id_token": "***",
  "access_token": "***",
  "refresh_token": "***",
  "token_type": "Bearer",
  "expires_in": 3600,
  "scopes": [
    "chatgpt.tokens.use.direct",
    "email",
    "offline_access",
    "openid",
    "profile",
    "resource.invoke"
  ],
  "plan_usage_enabled": true,
  "saved_at": "2026-12-03T22:55:33+00:00"
}
```
SystemInit:  id=e8d7ffac-f152-48b0-87b5-bcbddae07f56, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 3191-1-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
  - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
  reason: Connector und Model Key Pattern ansehen
```
/answer 3191-1-0 allow
Control Request:
```yaml
id: 3191-2-1
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        nodes:
        - id: eGlGFj|2RR7i9
          excert: import java.net.http.HttpRequest;
        - id: 6TmAcg|Pm7asw
          excert: import xy.ai.conscious.connector.openapi.openai.components.InputElementContentL…
        - id: nE7z18|A0njjR
          excert: import xy.ai.conscious.connector.openapi.openai.operators.AnyOfEffort;
        - id: wmvHLq|dbGbdl
          excert: import xy.ai.conscious.connector.openapi.openai.request.responses.post.json.One…
        - id: D7Wg2M|OpWe4e
          excert: import xy.ai.conscious.harness.FrozenConfig;
        - id: OpenAIConnector
          excert: "public class OpenAIConnector implements IAIConnector<OpenAIRequest, OpenAIRespo…"
          children:
          - id: OpenAIConnector.OoO9RZ|iRmblj
            excert: static final String BASE_URL = "https://api.openai.com/v1";
          - id: OpenAIConnector.OpenAIConnector
            excert: "public OpenAIConnector(MCPClient mcpClient, SessionProcessor<ObjectNode> sessio…"
          - id: OpenAIConnector.getSupportedKeyPattern
            excert: public KeyPattern getSupportedKeyPattern()
          - id: OpenAIConnector.createRequest
            excert: "public OpenAIRequest createRequest(Prompt prompt, IProgress mon)"
          - id: OpenAIConnector.appendTools
            excert: "private void appendTools(AllOfBody requestBody, List<String> tools)"
          - id: OpenAIConnector.SessionRequestCallbacks
            excert: private final class SessionRequestCallbacks implements SessionCallbacks<ObjectN…
            children:
            - id: OpenAIConnector.SessionRequestCallbacks.GY6cjL|eoigWx
              excert: private String lastCallId;
            - id: OpenAIConnector.SessionRequestCallbacks.message
              excert: "public ObjectNode message(Role role, String text)"
            - id: OpenAIConnector.SessionRequestCallbacks.toolCall
              excert: public ObjectNode toolCall(ToolCall call)
            - id: OpenAIConnector.SessionRequestCallbacks.toolResult
              excert: public ObjectNode toolResult(ToolResult result)
            - id: OpenAIConnector.SessionRequestCallbacks.reasoning
              excert: "public ObjectNode reasoning(Role role, List<String> texts, String meta)"
          - id: OpenAIConnector.toEffort
            excert: private EffortEnum toEffort(Reasoning reasoning)
          - id: OpenAIConnector.executeRequest
            excert: "public OpenAIResponse executeRequest(OpenAIRequest req, IProgress mon)"
          - id: OpenAIConnector.convertResponse
            excert: "public AIAnswer convertResponse(OpenAIResponse response, IProgress mon)"
          - id: OpenAIConnector.extractTexts
            excert: "private static void extractTexts(JsonNode array, List<String> texts)"
            docstring: "Moves the texts of the given array elements into {@code texts}, leaving placeho…"
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
        nodes:
        - id: HBOdGy|jhfM1U
          excert: import java.util.Objects;
        - id: Model
          excert: "public class Model {"
          children:
          - id: Model.POnqvV|mXa3RJ
            excert: public final String apiName;
          - id: Model.Model
            excert: "public Model(String apiName, String displayName, Capabilities cap)"
          - id: Model.Model_2
            excert: "public Model(String apiName, Capabilities cap)"
          - id: Model.toString
            excert: public String toString()
          - id: Model.matches
            excert: "public boolean matches(KeyPattern provider, String displayName)"
          - id: Model.KeyPattern
            excert: "public static enum KeyPattern {"
            children:
            - id: Model.KeyPattern.s6rIgg|EdEm71
              excert: "OpenAI(\"^sk-proj-.*$\"), Gemini(\"^[a-zA-Z0-9]{39}$\"), Claude(\"^sk-ant-(api|oat).…"
            - id: Model.KeyPattern.Bqnit0|2j2jUt
              excert: public final Pattern pattern;
            - id: Model.KeyPattern.KeyPattern
              excert: private KeyPattern(String pattern)
            - id: Model.KeyPattern.matches
              excert: public boolean matches(String key)
          - id: Model.MWJtgT|UiAmaW
            excert: "public static final Model NONE = new Model(\"none\", new Capabilities()//"
          - id: Model.zlmvFF|ErtsJF
            excert: "public static final Model CC_OPUS = new Model(\"opus\", \"CC Opus\", new Capabiliti…"
          - id: Model.CrfdyV|DJFmBU
            excert: "public static final Model CC_MCPC_OPUS = new Model(\"opus\", \"CC Opus (mcpc)\", ne…"
          - id: Model.defaultsFor
            excert: "public static Model[] defaultsFor(KeyPattern provider)"
            docstring: "Default (static) catalog of models for a given provider, used by the"
```
/answer 3191-2-1 allow
Control Request:
```yaml
id: 3191-3-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    ids:
    - OpenAIConnector.OoO9RZ|iRmblj
    - OpenAIConnector.OpenAIConnector
    - OpenAIConnector.getSupportedKeyPattern
    - OpenAIConnector.executeRequest
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
    ids:
    - Model.KeyPattern
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    node_type: import
  reason: Relevante Knoten lesen
```
/answer 3191-3-0 allow
Control Request:
```yaml
id: 3191-4-3
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        nodes:
        - id: eGlGFj|2RR7i9
          type: ImportGroup
          code: |
            import java.net.http.HttpRequest;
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
            import xy.ai.conscious.connector.openapi.openai.BatchesResponsesClientImpl;
            import xy.ai.conscious.connector.openapi.openai.components.AnyOfModel;
            import xy.ai.conscious.connector.openapi.openai.components.FunctionTool;
            import xy.ai.conscious.connector.openapi.openai.components.FunctionToolCall;
        - id: 6TmAcg|Pm7asw
          type: ImportGroup
          code: |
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
        - id: nE7z18|A0njjR
          type: ImportGroup
          code: |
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
        - id: wmvHLq|dbGbdl
          type: ImportGroup
          code: |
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
        - id: D7Wg2M|OpWe4e
          type: ImportGroup
          code: |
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
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        nodes:
        - id: OpenAIConnector.OoO9RZ|iRmblj
          type: StatementGroup
          code: |2
              static final String BASE_URL = "https://api.openai.com/v1";
              private final MCPClient mcpClient;
              private final ObjectMapper mapper = new ObjectMapper();
              private final SessionProcessor<ObjectNode> sessionProcessor;
        - id: OpenAIConnector.OpenAIConnector
          type: ConstructorDeclaration
          code: |2
              public OpenAIConnector(MCPClient mcpClient, SessionProcessor<ObjectNode> sessionProcessor) {
                this.mcpClient = mcpClient;
                this.sessionProcessor = sessionProcessor;
              }
        - id: OpenAIConnector.getSupportedKeyPattern
          type: MethodDeclaration
          code: |2
              @Override
              public KeyPattern getSupportedKeyPattern() {
                return KeyPattern.OpenAI;
              }
        - id: OpenAIConnector.executeRequest
          type: MethodDeclaration
          code: |2
              @Override
              public OpenAIResponse executeRequest(OpenAIRequest req, IProgress mon) {
                var client = new BatchesResponsesClientImpl(BASE_URL) {

                  @Override
                  protected void customizeRequest(HttpRequest.Builder builder) {
                    builder.header("Authorization", "Bearer " + req.getPrompt().config.keys);
                  }
                };
                Responses resp = client.createResponse(req.request);
                return new OpenAIResponse(resp, req.getID());
              }
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
        nodes:
        - id: Model.KeyPattern
          type: EnumDeclaration
          excert: "public static enum KeyPattern {"
          children:
          - id: Model.KeyPattern.s6rIgg|EdEm71
            type: StatementGroup
            code: "\t\tOpenAI(\"^sk-proj-.*$\"), Gemini(\"^[a-zA-Z0-9]{39}$\"), Claude(\"^sk-ant-(api|oat).*$\"), Deepseek(\"^sk-[a-z0-9]{32}$\"),\n\t\tNone(\"^none$\"), ClaudeCode(\"^(work|personal)$\"), Misc(\"^.*$\");\n"
          - id: Model.KeyPattern.Bqnit0|2j2jUt
            type: StatementGroup
            code: "\t\tpublic final Pattern pattern;\n"
          - id: Model.KeyPattern.KeyPattern
            type: ConstructorDeclaration
            code: "\t\tprivate KeyPattern(String pattern) {\n\t\t\tthis.pattern = Pattern.compile(pattern);\n\t\t}\n"
          - id: Model.KeyPattern.matches
            type: MethodDeclaration
            code: "\t\tpublic boolean matches(String key) {\n\t\t\treturn pattern.matcher(key).matches();\n\t\t}\n"
```
/answer 3191-4-3 allow
ReasoningToken: 150
Control Request:
```yaml
id: 3191-5-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: KeyPattern\.OpenAI|\.xy\.ai\.workbench|user\.home
    file_include_mask:
    - '*.java'
    dir_exclude_mask:
    - build
    - target
    - bin
    - .git
    limit: 30
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai
    pattern: config\.keys|Bearer
    file_include_mask:
    - '*.java'
  reason: Weitere Nutzungen von OpenAI Keys und Muster für Home-Verzeichnis/Fehler finden
```
/answer 3191-5-0 allow
Control Request:
```yaml
id: 3191-6-5
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
        matches:
        - path: connector/src/xy/ai/conscious/connector/claudecode/CCSessionParameters.java
          matches:
          - private static final String SCRIPT = System.getProperty("user.home")
          - "pb.environment().put(\"CLAUDE_CONFIG_DIR\", System.getProperty(\"user.home\") + \"/.claude-\" + cliProfile);"
        - path: connector/src/xy/ai/conscious/connector/openai/OpenAIBatchConnector.java
          matches:
          - if (KeyPattern.OpenAI.matches(k))
        - path: connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
          matches:
          - return KeyPattern.OpenAI;
        - path: connector/src/xy/ai/conscious/model/resolver/ModelResolverRegistry.java
          matches:
          - "resolvers.put(KeyPattern.OpenAI, new OpenAIModelResolver(cache, catalog));"
        - path: connector/src/xy/ai/conscious/model/resolver/OpenAIModelResolver.java
          matches:
          - return Arrays.asList(Model.defaultsFor(KeyPattern.OpenAI));
          - "for (Model dflt : Model.defaultsFor(KeyPattern.OpenAI))"
          - "return catalog.toCapabilities(KeyPattern.OpenAI, node);"
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai
        matches:
        - path: OpenAIBatchConnector.java
          matches:
          - "builder.header(\"Authorization\", \"Bearer \" + requireKey());"
          - "HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + \"/files\")).header(\"Authorization\", \"Bearer \" + requireKey()).header(\"Content-Type\", \"multipart/form-data; boundary=\" + boundary).POST(HttpRequest.BodyPublishers.ofByteArray(bos.toByteArray())).build();"
          - "HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + \"/files/\" + URLEncoder.encode(fileId, StandardCharsets.UTF_8) + \"/content\")).header(\"Authorization\", \"Bearer \" + requireKey()).GET().build();"
        - path: OpenAIConnector.java
          matches:
          - "builder.header(\"Authorization\", \"Bearer \" + req.getPrompt().config.keys);"
```
/answer 3191-6-5 allow
ReasoningToken: 67
Control Request:
```yaml
id: 3191-7-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBatchConnector.java
    regexp: requireKey|KeyPattern\.OpenAI
  reason: Batch-Connector Key-Handling prüfen
```
/answer 3191-7-0 allow
Control Request:
```yaml
id: 3191-8-7
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBatchConnector.java
        nodes:
        - id: OpenAIBatchConnector.DV5eC9|i9lKxy
          code: |2
              private final ObjectMapper mapper = new ObjectMapper();
              private final HttpClient http = HttpClient.newHttpClient();
              private volatile String apiKey;
              private final BatchesResponsesClientImpl client = new BatchesResponsesClientImpl(OpenAIConnector.BASE_URL, http) {

                @Override
                protected void customizeRequest(HttpRequest.Builder builder) {
                  builder.header("Authorization", "Bearer " + requireKey());
                }
              };
              private OpenAIConnector connector;
        - id: OpenAIBatchConnector.OpenAIBatchConnector
          code: |2
              public OpenAIBatchConnector(ConfigManager cfg, OpenAIConnector connector) {
                this.connector = connector;
                cfg.addKeyObs(k -> {
                  if (KeyPattern.OpenAI.matches(k))
                    this.apiKey = k;
                }, true);
              }
        - id: OpenAIBatchConnector.requireKey
          code: |2
              private String requireKey() {
                String key = apiKey;
                if (key == null)
                  throw new IllegalStateException("No OpenAI key configured");
                return key;
              }
        - id: OpenAIBatchConnector.uploadBatchFile
          code: |2
              private String uploadBatchFile(String content) {
                String boundary = "----xy" + UUID.randomUUID();
                ByteArrayOutputStream bos = new ByteArrayOutputStream();
                String head = "--" + boundary + "\r\nContent-Disposition: form-data; name=\"purpose\"\r\n\r\nbatch\r\n" + "--" + boundary + "\r\nContent-Disposition: form-data; name=\"file\"; filename=\"batch.jsonl\"\r\nContent-Type: application/jsonl\r\n\r\n";
                bos.writeBytes(head.getBytes(StandardCharsets.UTF_8));
                bos.writeBytes(content.getBytes(StandardCharsets.UTF_8));
                bos.writeBytes(("\r\n--" + boundary + "--\r\n").getBytes(StandardCharsets.UTF_8));
                HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + "/files")).header("Authorization", "Bearer " + requireKey()).header("Content-Type", "multipart/form-data; boundary=" + boundary).POST(HttpRequest.BodyPublishers.ofByteArray(bos.toByteArray())).build();
                HttpResponse<String> response = send(request);
                requireOk("uploadFile", Integer.toString(response.statusCode()), response.body());
                try {
                  return mapper.readTree(response.body()).path("id").asText();
                } catch (JsonProcessingException e) {
                  throw new IllegalStateException(e);
                }
              }
        - id: OpenAIBatchConnector.getFileAsString
          code: |2
              private String getFileAsString(String fileId) {
                HttpRequest request = HttpRequest.newBuilder().uri(URI.create(OpenAIConnector.BASE_URL + "/files/" + URLEncoder.encode(fileId, StandardCharsets.UTF_8) + "/content")).header("Authorization", "Bearer " + requireKey()).GET().build();
                HttpResponse<String> response = send(request);
                requireOk("fileContent", Integer.toString(response.statusCode()), response.body());
                return response.body();
              }
```
/answer 3191-8-7 allow
ReasoningToken: 703
Control Request:
```yaml
id: 3191-9-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBearerResolver.java
    source: |
      package xy.ai.conscious.connector.openai;

      import java.io.IOException;
      import java.nio.file.DirectoryStream;
      import java.nio.file.Files;
      import java.nio.file.Path;
      import java.nio.file.Paths;
      import java.time.Duration;
      import java.time.Instant;
      import java.time.OffsetDateTime;
      import java.util.Comparator;
      import java.util.Map;
      import java.util.concurrent.ConcurrentHashMap;
      import java.util.regex.Pattern;
      import com.fasterxml.jackson.databind.JsonNode;
      import com.fasterxml.jackson.databind.ObjectMapper;

      /**
       * Resolves the bearer token for a configured key. Plain API keys are returned
       * unchanged; client ids of the form {@code oaiapp_*} are resolved to the access
       * token stored in {@code ~/.xy.ai.workbench/openai_oauth_<clientId>_*.json}.
       */
      public final class OpenAIBearerResolver {

        static final Pattern CLIENT_ID = Pattern.compile("^oaiapp_[A-Za-z0-9]+$");
        static final Duration MAX_IDLE = Duration.ofHours(1);
        private static final String DIR = ".xy.ai.workbench";

        private record Entry(String accessToken, Instant expiresAt, Instant lastAccess) {
        }

        private final Map<String, Entry> cache = new ConcurrentHashMap<>();
        private final ObjectMapper mapper = new ObjectMapper();
        private final Path directory;

        public OpenAIBearerResolver() {
          this(Paths.get(System.getProperty("user.home"), DIR));
        }

        OpenAIBearerResolver(Path directory) {
          this.directory = directory;
        }

        public String resolve(String key) {
          if (key == null || !CLIENT_ID.matcher(key).matches())
            return key;
          Instant now = Instant.now();
          Entry cached = cache.get(key);
          if (cached != null && Duration.between(cached.lastAccess, now).compareTo(MAX_IDLE) > 0) {
            cache.remove(key, cached);
            cached = null;
          }
          if (cached == null || !now.isBefore(cached.expiresAt)) {
            cached = load(key);
            if (!now.isBefore(cached.expiresAt))
              throw new IllegalStateException("OpenAI OAuth token for " + key + " expired at " + cached.expiresAt);
          }
          Entry updated = new Entry(cached.accessToken, cached.expiresAt, now);
          cache.put(key, updated);
          return updated.accessToken;
        }

        private Entry load(String clientId) {
          Path file = findFile(clientId);
          try {
            JsonNode json = mapper.readTree(file.toFile());
            String token = json.path("access_token").asText("");
            if (token.isEmpty())
              throw new IllegalStateException("No access_token in " + file.getFileName());
            String savedAt = json.path("saved_at").asText("");
            if (savedAt.isEmpty() || !json.path("expires_in").canConvertToLong())
              throw new IllegalStateException("Missing saved_at/expires_in in " + file.getFileName());
            Instant expiresAt = OffsetDateTime.parse(savedAt).toInstant().plusSeconds(json.path("expires_in").asLong());
            return new Entry(token, expiresAt, Instant.now());
          } catch (IOException | java.time.format.DateTimeParseException e) {
            throw new IllegalStateException("Cannot read OpenAI OAuth file " + file.getFileName() + ": " + e.getMessage(), e);
          }
        }

        private Path findFile(String clientId) {
          try (DirectoryStream<Path> files = Files.newDirectoryStream(directory, "openai_oauth_" + clientId + "_*.json")) {
            return java.util.stream.StreamSupport.stream(files.spliterator(), false).max(Comparator.comparing(this::modified)).orElseThrow(() -> new IllegalStateException("No OpenAI OAuth file for " + clientId + " in " + directory));
          } catch (IOException e) {
            throw new IllegalStateException("Cannot access " + directory + ": " + e.getMessage(), e);
          }
        }

        private java.nio.file.attribute.FileTime modified(Path p) {
          try {
            return Files.getLastModifiedTime(p);
          } catch (IOException e) {
            return java.nio.file.attribute.FileTime.fromMillis(0);
          }
        }
      }
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
    id: Model.KeyPattern.s6rIgg|EdEm71
    old_text: OpenAI("^sk-proj-.*$")
    new_text: "OpenAI(\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\")"
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    id: OpenAIConnector.executeRequest
    old_text: '"Bearer " + req.getPrompt().config.keys);'
    new_text: '"Bearer " + resolveBearer(req.getPrompt().config.keys));'
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    id: OpenAIConnector.OoO9RZ|iRmblj
    old_text: |2
        private final ObjectMapper mapper = new ObjectMapper();
    new_text: |2
        private final ObjectMapper mapper = new ObjectMapper();
        private final OpenAIBearerResolver bearerResolver = new OpenAIBearerResolver();
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBatchConnector.java
    id: OpenAIBatchConnector.requireKey
    old_text: '    return key;'
    new_text: '    return connector.resolveBearer(key);'
  insert:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    id: OpenAIConnector.getSupportedKeyPattern
    position: after
    source: |2

        /** Resolves {@code oaiapp_*} client ids to a bearer token; other keys are returned unchanged. */
        public String resolveBearer(String key) {
          return bearerResolver.resolve(key);
        }
  reason: "Resolver-Klasse anlegen, KeyPattern erweitern, Connector und Batch-Connector auf Bearer-Auflösung umstellen"
```
/answer 3191-9-0 allow
Control Request:
```yaml
id: 3191-a-9
result:
  structuredContent:
    create:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBearerResolver.java
    insert:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        id: OpenAIConnector.getSupportedKeyPattern
        inserted: 1
        ids:
        - OpenAIConnector.resolveBearer
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        id: OpenAIConnector.executeRequest
        new_id: OpenAIConnector.executeRequest
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
        id: OpenAIConnector.OoO9RZ|iRmblj
        new_id: OpenAIConnector.OoO9RZ|jJgIqB
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBatchConnector.java
        id: OpenAIBatchConnector.requireKey
        new_id: OpenAIBatchConnector.requireKey
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
        id: Model.KeyPattern.s6rIgg|EdEm71
        error: "invalid member declarations: (line 1,col 31) Parse error. Found  \"\\\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\\\"\" <STRING_LITERAL>, expected one of  \")\" \"@\" \"_\" \"abstract\" \"assert\" \"boolean\" \"byte\" \"char\" \"default\" \"double\" \"enum\" \"exports\" \"final\" \"float\" \"int\" \"long\" \"module\" \"native\" \"non-sealed\" \"open\" \"opens\" \"permits\" \"private\" \"protected\" \"provides\" \"public\" \"record\" \"requires\" \"sealed\" \"short\" \"static\" \"strictfp\" \"synchronized\" \"to\" \"transient\" \"transitive\" \"uses\" \"volatile\" \"when\" \"with\" \"yield\" <IDENTIFIER>"
```
/answer 3191-a-9 allow
ReasoningToken: 42
Control Request:
```yaml
id: 3191-b-0
tool: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
    id: Model.KeyPattern.s6rIgg|EdEm71
    source: "\t\tOpenAI(\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\"), Gemini(\"^[a-zA-Z0-9]{39}$\"), Claude(\"^sk-ant-(api|oat).*$\"), Deepseek(\"^sk-[a-z0-9]{32}$\"),\n\t\tNone(\"^none$\"), ClaudeCode(\"^(work|personal)$\"), Misc(\"^.*$\");\n"
  reason: "KeyPattern.OpenAI um oaiapp_* erweitern (Edit zuvor an Parse-Fehler gescheitert, nun ganze Enum-Konstanten-Gruppe ersetzen)"
```
/answer 3191-b-0 allow
Control Request:
```yaml
id: 3191-c-b
result:
  structuredContent:
    replace:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
        id: Model.KeyPattern.s6rIgg|EdEm71
        error: "invalid member declarations: (line 1,col 31) Parse error. Found  \"\\\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\\\"\" <STRING_LITERAL>, expected one of  \")\" \"@\" \"_\" \"abstract\" \"assert\" \"boolean\" \"byte\" \"char\" \"default\" \"double\" \"enum\" \"exports\" \"final\" \"float\" \"int\" \"long\" \"module\" \"native\" \"non-sealed\" \"open\" \"opens\" \"permits\" \"private\" \"protected\" \"provides\" \"public\" \"record\" \"requires\" \"sealed\" \"short\" \"static\" \"strictfp\" \"synchronized\" \"to\" \"transient\" \"transitive\" \"uses\" \"volatile\" \"when\" \"with\" \"yield\" <IDENTIFIER>"
```
/answer 3191-c-b allow
ReasoningToken: 45
Control Request:
```yaml
id: 3191-d-0
tool: ast_edit
arguments:
  edit_marks:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
    id: Model.KeyPattern
    start_marker: OpenAI("^sk-proj-
    end_marker: "-.*$\"), Gemini("
    content: "OpenAI(\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\"), Gemini("
  reason: Enum-Konstante über den Enum-Knoten per Marker ändern
```
/answer 3191-d-0 allow
Control Request:
```yaml
id: 3191-e-d
result:
  structuredContent:
    edit_marks:
      errors:
      - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
        id: Model.KeyPattern
        error: End marker must start after start marker ends.
        reason: marker_order
```
/answer 3191-e-d allow
Control Request:
```yaml
id: 3191-f-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/Model.java
    id: Model.KeyPattern
    old_text: OpenAI("^sk-proj-.*$")
    new_text: "OpenAI(\"^(sk-proj-.*|oaiapp_[A-Za-z0-9]+)$\")"
  reason: Enum-Konstante per edit_block im Enum-Knoten ändern
```
/answer 3191-f-0 allow
ReasoningToken: 50
Control Request:
```yaml
id: 3191-10-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/resolver
    pattern: Bearer|Authorization|apiKey|key\)
    file_include_mask:
    - OpenAIModelResolver.java
    - '*Http*.java'
  reason: "Prüfen, ob der Model-Resolver den Key direkt als Bearer nutzt"
```
/answer 3191-10-0 allow
Control Request:
```yaml
id: 3191-11-10
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/resolver
        matches:
        - path: OpenAIModelResolver.java
          matches:
          - "public List<Model> resolve(String apiKey) {"
          - "String body = ModelHttpCache.get(\"openai-models-cache.json\", () -> fetch(apiKey), cache);"
          - "private String fetch(String apiKey) throws Exception {"
          - ".header(\"Authorization\", \"Bearer \" + apiKey).timeout(Duration.ofSeconds(20)).GET().build();"
```
/answer 3191-11-10 allow
ReasoningToken: 154
Control Request:
```yaml
id: 3191-12-0
tool: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIBearerResolver.java
    id: OpenAIBearerResolver.OpenAIBearerResolver
    old_text: "  public OpenAIBearerResolver() {"
    new_text: |2-
        private static final OpenAIBearerResolver SHARED = new OpenAIBearerResolver();

        public static OpenAIBearerResolver shared() {
          return SHARED;
        }

        private OpenAIBearerResolver() {
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/connector/openai/OpenAIConnector.java
    id: OpenAIConnector.OoO9RZ|jJgIqB
    old_text: new OpenAIBearerResolver();
    new_text: OpenAIBearerResolver.shared();
  - path: /home/user/xyan/xy.ai.workbench/connector/src/xy/ai/conscious/model/resolver/OpenAIModelResolver.java
    id: OpenAIModelResolver.fetch
    old_text: '"Bearer " + apiKey)'
    new_text: '"Bearer " + OpenAIBearerResolver.shared().resolve(apiKey))'
    addImport:
    - import xy.ai.conscious.connector.openai.OpenAIBearerResolver;
  reason: "Gemeinsame Resolver-Instanz, damit Model-Resolver und Connector denselben Cache nutzen"
```
/answer 3191-12-0 allow
Result Stats: id=e8d7ffac-f152-48b0-87b5-bcbddae07f56, total: 32384, in: 22, out: 7812, reason: 36, read: 172588, write: 24550, start: 1796381390217, end: 1796381397789, time: 7503, total: 65136, io: 0, control: 69, sent: 0, recv: 191
ReasoningToken: 36
Der OpenAI Connector akzeptiert jetzt auch `oaiapp_*`-Keys. Ich habe nichts kompiliert und nichts getestet. Die OAuth-Datei habe ich nicht gelesen.

**Was sich geändert hat**
- **Key-Pattern (`Model.java`):** `KeyPattern.OpenAI` erkennt jetzt `sk-proj-*` und `oaiapp_[A-Za-z0-9]+`.
- **Neue Klasse `OpenAIBearerResolver`:** Normale Keys gibt sie unverändert zurück. Bei einem `oaiapp_*`-Key sucht sie in `~/.xy.ai.workbench/` die Datei `openai_oauth_<clientId>_*.json`. Weil der `subject`-Teil des Dateinamens aus dem Key nicht ableitbar ist, nimmt sie bei mehreren Treffern die zuletzt geänderte Datei. Aus dieser Datei liest sie `access_token`, `saved_at` und `expires_in`.
- **Ablauf:** Ist `saved_at + expires_in` überschritten, bricht sie mit einer `IllegalStateException` ab. Das gilt auch für einen Token, der erst im Cache abläuft.
- **Cache:** Pro Key hält sie Access Token, Ablaufzeit und letzten Zugriff. War der letzte Zugriff älter als 1 Stunde, verwirft sie den Eintrag beim nächsten Zugriff und liest die Datei neu.
- **Eingebunden an drei Stellen:**
  - `OpenAIConnector.executeRequest` löst den Bearer über den Resolver auf.
  - `OpenAIBatchConnector.requireKey` tut das ebenfalls, über die neue Methode `OpenAIConnector.resolveBearer`.
  - `OpenAIModelResolver.fetch` macht dasselbe für die Modellliste. Das war nicht gefordert, aber der neue Key hätte dort sonst als Bearer im Klartext gestanden.

Alle drei Stellen teilen sich eine Resolver-Instanz und damit einen Cache.

**Zum Verhalten**
- Der Cache hält den Token nur im Speicher und schreibt nichts zurück.
- Es gibt keinen Refresh über den `refresh_token`. Nach Ablauf kommt der Fehler, bis die Datei extern erneuert wird.
- Die Datei aus deinem Beispiel hat `saved_at` 2026-12-03T22:55:33Z und `expires_in` 3600. Sie war heute (2026-12-04) also schon abgelaufen, und der Connector bricht damit ab.
Moment, bist du sicher, ich habe den Key gerade ersrt refreshed.
Result Stats: id=e8d7ffac-f152-48b0-87b5-bcbddae07f56, total: 34366, in: 24, out: 8756, reason: 314, read: 197138, write: 25586, start: 1796381648125, end: 1796381657018, time: 8818, total: 73954, io: 0, control: 75, sent: 1, recv: 159
SystemInit:  id=e8d7ffac-f152-48b0-87b5-bcbddae07f56, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 314
Nein, da war ich zu sicher. Ich habe die Datei nicht gelesen, weil du das ausgeschlossen hattest. Mein Satz stützt sich nur auf das `saved_at` im Beispiel-JSON aus deiner Nachricht (2026-12-03T22:55:33Z, bei `expires_in` 3600). Das war ein Rückschluss und keine Messung an der echten Datei.

Wenn du den Key gerade erneuert hast, steht in der Datei ein neues `saved_at`. Der Connector prüft immer die aktuelle Datei und nimmt die zuletzt geänderte, falls es mehrere Treffer gibt. Er sollte den Token dann akzeptieren und nicht mit dem Ablauf-Fehler abbrechen.

Zwei Dinge können trotzdem schiefgehen:
- **Alter Cache:** Der Resolver tauscht einen Cache-Eintrag nur aus, wenn dessen Token abgelaufen ist oder der letzte Zugriff mehr als 1 Stunde zurückliegt. Läuft die Anwendung schon länger und hat den alten Token noch gültig im Cache, verwendet sie ihn, bis er abläuft. Ein Neustart oder das Warten auf den Ablauf löst das.
- **Uhrzeit:** `saved_at` und die Systemzeit müssen zusammenpassen. Der Connector rechnet `saved_at + expires_in` gegen `Instant.now()`.

Wenn du möchtest, prüfe ich nur das Feld `saved_at` per gezielter Suche und zeige dir sonst nichts aus der Datei. Alternativ schickst du mir den Fehlertext, den der Connector wirft. Der nennt die Ablaufzeit, mit der er gerechnet hat.
