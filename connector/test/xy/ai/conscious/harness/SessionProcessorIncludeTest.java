package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import xy.ai.conscious.core.IEditorInterface;

class SessionProcessorIncludeTest {

  @TempDir
  Path dir;
  private final SessionProcessor<String> processor = new SessionProcessor<>(null);

  @Test
  void disabledProcessorExpandsIncludesIntoOneMessage() throws IOException {
    Path source = write("source.md", "included");
    assertEquals(List.of("before\nincluded\nafter"), run("before\n" + include(source) + "\nafter", false));
  }

  @Test
  void disabledProcessorExpandsIncludesOfAllInputs() throws IOException {
    Path source = write("source.md", "included");
    List<String> messages = new ArrayList<>();
    processor.process(List.of("first", include(source)), false, callbacks(messages));
    assertEquals(List.of("first\nincluded"), messages);
  }

  @Test
  void disabledProcessorKeepsSessionMarkersOfIncludedTextPlain() throws IOException {
    Path source = write("source.md", IEditorInterface.AGENT + "\nanswer");
    assertEquals(List.of(IEditorInterface.AGENT + "\nanswer"), run(include(source), false));
  }

  @Test
  void disabledProcessorAbortsOnMissingInclude() {
    assertThrows(IllegalStateException.class, () -> run(include(dir.resolve("missing.md")), false));
  }

  @Test
  void disabledProcessorWithoutIncludeKeepsTextUntouched() {
    assertEquals(List.of("a\n\n b "), run("a\n\n b ", false));
  }

  private List<String> run(String input, boolean enabled) {
    List<String> messages = new ArrayList<>();
    processor.process(input, enabled, null, callbacks(messages));
    return messages;
  }

  private static SessionCallbacks<String> callbacks(List<String> messages) {
    return (role, text) -> {
      messages.add(text);
      return text;
    };
  }

  private Path write(String name, String content) throws IOException {
    return Files.writeString(dir.resolve(name), content);
  }

  private static String include(Path path) {
    return "[include](" + path + ")";
  }
}
