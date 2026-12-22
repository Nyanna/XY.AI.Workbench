package xy.ai.workbench.editor;

import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.TextPresentation;
import org.eclipse.jface.text.TypedRegion;
import org.eclipse.jface.text.rules.DefaultDamagerRepairer;
import org.eclipse.jface.text.source.ISourceViewer;

/** Applies cached syntax styles through JFace so annotation styles are included. */
public class SourceEditorPresentation {
  private final ISourceViewer viewer;
  private final DefaultDamagerRepairer repairer;

  public SourceEditorPresentation(ISourceViewer viewer, DefaultDamagerRepairer repairer) {
    this.viewer = viewer;
    this.repairer = repairer;
  }

  /** Refreshes a document range on the SWT thread. */
  public void refresh(int offset, int length) {
    var range = new TypedRegion(offset, length, IDocument.DEFAULT_CONTENT_TYPE);
    var presentation = new TextPresentation(range, 32);
    repairer.createPresentation(presentation, range);
    viewer.changeTextPresentation(presentation, false);
  }
}
