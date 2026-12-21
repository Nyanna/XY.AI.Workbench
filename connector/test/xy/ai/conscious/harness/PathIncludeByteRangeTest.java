package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class PathIncludeByteRangeTest {
  @TempDir
  Path directory;

  private final SessionProcessor<String> processor = new SessionProcessor<>(null);

  @Test
  void processesOnlyTheSelectedBytesIncludingNestedDirectives() throws IOException {
    Path nested = Files.writeString(directory.resolve("nested.txt"), "AäZ");
    String prefix = "übersprungen\n";
    String selected = "included text\n[include](" + nested + ":1-3)\n";
    Path file = Files.writeString(directory.resolve("include with spaces.txt"), prefix + selected + "unselected text");
    int start = prefix.getBytes(StandardCharsets.UTF_8).length;
    int end = start + selected.getBytes(StandardCharsets.UTF_8).length;
    assertEquals(List.of("included text", "ä"), process("[include](`" + file + "`:" + start + "-" + end + ")"));
  }

  @Test
  void plainPathStillIncludesTheWholeFile() throws IOException {
    Path file = Files.writeString(directory.resolve("whole.txt"), "AäZ");
    assertEquals(List.of("AäZ"), process("[include](" + file + ")"));
  }

  @Test
  void stopsAtEndOfFileAndAcceptsEmptyRanges() throws IOException {
    Path file = Files.writeString(directory.resolve("short.txt"), "AäZ");
    assertEquals(List.of("Z"), process("[include](" + file + ":3-100)"));
    assertTrue(process("[include](" + file + ":1-1) [include](" + file + ":100-101)").isEmpty());
  }

  @Test
  void rejectsReversedRanges() throws IOException {
    Path file = Files.writeString(directory.resolve("invalid.txt"), "content");
    assertThrows(IllegalArgumentException.class, () -> process("[include](" + file + ":3-1)"));
  }

  @Test
  void stillDetectsCyclesWhenTheSameFileIsIncludedWithARange() throws IOException {
    Path file = directory.resolve("cycle.txt");
    Files.writeString(file, "[include](" + file + ":1-2)");
    assertThrows(IncludeCycleException.class, () -> process("[include](" + file + ")"));
  }

  private List<String> process(String prompt) {
    return processor.process(prompt, true, null, (role, text) -> text);
  }
}
