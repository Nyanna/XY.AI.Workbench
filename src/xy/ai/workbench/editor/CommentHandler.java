package xy.ai.workbench.editor;

import org.eclipse.core.commands.AbstractHandler;
import org.eclipse.core.commands.ExecutionEvent;
import org.eclipse.core.commands.ExecutionException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ITextSelection;
import org.eclipse.ui.handlers.HandlerUtil;
import org.eclipse.ui.texteditor.ITextEditor;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.workbench.editor.intern.LineBounds;

public class CommentHandler extends AbstractHandler {

  @Override
  public Object execute(ExecutionEvent event) throws ExecutionException {
    ITextEditor editor = ((AISessionEditor) HandlerUtil.getActiveEditorChecked(event)).getEditor();
    ITextSelection sel = (ITextSelection) editor.getSelectionProvider().getSelection();
    if (sel.isEmpty() || sel.getLength() == 0)
      return null;
    IDocument doc = editor.getDocumentProvider().getDocument(editor.getEditorInput());
    try {
      int start = LineBounds.start(doc, sel.getOffset());
      int end = sel.getOffset() + sel.getLength();
      String text = doc.get(start, end - start);
      doc.replace(start, end - start, toggle(text));
    } catch (Exception e) {
      throw new ExecutionException("Failed to toggle comment", e);
    }
    return null;
  }

  private static String toggle(String text) {
    String comment = IEditorInterface.LINE_COMMENT;
    if (text.startsWith(comment))
      return text.substring(comment.length()).replace("\n" + comment, "\n");
    // a trailing newline ends the selection, the following line is not part of it
    boolean trailingNewline = text.endsWith("\n");
    String body = trailingNewline ? text.substring(0, text.length() - 1) : text;
    return comment + body.replace("\n", "\n" + comment) + (trailingNewline ? "\n" : "");
  }
}
