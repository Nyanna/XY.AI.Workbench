package xy.ai.conscious.harness;

import java.util.List;
import java.nio.charset.StandardCharsets;

/**
 * Resolves the non-generic include kinds ({@code contextprompt}, {@code files},
 * {@code file}, {@code search}) recognized by {@link SessionProcessor}, keeping
 * the processor itself free of any host-specific (e.g. Eclipse) retrieval
 * logic.
 */
public interface IIncludeAdapter {

  /**
   * {@code [include contextprompt](dir)}: the context-prompt text found in
   * {@code dir}, or {@code null}.
   */
  String contextPrompt(String dir);

  /**
   * {@code [include files](selected|dir)}: the resolved entries, in the order
   * they should appear.
   */
  List<Entry> files(String arg);

  /**
   * {@code [include directory]()}: the files of all directories currently
   * selected in the host, in the order they should appear.
   */
  List<Entry> selectedDirectories();

  /**
   * {@code [include file](path)}: the content of a single file, or {@code null}.
   */
  String file(String path);

  /**
   * Reads at most {@code length} bytes from the zero-based offset {@code start}.
   * Returns an empty string at EOF, or {@code null} if the file cannot be resolved.
   * Text-only adapters default to slicing the UTF-8 representation; adapters with
   * access to the original bytes should slice those before decoding.
   */
  default String file(String path, long start, int length) {
    String content = file(path);
    if (content == null)
      return null;
    byte[] bytes = content.getBytes(StandardCharsets.UTF_8);
    int offset = (int) Math.min(start, bytes.length);
    return new String(bytes, offset, Math.min(length, bytes.length - offset), StandardCharsets.UTF_8);
  }

  /**
   * {@code [include search](files)}: the files matched by the current search, as
   * entries.
   */
  List<Entry> searchFiles();

  /**
   * {@code [include search](matches)}: the typed matches of the current search.
   */
  List<Match> searchMatches();

  /**
   * A single resolved file: {@code id} (path/name, used as the {@link ToolResult}
   * id) and its raw content.
   */
  public class Entry {
    public final String id;
    public final String content;

    public Entry(String id, String content) {
      this.id = id;
      this.content = content;
    }
  }

  /**
   * A single typed search match.
   */
  public class Match {
    public final String file;
    public final int line;
    public final String text;

    public Match(String file, int line, String text) {
      this.file = file;
      this.line = line;
      this.text = text;
    }
  }
}
