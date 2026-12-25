package xy.ai.workbench.editor.actions;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;
import java.util.regex.Pattern;

/**
 * Text based handling of GitHub flavoured Markdown tables inside arbitrary
 * text, e.g. an editor selection. Everything outside of tables is kept as is.
 */
public final class MarkdownTables {

  private enum Align { NONE, LEFT, RIGHT, CENTER }

  private record Table(String indent, List<String> header, List<Align> aligns, List<List<String>> rows) {
    int columns() {
      int columns = Math.max(header.size(), aligns.size());
      for (List<String> row : rows)
        columns = Math.max(columns, row.size());
      return columns;
    }

    String cell(List<String> row, int column) {
      return column < row.size() ? row.get(column) : "";
    }

    Align align(int column) {
      return column < aligns.size() ? aligns.get(column) : Align.NONE;
    }
  }

  private static final Pattern DELIMITER_CELL = Pattern.compile(":?-+:?");
  private static final int MIN_WIDTH = 3;

  private MarkdownTables() {
  }

  public static boolean containsTable(String text) {
    if (text == null || text.isEmpty())
      return false;
    boolean[] found = { false };
    rewrite(text, "\n", table -> {
      found[0] = true;
      return List.of();
    });
    return found[0];
  }

  /** Reformats all tables in the text so that the columns are aligned. */
  public static String format(String text, String eol) {
    return rewrite(text, eol, MarkdownTables::formatTable);
  }

  /** Replaces all tables in the text with a nested bullet list. */
  public static String toList(String text, String eol) {
    return rewrite(text, eol, MarkdownTables::listTable);
  }

  private static String rewrite(String text, String eol, Function<Table, List<String>> renderer) {
    String[] lines = text.split("\\R", -1);
    List<String> out = new ArrayList<>();
    int i = 0;
    while (i < lines.length) {
      Table table = parseTable(lines, i);
      if (table == null) {
        out.add(lines[i++]);
        continue;
      }
      out.addAll(renderer.apply(table));
      i += 2 + table.rows().size();
    }
    return String.join(eol, out);
  }

  private static Table parseTable(String[] lines, int start) {
    if (start + 1 >= lines.length)
      return null;
    List<Align> aligns = parseDelimiter(lines[start + 1]);
    List<String> header = aligns == null ? null : splitRow(lines[start]);
    if (header == null || header.size() != aligns.size())
      return null;
    List<List<String>> rows = new ArrayList<>();
    for (int i = start + 2; i < lines.length && !lines[i].isBlank(); i++) {
      List<String> row = splitRow(lines[i]);
      if (row == null)
        break;
      rows.add(row);
    }
    String line = lines[start];
    String indent = line.substring(0, line.length() - line.stripLeading().length());
    return new Table(indent, header, aligns, rows);
  }

  private static List<Align> parseDelimiter(String line) {
    List<String> cells = splitRow(line);
    if (cells == null || cells.isEmpty())
      return null;
    List<Align> aligns = new ArrayList<>();
    for (String cell : cells) {
      if (!DELIMITER_CELL.matcher(cell).matches())
        return null;
      boolean left = cell.startsWith(":");
      boolean right = cell.endsWith(":");
      aligns.add(left && right ? Align.CENTER : left ? Align.LEFT : right ? Align.RIGHT : Align.NONE);
    }
    return aligns;
  }

  /** Returns the trimmed cells, or null if the line has no unescaped pipe. */
  private static List<String> splitRow(String line) {
    String s = line.strip();
    List<String> cells = new ArrayList<>();
    StringBuilder cell = new StringBuilder();
    boolean separated = false;
    boolean endsWithSeparator = false;
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      if (c == '\\' && i + 1 < s.length() && s.charAt(i + 1) == '|') {
        cell.append("\\|");
        i++;
      } else if (c == '|') {
        separated = true;
        endsWithSeparator = i == s.length() - 1;
        cells.add(cell.toString().strip());
        cell.setLength(0);
      } else {
        cell.append(c);
      }
    }
    if (!separated)
      return null;
    if (!endsWithSeparator)
      cells.add(cell.toString().strip());
    if (s.startsWith("|"))
      cells.remove(0);
    return cells;
  }

  private static List<String> formatTable(Table table) {
    int columns = table.columns();
    int[] widths = new int[columns];
    for (int c = 0; c < columns; c++) {
      int width = Math.max(MIN_WIDTH, width(table.cell(table.header(), c)));
      for (List<String> row : table.rows())
        width = Math.max(width, width(table.cell(row, c)));
      widths[c] = width;
    }

    List<String> out = new ArrayList<>();
    out.add(formatRow(table, table.header(), widths));
    StringBuilder delimiter = new StringBuilder(table.indent()).append('|');
    for (int c = 0; c < columns; c++)
      delimiter.append(' ').append(delimiterCell(table.align(c), widths[c])).append(" |");
    out.add(delimiter.toString());
    for (List<String> row : table.rows())
      out.add(formatRow(table, row, widths));
    return out;
  }

  private static String formatRow(Table table, List<String> row, int[] widths) {
    StringBuilder sb = new StringBuilder(table.indent()).append('|');
    for (int c = 0; c < widths.length; c++)
      sb.append(' ').append(pad(table.cell(row, c), widths[c], table.align(c))).append(" |");
    return sb.toString();
  }

  private static String delimiterCell(Align align, int width) {
    return switch (align) {
      case LEFT -> ":" + "-".repeat(width - 1);
      case RIGHT -> "-".repeat(width - 1) + ":";
      case CENTER -> ":" + "-".repeat(width - 2) + ":";
      case NONE -> "-".repeat(width);
    };
  }

  private static String pad(String cell, int width, Align align) {
    int extra = width - width(cell);
    return switch (align) {
      case RIGHT -> " ".repeat(extra) + cell;
      case CENTER -> " ".repeat(extra / 2) + cell + " ".repeat(extra - extra / 2);
      default -> cell + " ".repeat(extra);
    };
  }

  private static int width(String s) {
    return s.codePointCount(0, s.length());
  }

  private static List<String> listTable(Table table) {
    int columns = table.columns();
    List<String> out = new ArrayList<>();
    for (List<String> row : table.rows()) {
      List<String> details = new ArrayList<>();
      for (int c = 1; c < columns; c++) {
        String value = unescape(table.cell(row, c));
        if (!value.isEmpty())
          details.add(label(table, c) + ": " + value);
      }
      String first = unescape(table.cell(row, 0));
      String title;
      if (first.isEmpty())
        title = details.isEmpty() ? null : details.remove(0);
      else
        title = details.isEmpty() ? first : "**" + first + "**";
      if (title == null)
        continue;
      out.add(table.indent() + "- " + title);
      for (String detail : details)
        out.add(table.indent() + "  - " + detail);
    }
    return out;
  }

  private static String label(Table table, int column) {
    String label = unescape(table.cell(table.header(), column));
    return label.isEmpty() ? "Column " + (column + 1) : label;
  }

  private static String unescape(String cell) {
    return cell.replace("\\|", "|");
  }
}
