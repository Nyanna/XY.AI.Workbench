package xy.ai.conscious.harness;

import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import java.util.List;
import org.junit.jupiter.api.Test;
import xy.ai.conscious.api.IExecutor.IProgress;
import xy.ai.conscious.connector.openai.OpenAIConnector;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.Model;

class PromptValidationTest {
  private static final String CALL = "Tool:\n```yaml\nid: c1\ntool: t\n```";
  private static final String RESULT = "ToolResult:\n```json\n{\"id\":\"c1\",\"result\":\"done\"}\n```";
  private final SessionFixture session = new SessionFixture();

  @Test
  void automaticPromptAbortsBeforeRequestCreationIfTheSessionFileHasATag() throws Exception {
    var recording = session.new Recording();
    session.editor.buffer = new String[] { "```yaml", "id: c1", "tool: t", "```", "/call c1" };
    recording.onReplace = answer -> session.editor.file = new String[] { "question", IEditorInterface.getPromptTag("model", "123") };
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertTrue(recording.jobs.isEmpty());
    assertEquals(1, recording.prompts.size());
    assertEquals(List.of("insert:1", "execute:1", "replace:1"), recording.events);
  }

  @Test
  void manualPromptKeepsTheFileInputAndConfigurationFromTheTrigger() throws Exception {
    var recording = session.new Recording();
    session.editor.buffer = new String[] { "first editor" };
    recording.handler.execute(recording.executor);
    assertEquals(List.of(), recording.events);
    session.editor.activeFile = SessionFixture.PROJECT.resolve("another.md").toString();
    session.editor.buffer = new String[] { "second editor" };
    session.cfg.setModel(Model.CC_HAIKU);
    recording.runNext();
    var prompt = recording.prompts.get(0);
    assertEquals(SessionFixture.FILE, prompt.arg.absoluteFilePath);
    assertEquals(List.of("first editor"), prompt.inputs);
    assertEquals(Model.NONE, prompt.config.model);
  }

  @Test
  void secondPromptForSameFileAbortsButAnotherFileAndARepeatCanRun() throws Exception {
    var recording = session.new Recording();
    session.editor.buffer = new String[] { "question" };
    recording.onExecute = req -> {
      if (!"1".equals(req.getID()))
        return;
      try {
        session.editor.activeFile = SessionFixture.FILE;
        // Neither rejected job may release the first job's reservation.
        for (int attempt = 0; attempt < 2; attempt++) {
          recording.handler.execute(recording.executor);
          assertDoesNotThrow(recording::runNext);
          assertEquals(1, recording.prompts.size());
        }
        assertTrue(error.getMessage().contains(SessionFixture.FILE));
        assertEquals(1, recording.prompts.size());
        session.editor.activeFile = SessionFixture.PROJECT.resolve("another.md").toString();
        recording.handler.execute(recording.executor);
        assertDoesNotThrow(recording::runNext);
      } finally {
        session.editor.activeFile = SessionFixture.FILE;
      }
    };
    recording.handler.execute(recording.executor);
    recording.runNext();
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(List.of("insert:1", "execute:1", "insert:2", "execute:2", "replace:2", "replace:1", "insert:3", "execute:3", "replace:3"), recording.events);
  }

  @Test
  void fileCanBeUsedAgainAfterExecutionFails() throws Exception {
    var recording = session.new Recording();
    session.editor.buffer = new String[] { "question" };
    recording.onExecute = req -> {
      if ("1".equals(req.getID()))
        throw new IllegalStateException("offline failure");
    };
    recording.handler.execute(recording.executor);
    recording.runNext();
    recording.handler.execute(recording.executor);
    recording.runNext();
    assertEquals(List.of("insert:1", "execute:1", "replace:1", "insert:2", "execute:2", "replace:2"), recording.events);
  }

  @Test
  void resultWithoutAnOpenCallAbortsDuringRendering() {
    var error = assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(CALL, RESULT.replace("c1", "c2"))));
    assertTrue(error.getMessage().contains("Tool result without matching call: c2"));
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(RESULT, CALL)));
  }

  @Test
  void rejectsAStandaloneResultOrCall() {
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(RESULT)));
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(CALL)));
  }

  @Test
  void emptyIdsAndSurplusOccurrencesCannotMatch() {
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(CALL.replace("c1", "''"), RESULT.replace("c1", ""))));
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(CALL, CALL, RESULT)));
    assertThrows(IllegalStateException.class, () -> openAIRequest(List.of(CALL, RESULT, RESULT)));
  }

  @Test
  void resultsCanCloseOpenCallsInAnyOrder() {
    var messages = openAIRequest(List.of(CALL, CALL.replace("c1", "c2"), RESULT.replace("c1", "c2"), RESULT)).request.node().path("input");
    assertEquals("c2", messages.get(2).path("call_id").asText());
    assertEquals("c1", messages.get(3).path("call_id").asText());
  }

  private xy.ai.conscious.connector.openai.OpenAIRequest openAIRequest(List<String> inputs) {
    var origin = session.sessionPrompt();
    var prompt = new Prompt(inputs, false, origin.config, origin.arg);
    return new OpenAIConnector(null, null, new SessionProcessor<>(null), null).createRequest(prompt, new IProgress() {
    });
  }
}
