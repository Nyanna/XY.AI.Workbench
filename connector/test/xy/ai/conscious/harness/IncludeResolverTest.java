package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.core.IEditorInterface;

class IncludeResolverTest {

  @TempDir
  Path dir;
  private final IncludeResolver resolver = new IncludeResolver(null);

  @Test
  void textWithoutIncludeIsReturnedUnchanged() {
    String text = "- one\n- two\n";
    assertSame(text, resolver.resolve(text));
    assertEquals(null, resolver.resolve(null));
  }

  @Test
  void tagInsideALineIsNotAnInclude() {
    String text = "see [include](missing.md) here\n- [include](missing.md)";
    assertFalse(resolver.hasInclude(text));
    assertSame(text, resolver.resolve(text));
  }

  @Test
  void expandsIncludeOnItsOwnLineBetweenText() throws IOException {
    Path source = write("source.md", "included");
    assertEquals("before\nincluded\nafter", resolver.resolve("before\n" + include(source) + "\nafter"));
  }

  @Test
  void expandsNestedIncludesRecursively() throws IOException {
    Path leaf = write("leaf.md", "leaf");
    Path middle = write("middle.md", "middle\n" + include(leaf));
    assertEquals("middle\nleaf", resolver.resolve(include(middle)));
  }

  @Test
  void sessionMarkersInIncludedTextStayPlain() throws IOException {
    Path source = write("source.md", IEditorInterface.AGENT + "\nanswer");
    assertEquals(IEditorInterface.AGENT + "\nanswer", resolver.resolve(include(source)));
  }

  @Test
  void includeCycleAborts() throws IOException {
    Path a = dir.resolve("a.md");
    Path b = dir.resolve("b.md");
    Files.writeString(a, include(b));
    Files.writeString(b, include(a));
    assertThrows(IncludeCycleException.class, () -> resolver.resolve(include(a)));
  }

  @Test
  void missingTargetAborts() {
    assertThrows(IllegalStateException.class, () -> resolver.resolve(include(dir.resolve("missing.md"))));
  }

  @Test
  void detectsIncludeLines() {
    assertTrue(resolver.hasInclude("text\n  [include](x.md)  "));
    assertFalse(resolver.hasInclude(null));
  }

  private Path write(String name, String content) throws IOException {
    return Files.writeString(dir.resolve(name), content);
  }

  private static String include(Path path) {
    return "[include](" + path + ")";
  }
}
