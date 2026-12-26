package xy.ai.conscious.commands.include;

import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.List;
import xy.ai.conscious.harness.IIncludeAdapter;
import xy.ai.conscious.harness.ISessionIncludeProcessor;
import xy.ai.conscious.harness.Role;
import xy.ai.conscious.harness.SessionCallbacks;

public class EditorIncludeCommand<M> extends AdapterIncludeCommand<M> {

  public EditorIncludeCommand(IIncludeAdapter adapter) {
    super(adapter);
  }

  @Override
  public String kind() {
    return "editor";
  }

  @Override
  public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
    IIncludeAdapter.EditorState state = requireAdapter().activeEditor();
    if (state == null)
      return;
    String content = state.content() == null ? "" : state.content();
    int bytes = content.getBytes(StandardCharsets.UTF_8).length;
    String meta = "Size: " + bytes + " bytes, " + new TextLines(content).count() + " lines";
    out.add(call.message(Role.User, EditorBlocks.block(state.path(), List.of(meta), content).strip()));
  }
}
