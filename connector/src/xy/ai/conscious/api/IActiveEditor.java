package xy.ai.conscious.api;

import java.nio.file.Path;
import xy.ai.conscious.core.IEditorInterface;

public interface IActiveEditor {

  Selection getSelection();

  Selection getFileContent();

  /**
   * Content of the file with the given absolute path: the content of an open
   * editor for the file, otherwise the content on disk. {@code null} if neither
   * is available. The cursor offset of the result is unset.
   */
  abstract Selection getFileContent(String absoluteFilePath);

  String resolveAbsoluteFilePath();

  Path resolveProjectPath();

  default Object getLastTextEditor() {
    return null;
  }

  public static String removeCommentLines(Selection input) {
    if (input == null || input.selection() == null)
      return null;
    StringBuffer result = new StringBuffer();
    for (String line : input.selection()) if (!line.trim().startsWith(IEditorInterface.LINE_COMMENT))
      result.append(line).append(System.lineSeparator());
    return result.toString();
  }

  public record Selection(String[] selection, Integer cursorOffset) {
  }
}
