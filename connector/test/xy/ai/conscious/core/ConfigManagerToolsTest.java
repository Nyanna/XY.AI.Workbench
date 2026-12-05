package xy.ai.conscious.core;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;

import java.io.File;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.api.ext.IFileCache;
import xy.ai.conscious.connector.mcp.MCPClient;
import xy.ai.conscious.model.Capabilities;
import xy.ai.conscious.model.Model;

/**
 * Tests that enabled tools survive a model switch as far as the new model
 * still offers them.
 */
class ConfigManagerToolsTest {

  private static class NoopClient extends MCPClient {

    @Override
    public void addConnectObserver(IConnectObserver observer) {
    }
  }

  private ConfigManager cm;

  @BeforeEach
  void setUp(@TempDir Path tmp) {
    IFileCache cache = new IFileCache() {

      @Override
      public File getFile(String fileName) {
        return new File(tmp.toFile(), fileName);
      }
    };
    cm = new ConfigManager(new NoopClient(), cache);
    cm.cfg = new SessionConfig();
  }

  private static Model model(String name, String... tools) {
    return new Model(name, new Capabilities().tools(tools));
  }

  @Test
  void keepsToolsAvailableInNewModel() {
    cm.setModel(model("a", "read", "write", "search"));
    cm.setEnabledTools(new String[] { "read", "search" });

    cm.setModel(model("b", "search", "read", "run"));

    assertArrayEquals(new String[] { "read", "search" }, cm.getEnabledTools());
  }

  @Test
  void dropsToolsMissingInNewModel() {
    cm.setModel(model("a", "read", "write", "search"));
    cm.setEnabledTools(new String[] { "read", "write", "search" });

    cm.setModel(model("b", "write"));

    assertArrayEquals(new String[] { "write" }, cm.getEnabledTools());
  }

  @Test
  void dropsAllToolsIfNewModelHasNone() {
    cm.setModel(model("a", "read"));
    cm.setEnabledTools(new String[] { "read" });

    cm.setModel(model("b"));

    assertArrayEquals(new String[0], cm.getEnabledTools());
  }

  @Test
  void notifiesObserverWithRetainedTools() {
    cm.setModel(model("a", "read", "write"));
    cm.setEnabledTools(new String[] { "read", "write" });
    List<String[]> seen = new ArrayList<>();
    cm.addEnabledToolsObs(seen::add, false);

    cm.setModel(model("b", "read"));

    assertArrayEquals(new String[] { "read" }, seen.get(seen.size() - 1));
  }
}
