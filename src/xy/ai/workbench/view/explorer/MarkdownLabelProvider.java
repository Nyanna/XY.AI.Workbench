package xy.ai.workbench.view.explorer;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import org.eclipse.core.resources.IContainer;
import org.eclipse.core.resources.IFile;
import org.eclipse.ui.model.WorkbenchLabelProvider;
import xy.ai.conscious.core.LOG;
import java.util.List;
import java.util.function.Function;
import java.io.IOException;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.IPath;

public class MarkdownLabelProvider extends WorkbenchLabelProvider {
  private static final List<Function<FilteredFileEntry, String>> ENTRY_DECORATORS = List.of(entry -> entry.getProjectName() != null ? "[" + entry.getProjectName() + "]" : null, entry -> entry.getTodoCount() >= 0 ? "(" + entry.getTodoCount() + ")" : null);

  @Override
  protected String decorateText(String input, Object element) {
    if (element instanceof FilteredFileEntry)
      return decorate((FilteredFileEntry) element, input);
    if (element instanceof IFile) {
      IFile file = (IFile) element;
      if (isMarkdownFile(file)) {
        String s = getFirstLineFromFile(file);
        if (s != null)
          return s.length() > 40 ? s.substring(0, 40) + "…" : s;
      }
    } else if (element instanceof IContainer) {
      IContainer dir = (IContainer) element;
      String path = dir.getProjectRelativePath().toString();
      return path.isEmpty() ? dir.getName() : path;
    }
    return super.decorateText(input, element);
  }

  private static String decorate(FilteredFileEntry entry, String label) {
    StringBuilder text = new StringBuilder(label);
    for (Function<FilteredFileEntry, String> decorator : ENTRY_DECORATORS) {
      String decoration = decorator.apply(entry);
      if (decoration != null)
        text.append("  ").append(decoration);
    }
    return text.toString();
  }

  private boolean isMarkdownFile(IFile file) {
    return file.getFileExtension() != null && (file.getFileExtension().equalsIgnoreCase("md"));
  }

  private String getFirstLineFromFile(IFile file) {
    // the workspace may still list files deleted outside of Eclipse
    IPath location = file.getLocation();
    if (location == null || !location.toFile().isFile())
      return null;
    try (BufferedReader reader = new BufferedReader(new InputStreamReader(file.getContents(true), file.getCharset()))) {
      String firstLine = reader.readLine();
      if (firstLine != null && firstLine.startsWith("#")) {
        // Remove headers
        firstLine = firstLine.replaceFirst("^#+\\s*", "");
        // Remove bold
        firstLine = firstLine.replaceAll("\\*\\*(.+?)\\*\\*", "$1");
        // Remove italic
        firstLine = firstLine.replaceAll("\\*(.+?)\\*", "$1");
        return firstLine.trim();
      }
    } catch (CoreException | IOException e) {
      LOG.info(e.getMessage());
    }
    return null;
  }
}
