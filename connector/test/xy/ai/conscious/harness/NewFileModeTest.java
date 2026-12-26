package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNotSame;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import java.util.List;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.core.OutputMode;

class NewFileModeTest {
  private final SessionFixture session = new SessionFixture();

  private SessionFixture.Recording newFileSession() {
    session.cfg.setOuputMode(OutputMode.New_File);
    session.editor.buffer = new String[] { "question" };
    return session.new Recording();
  }

  @Test
  void promptRunsOnTheCreatedFileWithAppendMode() throws Exception {
    var recording = newFileSession();
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(List.of("create:" + SessionFixture.FILE, "insert:1", "execute:1", "replace:1"), recording.events);
    var prompt = recording.prompts.get(0);
    assertEquals(recording.createdPath, prompt.arg.absoluteFilePath);
    assertEquals(OutputMode.Append, prompt.config.outputMode);
    assertEquals(List.of("question"), prompt.inputs);
  }

  @Test
  void sessionIdIsDerivedFromTheCreatedFile() throws Exception {
    var recording = newFileSession();
    recording.handler.execute(recording.executor);
    recording.runNext();
    var prompt = recording.prompts.get(0);
    var continued = new Prompt(List.of("question"), false, prompt.config.withOutputMode(OutputMode.Chat), prompt.arg.copy());
    assertEquals(continued.sessionId(), prompt.sessionId());
    assertNotEquals(prompt.sessionIdForPath(SessionFixture.FILE), prompt.sessionId());
  }

  @Test
  void otherModesDoNotCreateAFile() throws Exception {
    session.cfg.setOuputMode(OutputMode.Append);
    session.editor.buffer = new String[] { "question" };
    var recording = session.new Recording();
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(List.of("insert:1", "execute:1", "replace:1"), recording.events);
    assertEquals(SessionFixture.FILE, recording.prompts.get(0).arg.absoluteFilePath);
  }

  @Test
  void failedFileCreationAbortsBeforeTheRequestAndKeepsTheFilesUsable() throws Exception {
    var recording = newFileSession();
    recording.createFailure = new IllegalStateException("not creatable");
    recording.handler.execute(recording.executor);
    assertDoesNotThrow(recording::runNext);
    assertEquals(List.of("create:" + SessionFixture.FILE), recording.events);
    assertEquals(List.of(), recording.prompts);
    recording.createFailure = null;
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(1, recording.prompts.size());
  }

  @Test
  void reservationOfTheCreatedFileIsReleasedAfterTheRun() throws Exception {
    var recording = newFileSession();
    for (int i = 0; i < 2; i++) {
      recording.handler.execute(recording.executor);
      recording.runNext();
    }
    assertEquals(2, recording.prompts.size());
    assertEquals(recording.createdPath, recording.prompts.get(1).arg.absoluteFilePath);
  }

  @Test
  void withTargetChangesOnlyPathAndOutputMode() {
    session.cfg.setOuputMode(OutputMode.New_File);
    var origin = session.sessionPrompt();
    var mode = origin.config.outputMode;
    var target = SessionFixture.PROJECT.resolve("other.md").toString();
    var clone = origin.withTarget(target, OutputMode.Append);
    assertEquals(target, clone.arg.absoluteFilePath);
    assertEquals(OutputMode.Append, clone.config.outputMode);
    assertEquals(origin.inputs, clone.inputs);
    assertEquals(origin.batch, clone.batch);
    assertEquals(origin.config.getHash(), clone.config.getHash());
    assertEquals(origin.arg.project, clone.arg.project);
    assertEquals(origin.arg.processorEnabled, clone.arg.processorEnabled);
    assertEquals(SessionFixture.FILE, origin.arg.absoluteFilePath);
    assertEquals(mode, origin.config.outputMode);
  }

  @Test
  void withTargetDropsTheEditorHintAndKeepsTheOriginUntouched() {
    var origin = session.sessionPrompt();
    var clone = origin.withTarget(SessionFixture.PROJECT.resolve("other.md").toString(), OutputMode.Append);
    assertNull(clone.arg.getEditor());
    assertSame(session.editor, origin.arg.getEditor());
    assertNotSame(origin.arg, clone.arg);
    assertNotSame(origin.arg.inputs, clone.arg.inputs);
  }

  @Test
  void withTargetKeepsTheOriginOfACall() {
    var origin = session.sessionPrompt();
    var call = new PromptArguments();
    call.absoluteFilePath = SessionFixture.FILE;
    call.project = SessionFixture.PROJECT;
    call.command = new CallCommand();
    call.origin = origin;
    var prompt = new Prompt(List.of(), false, origin.config, call);
    var clone = prompt.withTarget(SessionFixture.PROJECT.resolve("other.md").toString(), OutputMode.Append);
    assertSame(origin, clone.arg.origin);
    assertSame(call.command, clone.arg.command);
    assertEquals(origin.sessionId(), clone.arg.origin.sessionId());
    assertNotEquals(prompt.sessionId(), clone.sessionId());
  }
}
