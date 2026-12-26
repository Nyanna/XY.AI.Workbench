package xy.ai.conscious.connector.openai;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import com.fasterxml.jackson.databind.JsonNode;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.SessionConfig;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.PromptArguments;
import xy.ai.conscious.harness.SessionProcessor;
import xy.ai.conscious.harness.SessionRenderer;
import xy.ai.conscious.harness.ToolCall;
import xy.ai.conscious.harness.ToolResult;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;
import java.io.File;
import xy.ai.conscious.api.ext.IFileCache;
import static org.junit.jupiter.api.Assertions.assertThrows;

class OpenAICacheRestoreTest {
  @TempDir
  Path dir;
  private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);
  private final IProgress progress = new IProgress() {
  };

  @Test
  void reusesSourceKeyForByteRangeWithoutChangingBranchIdentity() throws IOException {
    Path source = write("source.md", "\uFEFFshared\nnot included");
    Path branch = dir.resolve("branch.md");
    FrozenConfig config = config(100L);
    Prompt original = prompt(source, "shared", true, false, config);
    Prompt fork = prompt(branch, "\n[include](" + source + ":3-9)\n\nbranch text", true, false, config);
    String forkId = fork.sessionId();
    OpenAIRequest request = request(fork);
    assertCacheKey(original.sessionId(), request);
    assertNotEquals(original.sessionId(), forkId);
    assertEquals(forkId, fork.sessionId());
    assertEquals(branch.toString(), fork.arg.absoluteFilePath);
    JsonNode items = request.request.node().path("input");
    assertEquals(2, items.size());
    assertEquals("shared", items.path(0).path("content").asText());
    assertEquals("branch text", items.path(1).path("content").asText());
  }

  @Test
  void fullFileIncludesRestoreTheFurthestSourceBeforeContent() throws IOException {
    Path source = write("source.md", "oldest text");
    Path parent = write("parent.md", include(source) + "\n\nparent text");
    FrozenConfig config = config(100L);
    config.keys = "oaiapp_test";
    Prompt branch = prompt(dir.resolve("branch.md"), include(parent), true, false, config);
    OpenAIRequest request = request(branch);
    assertCacheKey(prompt(source, "oldest text", true, false, config).sessionId(), request);
    assertTrue(request.request.node().path("stream").asBoolean());
    JsonNode items = request.request.node().path("input");
    assertEquals(2, items.size());
    assertEquals("oldest text", items.path(0).path("content").asText());
    assertEquals("parent text", items.path(1).path("content").asText());
  }

  @Test
  void lastLeadingSiblingWinsEvenOnTheSameLine() throws IOException {
    Path empty = write("empty.md", "\n");
    Path firstContent = write("first.md", "first content");
    Path later = write("later.md", "later content");
    FrozenConfig config = config(100L);
    Prompt branch = prompt(dir.resolve("branch.md"), include(empty) + " " + include(firstContent) + " " + include(later), true, false, config);
    OpenAIRequest request = request(branch);
    assertCacheKey(prompt(firstContent, "first content", true, false, config).sessionId(), request);
    assertEquals(2, request.request.node().path("input").size());
  }

  @Test
  void restoredKeyUsesCurrentBatchAndConfiguration() throws IOException {
    Path source = write("source.md", "shared");
    Path branch = dir.resolve("branch.md");
    FrozenConfig initial = config(100L);
    FrozenConfig changed = config(200L);
    String originalKey = prompt(source, "shared", true, false, initial).sessionId();
    String batchKey = prompt(source, "shared", true, true, initial).sessionId();
    String changedKey = prompt(source, "shared", true, false, changed).sessionId();
    assertNotEquals(originalKey, batchKey);
    assertNotEquals(originalKey, changedKey);
    assertCacheKey(batchKey, request(prompt(branch, include(source), true, true, initial)));
    assertCacheKey(changedKey, request(prompt(branch, include(source), true, false, changed)));
  }

  @Test
  void textBeforeIncludeKeepsTheBranchKey() throws IOException {
    Path source = write("source.md", "included");
    Prompt prompt = prompt(dir.resolve("branch.md"), "already started\n" + include(source), true, false, config(100L));
    OpenAIRequest request = request(prompt);
    assertCacheKey(prompt.sessionId(), request);
    assertEquals("included", request.request.node().path("input").path(1).path("content").asText());
  }

  @Test
  void reasoningItemBeforeIncludeKeepsTheBranchKey() throws IOException {
    Path source = write("source.md", "included");
    String reasoning = SessionRenderer.reasoning(List.of("summary"), "{\"type\":\"reasoning\"}");
    Prompt prompt = prompt(dir.resolve("branch.md"), reasoning + "\n" + include(source), true, false, config(100L));
    OpenAIRequest request = request(prompt);
    assertCacheKey(prompt.sessionId(), request);
    assertEquals("reasoning", request.request.node().path("input").path(0).path("type").asText());
  }

  @Test
  void toolCallBeforeIncludeKeepsTheBranchKey() throws IOException {
    String id = "call_example";
    Path result = write("result.md", SessionRenderer.toolResult(new ToolResult(id, "result")));
    String call = SessionRenderer.toolCall(new ToolCall(id, "example", null));
    Prompt prompt = prompt(dir.resolve("branch.md"), call + "\n" + include(result), true, false, config(100L));
    OpenAIRequest request = request(prompt);
    assertCacheKey(prompt.sessionId(), request);
    JsonNode items = request.request.node().path("input");
    assertEquals("function_call", items.path(0).path("type").asText());
    assertEquals("function_call_output", items.path(1).path("type").asText());
  }

  @Test
  void converterOffExpandsIncludeAndKeepsTheBranchKey() throws IOException {
    Path source = write("source.md", "included");
    Prompt prompt = prompt(dir.resolve("branch.md"), "before\n" + include(source) + "\nafter", false, false, config(100L));
    OpenAIRequest request = request(prompt);
    assertCacheKey(prompt.sessionId(), request);
    JsonNode items = request.request.node().path("input");
    assertEquals(1, items.size());
    assertEquals("before\nincluded\nafter", items.path(0).path("content").asText());
  }

  @Test
  void converterOffAbortsOnMissingInclude() throws IOException {
    Prompt prompt = prompt(dir.resolve("branch.md"), include(dir.resolve("missing.md")), false, false, config(100L));
    assertThrows(IllegalStateException.class, () -> request(prompt));
  }

  @Test
  void typedDirectoryIncludeDoesNotRestoreItsFilesAsSources() throws IOException {
    Path directory = Files.createDirectory(dir.resolve("snippets"));
    Files.writeString(directory.resolve("snippet.md"), "snippet");
    Prompt prompt = prompt(dir.resolve("branch.md"), "[include directory](" + directory + ")", true, false, config(100L));
    OpenAIRequest request = request(prompt);
    assertCacheKey(prompt.sessionId(), request);
    assertEquals("snippet", request.request.node().path("input").path(0).path("content").asText());
  }

  private OpenAIRequest request(Prompt prompt) {
    return connector.createRequest(prompt, progress);
  }

  private static void assertCacheKey(String expected, OpenAIRequest request) {
    assertEquals(expected, request.request.node().path("prompt_cache_key").asText());
    assertEquals(expected, request.cacheKey);
  }

  private Prompt prompt(Path path, String input, boolean converter, boolean batch, FrozenConfig config) {
    PromptArguments args = new PromptArguments();
    args.absoluteFilePath = path.toString();
    args.project = dir;
    args.processorEnabled = converter;
    return new Prompt(List.of(input), batch, config, args);
  }

  private FrozenConfig config(long maxOutputTokens) throws IOException {
    Files.writeString(dir.resolve("models-dev-cache.json"), "{}");
    ConfigManager manager = new ConfigManager(new MCPClient(), new IFileCache() {

      @Override
      public File getFile(String fileName) {
        return dir.resolve(fileName).toFile();
      }
    });
    SessionConfig session = new SessionConfig();
    manager.applyConfig(session);
    session.setModel(new Model("gpt-test", new Capabilities().key(Model.KeyPattern.OpenAI)));
    session.setMaxOutputTokens(maxOutputTokens);
    return FrozenConfig.from(manager);
  }

  private Path write(String name, String content) throws IOException {
    return Files.writeString(dir.resolve(name), content);
  }

  private static String include(Path path) {
    return "[include](" + path + ")";
  }
}
