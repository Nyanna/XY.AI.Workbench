package xy.ai.conscious.commands;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;

import xy.ai.conscious.commands.ToolCommand.Action;

class ToolCommandTest {

  private ToolCommand detect(String line) {
    return assertInstanceOf(ToolCommand.class, CommandRegistry.detect(line));
  }

  @Test
  void toolNameIsSchemaRequest() {
    ToolCommand cmd = detect("/tool read_file");
    assertEquals(Action.SCHEMA, cmd.action());
    assertEquals("read_file", cmd.parameter(0));
  }

  @Test
  void enableParsesCommaSeparatedIds() {
    ToolCommand cmd = detect("/tool enable id1,id2,id3");
    assertEquals(Action.ENABLE, cmd.action());
    assertEquals(java.util.List.of("id1", "id2", "id3"), cmd.ids());
  }

  @Test
  void disableIsCaseInsensitiveAndToleratesSpaces() {
    ToolCommand cmd = detect("  /tool  DISABLE  id1, id2 ,id3  ");
    assertEquals(Action.DISABLE, cmd.action());
    assertEquals(java.util.List.of("id1", "id2", "id3"), cmd.ids());
  }

  @Test
  void enableWithoutIdsIsToolNameLookup() {
    ToolCommand cmd = detect("/tool enable");
    assertEquals(Action.SCHEMA, cmd.action());
    assertEquals("enable", cmd.parameter(0));
  }

  @Test
  void changeCommandsAreRemovedFromPrompt() {
    assertTrue(detect("/tool enable a").processorAction() == Command.ProcessorAction.REMOVE);
  }
}
