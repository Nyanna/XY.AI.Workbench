package xy.ai.conscious.commands.include;

import static org.junit.jupiter.api.Assertions.assertEquals;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;
import xy.ai.conscious.harness.IIncludeAdapter;
import xy.ai.conscious.harness.Role;
import xy.ai.conscious.harness.SessionCallbacks;

final class EditorIncludeSupport {
  private static final SessionCallbacks<String> CALLBACKS = new SessionCallbacks<>() {

    @Override
    public String message(Role role, String text) {
      assertEquals(Role.User, role);
      return text;
    }
  };

  private EditorIncludeSupport() {
  }

  static List<String> run(Function<IIncludeAdapter, IIncludeCommand<String>> factory, IIncludeAdapter.EditorState state, String arg) {
    List<String> out = new ArrayList<>();
    factory.apply(new StateAdapter(state)).execute(arg, List.of(), CALLBACKS, out, null);
    return out;
  }

  private record StateAdapter(IIncludeAdapter.EditorState state) implements IIncludeAdapter {

    @Override
    public IIncludeAdapter.EditorState activeEditor() {
      return state;
    }

    @Override
    public String contextPrompt(String dir) {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Entry> files(String arg) {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Entry> selectedDirectories() {
      throw new UnsupportedOperationException();
    }

    @Override
    public String file(String path) {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Entry> searchFiles() {
      throw new UnsupportedOperationException();
    }

    @Override
    public List<Match> searchMatches() {
      throw new UnsupportedOperationException();
    }
  }
}
