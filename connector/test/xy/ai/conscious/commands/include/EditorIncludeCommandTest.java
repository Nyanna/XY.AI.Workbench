package xy.ai.conscious.commands.include;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.util.List;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.harness.IIncludeAdapter.EditorState;

class EditorIncludeCommandTest {

  private static List<String> run(EditorState state) {
    return EditorIncludeSupport.run(EditorIncludeCommand::new, state, "");
  }

  @Test
  void kindIsEditor() {
    assertEquals("editor", new EditorIncludeCommand<String>(null).kind());
  }

  @Test
  void includesMetaInformationAndUnnumberedContent() {
    List<String> out = run(new EditorState("/tmp/a.txt", "one\ntwo\n", 0, 0));
    assertEquals(List.of("File: /tmp/a.txt\nSize: 8 bytes, 2 lines\n```\none\ntwo\n```"), out);
  }

  @Test
  void measuresTheSizeInUtf8BytesAndTerminatesTheLastLine() {
    List<String> out = run(new EditorState("/tmp/a.txt", "ä\nb", 0, 0));
    assertEquals(List.of("File: /tmp/a.txt\nSize: 4 bytes, 2 lines\n```\nä\nb\n```"), out);
  }

  @Test
  void rendersAnEmptyFile() {
    assertEquals(List.of("File: /tmp/a.txt\nSize: 0 bytes, 0 lines\n```\n```"), run(new EditorState("/tmp/a.txt", "", 0, 0)));
  }

  @Test
  void usesALongerFenceThanTheContent() {
    List<String> out = run(new EditorState("/tmp/a.md", "```java\nx\n```\n", 0, 0));
    assertEquals(List.of("File: /tmp/a.md\nSize: 14 bytes, 3 lines\n````\n```java\nx\n```\n````"), out);
  }

  @Test
  void namesUnsavedEditorsUnknown() {
    assertTrue(run(new EditorState(null, "x", 0, 0)).get(0).startsWith("File: unknown\n"));
  }

  @Test
  void producesNothingWithoutActiveEditor() {
    assertTrue(run(null).isEmpty());
  }
}
