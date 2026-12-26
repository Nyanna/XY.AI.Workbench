package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.core.ConfigManager;
import xy.ai.conscious.core.InputMode;
import xy.ai.conscious.core.SessionConfig;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;

class FrozenConfigSystemPromptTest {

  @TempDir
  Path dir;

  @Test
  void keepsEntriesAndFreeTextRawAndSeparate() throws IOException {
    FrozenConfig config = frozen(new String[] { "a", "# disabled", "[include](x.md)" }, "free", true);
    assertEquals(List.of("a", "[include](x.md)"), config.systemPrompt);
    assertEquals("free", config.systemFreeText);
    assertEquals("a\n[include](x.md)\n\nfree", config.rawSystemPrompt());
    assertTrue(config.hasSystemPrompt());
  }

  @Test
  void blankFreeTextIsDropped() throws IOException {
    FrozenConfig config = frozen(new String[] { "a" }, "  ", true);
    assertNull(config.systemFreeText);
    assertEquals("a", config.rawSystemPrompt());
  }

  @Test
  void disabledInputHasNoSystemPrompt() throws IOException {
    FrozenConfig config = frozen(new String[] { "a" }, "free", false);
    assertNull(config.systemPrompt);
    assertNull(config.systemFreeText);
    assertNull(config.rawSystemPrompt());
    assertFalse(config.hasSystemPrompt());
  }

  @Test
  void emptyPromptIsNotASystemPrompt() throws IOException {
    assertFalse(frozen(new String[] { "# only comment" }, null, true).hasSystemPrompt());
    assertFalse(frozen(new String[0], "", true).hasSystemPrompt());
    assertTrue(frozen(new String[0], "free", true).hasSystemPrompt());
  }

  @Test
  void hashCoversEntriesAndFreeText() throws IOException {
    String base = frozen(new String[] { "a" }, "free", true).getHash();
    assertEquals(base, frozen(new String[] { "a" }, "free", true).getHash());
    assertNotEquals(base, frozen(new String[] { "b" }, "free", true).getHash());
    assertNotEquals(base, frozen(new String[] { "a" }, "other", true).getHash());
  }

  private FrozenConfig frozen(String[] entries, String freeText, boolean enabled) throws IOException {
    Files.writeString(dir.resolve("models-dev-cache.json"), "{}");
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
    session.setInputMode(InputMode.SystemPrompt, enabled);
    manager.applyConfig(session);
    return FrozenConfig.from(manager);
  }
}
