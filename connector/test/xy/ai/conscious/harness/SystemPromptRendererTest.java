package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class SystemPromptRendererTest {

  @TempDir
  Path dir;
  private final SystemPromptRenderer renderer = new SystemPromptRenderer(new IncludeResolver(null));

  @Test
  void bulletsEveryEntry() {
    assertEquals("- a\n- b\n", renderer.render(List.of("a", "b"), null));
  }

  @Test
  void disabledPromptRendersNull() {
    assertNull(renderer.render(null, "free"));
  }

  @Test
  void emptyEntriesRenderEmpty() {
    assertEquals("", renderer.render(List.of(), "  "));
  }

  @Test
  void includeEntryIsExpandedWithoutBullet() throws IOException {
    Path source = write("source.md", "included\nsecond line");
    assertEquals("- a\nincluded\nsecond line\n- b\n", renderer.render(List.of("a", include(source), "b"), null));
  }

  @Test
  void entryWithInlineTagStaysBulleted() {
    assertEquals("- see [include](x.md)\n", renderer.render(List.of("see [include](x.md)"), null));
  }

  @Test
  void freeTextIsAppendedAfterBlankLineWithoutPrefix() {
    assertEquals("- a\n\nfree\n- own bullet\n", renderer.render(List.of("a"), "free\n- own bullet"));
  }

  @Test
  void freeTextIncludesAreExpanded() throws IOException {
    Path source = write("source.md", "included");
    assertEquals("- a\n\nintro\nincluded\noutro\n", renderer.render(List.of("a"), "intro\n" + include(source) + "\noutro"));
  }

  @Test
  void missingIncludeAborts() {
    assertThrows(IllegalStateException.class, () -> renderer.render(List.of(include(dir.resolve("missing.md"))), null));
    assertThrows(IllegalStateException.class, () -> renderer.render(List.of("a"), include(dir.resolve("missing.md"))));
  }

  private Path write(String name, String content) throws IOException {
    return Files.writeString(dir.resolve(name), content);
  }

  private static String include(Path path) {
    return "[include](" + path + ")";
  }
}
