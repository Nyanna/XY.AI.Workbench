package xy.ai.conscious.commands.include;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.util.List;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.harness.IIncludeAdapter.EditorState;

class CursorIncludeCommandTest {
  private static final String FILE = "File: /tmp/a.txt\n";
  private static final String TEXT = "alpha\nbeta\ngamma\n";

  private static List<String> run(String text, int offset, int length, String arg) {
    return EditorIncludeSupport.run(CursorIncludeCommand::new, new EditorState("/tmp/a.txt", text, offset, length), arg);
  }

  @Test
  void kindIsCursor() {
    assertEquals("cursor", new CursorIncludeCommand<String>(null).kind());
  }

  @Test
  void includesTheCursorLineWithoutContextBlocks() {
    assertEquals(List.of(FILE + "Cursor: line 2, character offset 2, document offset 8\n```\n2: beta\n```"), run(TEXT, 8, 0, ""));
  }

  @Test
  void addsPrefixAndPostfixAroundTheCursorLine() {
    String expected = FILE + "Context before cursor: starts at line 1, document offset 3\n```\n1: ha\n```\n\n" + FILE + "Cursor: line 2, character offset 2, document offset 8\n```\n2: beta\n```\n\n" + FILE + "Context after cursor: ends at line 3, document offset 13\n```\n3: gam\n```";
    assertEquals(List.of(expected), run(TEXT, 8, 0, "3"));
  }

  @Test
  void omitsContextBlocksThatWouldBeEmpty() {
    String expected = FILE + "Cursor: line 1, character offset 0, document offset 0\n```\n1: alpha\n```\n\n" + FILE + "Context after cursor: ends at line 3, document offset 16\n```\n2: beta\n3: gamma\n```";
    assertEquals(List.of(expected), run(TEXT, 0, 0, " 100 "));
    String atEnd = run(TEXT, 17, 0, "100").get(0);
    assertTrue(atEnd.startsWith(FILE + "Context before cursor: starts at line 1, document offset 0\n"));
    assertTrue(atEnd.endsWith("Cursor: line 4, character offset 0, document offset 17\n```\n4: \n```"));
  }

  @Test
  void treatsZeroAsNoContext() {
    assertEquals(1, run(TEXT, 8, 0, "0").get(0).split("File: ").length - 1);
  }

  @Test
  void includesAllLinesOfASelection() {
    String expected = FILE + "Selection start: line 1, character offset 3\nSelection end: line 3, character offset 2\nSelection document offsets: 3 to 13 (end exclusive)\n```\n1: alpha\n2: beta\n3: gamma\n```";
    assertEquals(List.of(expected), run(TEXT, 3, 10, ""));
  }

  @Test
  void doesNotIncludeTheLineAfterASelectionEndingWithALineBreak() {
    String expected = FILE + "Selection start: line 2, character offset 0\nSelection end: line 2, character offset 4\nSelection document offsets: 6 to 11 (end exclusive)\n```\n2: beta\n```";
    assertEquals(List.of(expected), run(TEXT, 6, 5, ""));
  }

  @Test
  void placesContextAroundTheSelectedLines() {
    String out = run(TEXT, 6, 4, "2").get(0);
    assertTrue(out.contains("Context before selection: starts at line 1, document offset 4\n```\n1: a\n```"));
    assertTrue(out.contains("Context after selection: ends at line 3, document offset 12\n```\n3: ga\n```"));
  }

  @Test
  void handlesWindowsLineBreaks() {
    assertEquals(List.of(FILE + "Cursor: line 2, character offset 0, document offset 3\n```\n2: b\n```"), run("a\r\nb", 3, 0, ""));
    assertEquals(List.of(FILE + "Cursor: line 1, character offset 0, document offset 0\n```\n1: a\n```"), run("a\r\nb", 0, 0, ""));
  }

  @Test
  void clampsOutOfRangeSelections() {
    assertEquals(List.of(FILE + "Selection start: line 3, character offset 3\nSelection end: line 3, character offset 5\nSelection document offsets: 14 to 17 (end exclusive)\n```\n3: gamma\n```"), run(TEXT, 14, 99, ""));
  }

  @Test
  void rejectsAnInvalidContextLength() {
    assertThrows(IllegalArgumentException.class, () -> run(TEXT, 0, 0, "abc"));
  }

  @Test
  void producesNothingWithoutActiveEditor() {
    assertTrue(EditorIncludeSupport.run(CursorIncludeCommand::new, null, "5").isEmpty());
  }
}
