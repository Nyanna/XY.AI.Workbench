package xy.ai.conscious.commands.include;

import static org.junit.jupiter.api.Assertions.assertEquals;
import org.junit.jupiter.api.Test;

class TextLinesTest {

  @Test
  void countsLinesWithoutCountingATrailingDelimiter() {
    assertEquals(0, new TextLines("").count());
    assertEquals(1, new TextLines("a").count());
    assertEquals(1, new TextLines("a\n").count());
    assertEquals(2, new TextLines("a\nb").count());
    assertEquals(3, new TextLines("a\r\nb\rc").count());
  }

  @Test
  void mapsOffsetsToLines() {
    TextLines lines = new TextLines("alpha\nbeta\ngamma\n");
    assertEquals(0, lines.lineOf(0));
    assertEquals(0, lines.lineOf(5));
    assertEquals(1, lines.lineOf(6));
    assertEquals(2, lines.lineOf(16));
    assertEquals(3, lines.lineOf(17));
  }

  @Test
  void exposesLineBoundariesForAllDelimiterKinds() {
    TextLines lines = new TextLines("a\r\nbc\rd\ne");
    assertEquals(0, lines.start(0));
    assertEquals(1, lines.contentEnd(0));
    assertEquals(3, lines.end(0));
    assertEquals(3, lines.start(1));
    assertEquals(5, lines.contentEnd(1));
    assertEquals(6, lines.end(1));
    assertEquals("d", "a\r\nbc\rd\ne".substring(lines.start(2), lines.contentEnd(2)));
    assertEquals(9, lines.end(3));
  }

  @Test
  void numbersCompleteLinesIncludingEmptyOnes() {
    TextLines lines = new TextLines("a\n\nb\n");
    assertEquals("1: a\n2: \n3: b\n4: \n", lines.numberedLines(0, 3));
    assertEquals("2: \n3: b\n", lines.numberedLines(1, 2));
  }

  @Test
  void numbersPartialRangesWithTheNumberOfTheirLine() {
    TextLines lines = new TextLines("alpha\nbeta\ngamma\n");
    assertEquals("1: ha\n2: be\n", lines.numberedRange(3, 8));
    assertEquals("2: eta\n3: gam\n", lines.numberedRange(7, 14));
    assertEquals("", lines.numberedRange(4, 4));
  }
}
