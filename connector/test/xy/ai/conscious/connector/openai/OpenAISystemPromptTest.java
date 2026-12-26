package xy.ai.conscious.connector.openai;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.SessionConfig;
import xy.ai.conscious.harness.FrozenConfig;
import xy.ai.conscious.harness.Prompt;
import xy.ai.conscious.harness.PromptArguments;
import xy.ai.conscious.harness.SessionProcessor;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;

class OpenAISystemPromptTest {

  @TempDir
  Path dir;
  private final OpenAIConnector connector = new OpenAIConnector(null, null, new SessionProcessor<>(null), null);
  private final IProgress progress = new IProgress() {
  };

  @Test
  void instructionsExpandIncludesInEntriesAndFreeText() throws IOException {
    Path entry = write("entry.md", "entry text");
    Path free = write("free.md", "free text");
    FrozenConfig config = config(new String[] { "be brief", include(entry) }, "- own\n" + include(free));
    assertEquals("- be brief\nentry text\n\n- own\nfree text\n", instructions(request(config)));
  }

  @Test
  void instructionsWithoutIncludeKeepTheBulletFormat() throws IOException {
    assertEquals("- a\n- b\n", instructions(request(config(new String[] { "a", "b" }, null))));
  }

  @Test
  void changedIncludeContentKeepsTheSessionIdentity() throws IOException {
    Path source = write("source.md", "first");
    FrozenConfig config = config(new String[] { include(source) }, null);
    Prompt prompt = prompt(config);
    OpenAIRequest before = connector.createRequest(prompt, progress);
    write("source.md", "second");
    OpenAIRequest after = connector.createRequest(prompt, progress);
    assertEquals("first\n", instructions(before));
    assertEquals("second\n", instructions(after));
    assertEquals(before.cacheKey, after.cacheKey);
    assertTrue(before.cacheKey.equals(prompt.sessionId()));
  }

  @Test
  void missingIncludeAbortsTheRequest() throws IOException {
    FrozenConfig config = config(new String[] { include(dir.resolve("missing.md")) }, null);
    assertThrows(IllegalStateException.class, () -> request(config));
  }

  private OpenAIRequest request(FrozenConfig config) {
    return connector.createRequest(prompt(config), progress);
  }

  private static String instructions(OpenAIRequest request) {
    return request.request.node().path("instructions").asText();
  }

  private Prompt prompt(FrozenConfig config) {
    PromptArguments args = new PromptArguments();
    args.absoluteFilePath = dir.resolve("branch.md").toString();
    args.project = dir;
    return new Prompt(List.of("input"), false, config, args);
  }

  private FrozenConfig config(String[] entries, String freeText) throws IOException {
    write("models-dev-cache.json", "{}");
    ConfigManager manager = new ConfigManager(new MCPClient(), new IFileCache() {

      @Override
      public File getFile(String fileName) {
        return dir.resolve(fileName).toFile();
      }
    });
    SessionConfig session = new SessionConfig();
    session.setModel(new Model("gpt-test", new Capabilities().key(Model.KeyPattern.OpenAI)));
    session.setSystemPrompt(entries);
    session.setFreeText(freeText);
    manager.applyConfig(session);
    return FrozenConfig.from(manager);
  }

  private Path write(String name, String content) throws IOException {
    return Files.writeString(dir.resolve(name), content);
  }

  private static String include(Path path) {
    return "[include](" + path + ")";
  }
}
