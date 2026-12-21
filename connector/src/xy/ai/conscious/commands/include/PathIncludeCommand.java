package xy.ai.conscious.commands.include;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import xy.ai.conscious.harness.IncludeCycleException;
import xy.ai.conscious.harness.ISessionIncludeProcessor;
import xy.ai.conscious.harness.SessionCallbacks;
import java.nio.channels.Channels;
import java.nio.channels.SeekableByteChannel;
import java.nio.charset.StandardCharsets;

public class PathIncludeCommand<M> implements IIncludeCommand<M> {

  @Override
  public String kind() {
    return null;
  }

  @Override
  public void execute(String arg, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
    IncludeArgs.FileTarget target = IncludeArgs.fileTarget(arg);
    if (target.path().isBlank())
      throw new IllegalStateException("Include path must not be empty");
    Path source = Paths.get(target.path());
    call.restoreCache(source.toAbsolutePath().normalize());
    includePath(source, target.range(), chain, call, out, recursiv);
  }

  void includePath(Path target, IncludeArgs.ByteRange range, List<Path> chain, SessionCallbacks<M> call, List<M> out, ISessionIncludeProcessor<M> recursiv) {
    Path path = target.toAbsolutePath().normalize();
    if (chain.contains(path))
      throw new IncludeCycleException(path.toString());
    String content;
    try {
      content = range == null ? Files.readString(path) : readRange(path, range);
    } catch (IOException e) {
      throw new IllegalStateException("Could not read include target: " + path, e);
    }
    List<Path> nested = new ArrayList<>(chain);
    nested.add(path);
    recursiv.processText(content, nested, call, out, recursiv);
  }

  private String readRange(Path path, IncludeArgs.ByteRange range) throws IOException {
    try (SeekableByteChannel channel = Files.newByteChannel(path)) {
      channel.position(range.start());
      return new String(Channels.newInputStream(channel).readNBytes(range.length()), StandardCharsets.UTF_8);
    }
  }
}
