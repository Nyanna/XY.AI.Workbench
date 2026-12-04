package xy.ai.workbench.editor.intern;

import java.lang.reflect.Field;
import org.eclipse.core.runtime.ILog;
import org.eclipse.swt.custom.StyledText;

/**
 * Prevents {@link StyledText} from measuring the height of every line of the
 * document in the background. The result is only needed to size the scrollbars,
 * which this editor does not have. Lines are still measured on demand when they
 * are displayed.
 */
public final class IdleMeasurement {
  private IdleMeasurement() {
  }

  /**
   * Marks the idle measurement of the widget's renderer as already running, so
   * that {@code StyledTextRenderer.calculateIdle()} returns immediately. Relies on
   * the package-private fields {@code StyledText.renderer} and
   * {@code StyledTextRenderer.idleRunning}.
   */
  public static void disable(StyledText widget) {
    try {
      Field rendererField = StyledText.class.getDeclaredField("renderer");
      rendererField.setAccessible(true);
      Object renderer = rendererField.get(widget);
      Field idleRunning = renderer.getClass().getDeclaredField("idleRunning");
      idleRunning.setAccessible(true);
      idleRunning.setBoolean(renderer, true);
    } catch (ReflectiveOperationException | RuntimeException e) {
      ILog.of(IdleMeasurement.class).error("Cannot disable idle line measurement", e);
    }
  }
}
