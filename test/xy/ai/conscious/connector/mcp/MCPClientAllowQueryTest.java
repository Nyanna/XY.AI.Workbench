package xy.ai.conscious.connector.mcp;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;

import org.junit.jupiter.api.Test;

class MCPClientAllowQueryTest {

  @Test
  void nullRemainsNullSoNoParameterIsSent() {
    assertNull(MCPClient.toAllowQuery(null));
  }

  @Test
  void blankBecomesEmptySoServerClearsSession() {
    assertEquals("", MCPClient.toAllowQuery("   "));
    assertEquals("", MCPClient.toAllowQuery("\n"));
  }

  @Test
  void linesAreTrimmedAndJoinedWithCommas() {
    assertEquals("tests/,docs/", MCPClient.toAllowQuery(" tests/ \n docs/ "));
    assertEquals("tests/,docs/", MCPClient.toAllowQuery("tests/\r\ndocs/"));
  }

  @Test
  void commasAreAcceptedAndBlankPartsAreDropped() {
    assertEquals("tests/,docs/", MCPClient.toAllowQuery("tests/, docs/"));
    assertEquals("tests/,docs/", MCPClient.toAllowQuery("tests/,\ndocs/"));
  }

  @Test
  void singleAdditionIsReturnedTrimmed() {
    assertEquals("tests/", MCPClient.toAllowQuery("  tests/  "));
  }
}
