package xy.ai.workbench.view.explorer;

import org.eclipse.core.resources.IFile;
import org.eclipse.jface.viewers.IStructuredSelection;
import org.eclipse.jface.viewers.StructuredSelection;
import org.eclipse.ui.IEditorInput;
import org.eclipse.ui.IEditorPart;
import org.eclipse.ui.IWorkbenchPage;
import org.eclipse.ui.ide.ResourceUtil;
import org.eclipse.ui.navigator.ILinkHelper;
import org.eclipse.ui.part.FileEditorInput;
import org.eclipse.core.runtime.IAdaptable;

public class MarkdownLinkHelper implements ILinkHelper {

  @Override
  public IStructuredSelection findSelection(IEditorInput anInput) {
    IFile file = ResourceUtil.getFile(anInput);
    if (file != null)
      return new StructuredSelection(file);
    return StructuredSelection.EMPTY;
  }

  @Override
  public void activateEditor(IWorkbenchPage aPage, IStructuredSelection aSelection) {
    if (aSelection == null || aSelection.isEmpty())
      return;
    Object element = aSelection.getFirstElement();
    IFile file = null;
    if (element instanceof IFile)
      file = (IFile) element;
    else if (element instanceof IAdaptable)
      file = ((IAdaptable) element).getAdapter(IFile.class);
    if (file != null) {
      IEditorInput fileInput = new FileEditorInput(file);
      IEditorPart editor = aPage.findEditor(fileInput);
      if (editor != null)
        aPage.bringToTop(editor);
    }
  }
}
