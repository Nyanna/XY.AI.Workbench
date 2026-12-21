package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

class FileIncludeByteRangeTest {
  private static final String CONTENT = "Aä😀Z";
  private static final SessionCallbacks<ToolResult> CALLBACKS = new SessionCallbacks<>() {

    @Override
    public ToolResult message(Role role, String text) {
      throw new AssertionError("Unexpected text message: " + text);
    }

    @Override
    public ToolResult toolResult(ToolResult result) {
      return result;
    }
  };
  private final IIncludeAdapter adapter = new TestIncludeAdapter();
  private final SessionProcessor<ToolResult> processor = new SessionProcessor<>(adapter);

  @Test
  void selectsBytesWithAnExclusiveEnd() {
    List<ToolResult> results = process("[include file](notes.txt:0-1) [include file](notes.txt:1-7)");
    assertEquals(List.of("A", "ä😀"), results.stream().map(result -> result.content).toList());
    assertEquals(List.of("notes.txt", "notes.txt"), results.stream().map(result -> result.id).toList());
  }

  @Test
  void decodesOnlyTheSelectedBytes() {
    assertEquals("\uFFFD", process("[include file](notes.txt:2-3)").get(0).content);
  }

  @Test
  void handlesQuotedPathsAndColons() {
    List<ToolResult> results = process("[include file](`dir:a b.txt`:7-8) [include file](`literal:1-2`)");
    assertEquals(List.of("dir:a b.txt", "literal:1-2"), results.stream().map(result -> result.id).toList());
    assertEquals(List.of("Z", "literal filename"), results.stream().map(result -> result.content).toList());
  }

  @Test
  void stillIncludesWholeFilesAndLeavesTheFilesCommandUnchanged() {
    List<ToolResult> results = process("[include file](notes.txt) [include files](dir:1-2)");
    assertEquals(List.of(CONTENT, "directory entry"), results.stream().map(result -> result.content).toList());
  }

  @Test
  void stopsAtEndOfFileAndAcceptsEmptyRanges() {
    List<ToolResult> results = process("[include file](notes.txt:7-100) [include file](notes.txt:6-6) [include file](notes.txt:100-101)");
    assertEquals(List.of("Z", "", ""), results.stream().map(result -> result.content).toList());
  }

  @Test
  void missingFileStillProducesNoResult() {
    assertTrue(process("[include file](missing.txt:0-3)").isEmpty());
  }

  @Test
  void rejectsInvalidByteRanges() {
    for (String range : List.of("7-1", "-1-2", "1--2", "0-9223372036854775808")) {
      assertThrows(IllegalArgumentException.class, () -> process("[include file](notes.txt:" + range + ")"), range);
    }
  }

  @Test
  void standaloneIncludeProcessorAlsoExpandsByteRanges() {
    IncludeProcessor<ToolResult> includes = new IncludeProcessor<>(adapter);
    List<ToolResult> results = new ArrayList<>();
    includes.processText("[include file](notes.txt:3-7)", List.of(), CALLBACKS, results, includes);
    assertEquals(List.of("😀"), results.stream().map(result -> result.content).toList());
  }

  @Test
  void requestCallbacksCanIncludeFilesWithoutAPrecedingToolCall() {
    SessionCallbacks.Request<String> callbacks = new SessionCallbacks.Request<>() {

      @Override
      public String message(Role role, String text) {
        assertEquals(Role.User, role);
        return text;
      }
    };
    ToolResult expected = new ToolResult("notes.txt", "ä");
    SessionProcessor<String> requestProcessor = new SessionProcessor<>(adapter);
    assertEquals(List.of(SessionRenderer.toolResult(expected)), requestProcessor.process("[include file](notes.txt:1-3)", true, null, callbacks));
    callbacks.assertFullfilledTool();
    assertThrows(IllegalStateException.class, () -> callbacks.toolResult(expected));
  }

  private List<ToolResult> process(String prompt) {
    return processor.process(prompt, true, null, CALLBACKS);
  }

  private static final class TestIncludeAdapter implements IIncludeAdapter {
    private final Map<String, String> contents = Map.of("notes.txt", CONTENT, "dir:a b.txt", CONTENT, "literal:1-2", "literal filename");

    @Override
    public String file(String path) {
      return contents.get(path);
    }

    @Override
    public List<Entry> files(String arg) {
      assertEquals("dir:1-2", arg);
      return List.of(new Entry("entry.txt", "directory entry"));
    }

    @Override
    public String contextPrompt(String dir) {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Entry> selectedDirectories() {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Entry> searchFiles() {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Match> searchMatches() {
      throw new UnsupportedOperationException();
    }
  }
}
