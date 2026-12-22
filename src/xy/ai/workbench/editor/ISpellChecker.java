package xy.ai.workbench.editor;

import org.eclipse.jface.text.IDocument;
import xy.ai.workbench.editor.mdast.nodes.Node;

public interface ISpellChecker {

  void reconcileViewport(IDocument document, Node root, int start, int end, long revision, SourceEditorPresentation presentation);

  /**
   * Drops queued work without invalidating checked leaves.
   */
  void defer();

  /**
   * Marks an AST node that was updated in place as unchecked.
   */
  void astUpdated(Node node);

  void reset();

  void dispose();
}
