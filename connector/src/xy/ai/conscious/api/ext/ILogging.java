package xy.ai.conscious.api.ext;

import java.io.PrintWriter;
import java.io.StringWriter;

public interface ILogging {

  default void info(String message) {
    info(message, null);
  }

  default void info(String message, Throwable throwable) {
    StringWriter sw = new StringWriter();
    if (throwable != null)
      throwable.printStackTrace(new PrintWriter(sw));
    System.out.println(message + System.lineSeparator() + sw);
  }

  default void error(String message) {
    error(message, null);
  }

  default void error(String message, Throwable throwable) {
    StringWriter sw = new StringWriter();
    if (throwable != null)
      throwable.printStackTrace(new PrintWriter(sw));
    System.err.println(message + System.lineSeparator() + sw);
  }
}
