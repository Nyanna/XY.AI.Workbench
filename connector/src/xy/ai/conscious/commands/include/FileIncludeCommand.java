package xy.ai.conscious.commands.include;

import java.nio.file.Path;
import java.util.List;
import xy.ai.conscious.harness.IIncludeAdapter;
import xy.ai.conscious.harness.ISessionIncludeProcessor;
import xy.ai.conscious.harness.SessionCallbacks;
import xy.ai.conscious.harness.ToolResult;

public class FileIncludeCommand<M> extends AdapterIncludeCommand<M> {

  public FileIncludeCommand(IIncludeAdapter adapter) {
    super(adapter);
  }

  @Override
  public String kind() {
    return "file";
  }

  @Override
  public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
    IncludeArgs.FileTarget target = IncludeArgs.fileTarget(arg);
    IncludeArgs.ByteRange range = target.range();
    IIncludeAdapter adapter = requireAdapter();
    String content = range == null ? adapter.file(target.path()) : adapter.file(target.path(), range.start(), range.length());
    if (content != null)
      out.add(call.includedFile(new ToolResult(target.path(), content)));
  }
}
