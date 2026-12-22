package xy.ai.workbench.editor;

import org.eclipse.jface.text.DocumentEvent;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.IRegion;
import org.eclipse.jface.text.ITypedRegion;
import org.eclipse.jface.text.Region;
import org.eclipse.jface.text.presentation.IPresentationReconciler;
import org.eclipse.jface.text.presentation.PresentationReconciler;
import org.eclipse.jface.text.quickassist.IQuickAssistAssistant;
import org.eclipse.jface.text.quickassist.QuickAssistAssistant;
import org.eclipse.jface.text.rules.DefaultDamagerRepairer;
import org.eclipse.jface.text.rules.ITokenScanner;
import org.eclipse.jface.text.source.ISourceViewer;
import org.eclipse.jface.text.source.SourceViewerConfiguration;
import xy.ai.workbench.editor.spellcheck.SpellingQuickAssistProcessor;
import java.nio.file.Path;
import java.util.function.Supplier;
import org.eclipse.jface.text.contentassist.ContentAssistant;
import org.eclipse.jface.text.contentassist.IContentAssistant;
import org.eclipse.jface.text.hyperlink.IHyperlinkDetector;
import xy.ai.workbench.editor.navigate.NavigationHyperlinkDetector;
import xy.ai.workbench.editor.suggest.IncludeCompletionProcessor;
import org.eclipse.jface.text.TextPresentation;
import org.eclipse.jface.text.TypedRegion;
import org.eclipse.jface.text.TextAttribute;

public class AISourceViewerConfiguration extends SourceViewerConfiguration {
  private final EditorManager updateManager;
  private final DefaultDamagerRepairer dmg;
  private final Supplier<Path> baseDirectory;

  public AISourceViewerConfiguration(EditorManager updateManager, Supplier<Path> baseDirectory) {
    this.baseDirectory = baseDirectory;
    this.updateManager = updateManager;
    dmg = new DamagerRepairer(updateManager.highlighting().newCacheReader(), updateManager);
  }

  @Override
  public IQuickAssistAssistant getQuickAssistAssistant(ISourceViewer sourceViewer) {
    QuickAssistAssistant assistant = new QuickAssistAssistant();
    assistant.setQuickAssistProcessor(new SpellingQuickAssistProcessor());
    return assistant;
  }

  @Override
  public IContentAssistant getContentAssistant(ISourceViewer sourceViewer) {
    ContentAssistant assistant = new ContentAssistant();
    assistant.setContentAssistProcessor(new IncludeCompletionProcessor(baseDirectory), IDocument.DEFAULT_CONTENT_TYPE);
    assistant.enableAutoActivation(true);
    assistant.setAutoActivationDelay(200);
    assistant.setInformationControlCreator(getInformationControlCreator(sourceViewer));
    return assistant;
  }

  @Override
  public IHyperlinkDetector[] getHyperlinkDetectors(ISourceViewer sourceViewer) {
    return new IHyperlinkDetector[] { new NavigationHyperlinkDetector(baseDirectory) };
  }

  @Override
  public IPresentationReconciler getPresentationReconciler(ISourceViewer sourceViewer) {
    PresentationReconciler reconciler = new PresentationReconciler();
    updateManager.highlighting().setTokenizer(new AIRuleScanner(sourceViewer.getTextWidget().getFont()), (offset, length) -> {
      var range = new TypedRegion(offset, length, IDocument.DEFAULT_CONTENT_TYPE);
      var presentation = new TextPresentation(range, 32);
      dmg.createPresentation(presentation, range);
      // Apply the cache via JFace so the AnnotationPainter still contributes its styles.
      sourceViewer.changeTextPresentation(presentation, false);
    });
    reconciler.setDamager(dmg, IDocument.DEFAULT_CONTENT_TYPE);
    reconciler.setRepairer(dmg, IDocument.DEFAULT_CONTENT_TYPE);
    return reconciler;
  }

  public DefaultDamagerRepairer getDamager() {
    return dmg;
  }

  private static class DamagerRepairer extends DefaultDamagerRepairer {
    private EditorManager updateManager;

    private DamagerRepairer(ITokenScanner scanner, EditorManager updateManager) {
      super(scanner, new TextAttribute(null));
      this.updateManager = updateManager;
    }

    @Override
    public IRegion getDamageRegion(ITypedRegion partition, DocumentEvent e, boolean documentPartitioningChanged) {
      var ast = updateManager.getAst();
      if (ast == null)
        return new Region(0, 0);
      var node = ast.find(e.getOffset(), e.getOffset() + e.getLength()).getNode();
      // Only report damage when the event range matches a complete AST node.
      if (node != null && e.getOffset() == node.getOffset() && e.getLength() == node.length())
        return new Region(node.getOffset(), node.length());
      return new Region(0, 0);
    }
  }
}
