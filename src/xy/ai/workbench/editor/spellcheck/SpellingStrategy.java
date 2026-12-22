package xy.ai.workbench.editor.spellcheck;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import org.eclipse.jface.text.BadLocationException;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.ISynchronizable;
import org.eclipse.jface.text.Position;
import org.eclipse.jface.text.source.Annotation;
import org.eclipse.jface.text.source.IAnnotationModel;
import org.eclipse.jface.text.source.IAnnotationModelExtension;
import org.eclipse.jface.text.source.ISourceViewer;
import org.eclipse.jface.text.source.IAnnotationModelExtension2;
import java.util.Optional;

public class SpellingStrategy {
  private final ISourceViewer viewer;
  private final LanguageToolClient client = new LanguageToolClient();

  public SpellingStrategy(ISourceViewer viewer) {
    this.viewer = viewer;
  }

  /**
   * Keeps offsets relative to the leaf so a result can follow identical text.
   */
  Optional<List<SpellingProblem>> check(String text) {
    return client.check(text);
  }

  enum AnnotationUpdate {

    NO_MODEL, UNCHANGED, CHANGED
  }

  AnnotationUpdate applyAnnotations(IDocument doc, List<SpellingProblem> problems, int offset, int length) {
    IAnnotationModel model = viewer.getAnnotationModel();
    if (!(model instanceof IAnnotationModelExtension extension))
      return AnnotationUpdate.NO_MODEL;
    Map<String, SpellingProblem> desired = new HashMap<>();
    for (SpellingProblem relative : problems) {
      var p = new SpellingProblem(offset + relative.getOffset(), relative.getLength(), relative.getMessage(), relative.getSuggestions());
      String text = textAt(doc, p.getOffset(), p.getLength());
      if (text != null)
        desired.put(contentKey(text, p.getMessage()), p);
    }
    boolean changed;
    synchronized (lockObject(model)) {
      Map<String, Annotation> existing = new HashMap<>();
      List<Annotation> toRemove = new ArrayList<>();
      Iterator<Annotation> it = model instanceof IAnnotationModelExtension2 scoped ? scoped.getAnnotationIterator(offset, length, false, true) : model.getAnnotationIterator();
      while (it.hasNext()) {
        Annotation a = it.next();
        if (!(a instanceof SpellingAnnotation spelling) || !SpellingAnnotation.TYPE.equals(a.getType()))
          continue;
        Position pos = model.getPosition(a);
        if (pos == null || pos.isDeleted() || pos.getOffset() < offset || pos.getOffset() >= offset + length)
          continue;
        String text = textAt(doc, pos.getOffset(), pos.getLength());
        String key = text == null ? null : contentKey(text, spelling.getProblem().getMessage());
        if (key != null && desired.containsKey(key))
          existing.put(key, a);
        else
          toRemove.add(a);
      }
      Map<Annotation, Position> toAdd = new HashMap<>();
      for (Map.Entry<String, SpellingProblem> e : desired.entrySet()) {
        if (existing.containsKey(e.getKey()))
          continue;
        SpellingProblem p = e.getValue();
        toAdd.put(new SpellingAnnotation(p), new Position(p.getOffset(), p.getLength()));
      }
      changed = !toRemove.isEmpty() || !toAdd.isEmpty();
      if (changed)
        extension.replaceAnnotations(toRemove.toArray(new Annotation[0]), toAdd);
      for (Map.Entry<String, Annotation> e : existing.entrySet()) {
        SpellingProblem p = desired.get(e.getKey());
        Annotation a = e.getValue();
        Position current = model.getPosition(a);
        if (current != null && (current.getOffset() != p.getOffset() || current.getLength() != p.getLength())) {
          extension.modifyAnnotationPosition(a, new Position(p.getOffset(), p.getLength()));
          changed = true;
        }
      }
    }
    return changed ? AnnotationUpdate.CHANGED : AnnotationUpdate.UNCHANGED;
  }

  private static String textAt(IDocument doc, int offset, int length) {
    try {
      return doc.get(offset, length);
    } catch (BadLocationException e) {
      return null;
    }
  }

  private static String contentKey(String text, String message) {
    return Integer.toHexString(text.hashCode()) + ":" + text.length() + ":" + message;
  }

  private static Object lockObject(IAnnotationModel model) {
    if (model instanceof ISynchronizable) {
      Object lock = ((ISynchronizable) model).getLockObject();
      if (lock != null)
        return lock;
    }
    return model;
  }
}
