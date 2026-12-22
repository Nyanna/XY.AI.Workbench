package xy.ai.workbench.editor;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.TextAttribute;
import org.eclipse.jface.text.rules.IRule;
import org.eclipse.jface.text.rules.IToken;
import org.eclipse.jface.text.rules.RuleBasedScanner;
import org.eclipse.jface.text.rules.Token;
import org.eclipse.swt.SWT;
import org.eclipse.swt.graphics.Color;
import org.eclipse.swt.graphics.Font;
import org.eclipse.swt.graphics.FontData;
import org.eclipse.swt.graphics.RGB;
import org.eclipse.swt.widgets.Display;
import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.connector.claudecode.ProtocolParser;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.workbench.EditorInterface;
import xy.ai.workbench.editor.md.AbstractRule;
import xy.ai.workbench.editor.md.BlockRule;
import xy.ai.workbench.editor.md.EmphasisRule;
import xy.ai.workbench.editor.md.HeaderRule;
import xy.ai.workbench.editor.md.LineMatchRule;
import xy.ai.workbench.editor.md.LinkRule;
import xy.ai.workbench.editor.md.ListRule;
import xy.ai.workbench.editor.md.PrefixLineRule;
import xy.ai.workbench.editor.mdast.nodes.AbstractNode;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;
import org.eclipse.jface.text.Document;
import org.eclipse.jface.text.BadLocationException;

final class AIRuleScanner {
  private static final TextAttribute USER_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(230, 230, 230)), SWT.BOLD);
  private static final TextAttribute AGENT_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(200, 200, 255)), SWT.BOLD);
  private static final TextAttribute BLUE_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(100, 100, 255)), null, SWT.NONE);
  private static final TextAttribute GREY_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(150, 150, 150)), null, SWT.NONE);
  private static final TextAttribute COMMENT_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(200, 200, 200)), null, SWT.NONE);
  private static final TextAttribute COMMENT_DARK_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(130, 130, 130)), null, SWT.NONE);
  private static final TextAttribute COMMENT_WARN = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), Display.getCurrent().getSystemColor(SWT.COLOR_YELLOW), SWT.BOLD);
  private static final TextAttribute SPACER_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(200, 200, 200)), SWT.BOLD);
  private final Map<AbstractNode, RuleBasedScanner> scannerByNode = new IdentityHashMap<>();
  private final Map<RuleBasedScanner, IRule[]> ruleCache = new IdentityHashMap<>();

  AIRuleScanner(Font basefont) {
    Color c = Display.getCurrent().getSystemColor(SWT.COLOR_WIDGET_FOREGROUND);
    IToken userToken = new Token(USER_ATTR);
    IToken agentToken = new Token(AGENT_ATTR);
    IToken blueToken = new Token(BLUE_ATTR);
    IToken greyToken = new Token(GREY_ATTR);
    IToken commentToken = new Token(COMMENT_ATTR);
    IToken commentDarkToken = new Token(COMMENT_DARK_ATTR);
    IToken commentWarn = new Token(COMMENT_WARN);
    IToken spacerToken = new Token(SPACER_ATTR);
    IToken normal = new Token(new TextAttribute(c, null, SWT.NORMAL));
    IToken bold = new Token(new TextAttribute(c, null, SWT.BOLD));
    IToken italic = new Token(new TextAttribute(c, null, SWT.ITALIC));
    IToken bolditalic = new Token(new TextAttribute(c, null, SWT.BOLD | SWT.ITALIC));
    IToken underline = new Token(new TextAttribute(c, null, TextAttribute.UNDERLINE));
    IRule commentRule = new BlockRule("<!--", "-->", normal);
    // section: Root - only html comments may appear directly at the root
    register(Elements.ROOT, commentRule);
    // section: headings - the marker/title line and setext-style headers
    Font[] headingFonts = getOrCreateFonts(basefont.getFontData()[0]);
    String[] headingPrefixes = { "###### ", "##### ", "#### ", "### ", "## ", "# " };
    HeaderRule headerRule = new HeaderRule(new Token(new TextAttribute(c, null, SWT.BOLD)));
    for (int i = 0; i < Elements.Headings.HEADINGS.length; i++) {
      IToken headingToken = new Token(new TextAttribute(c, null, SWT.BOLD, headingFonts[i]));
      register(Elements.Headings.HEADINGS[i], new PrefixLineRule(headingPrefixes[i], headingToken), headerRule);
    }
    // section: page separator
    register(Elements.Page.PAGE, new PrefixLineRule("***", spacerToken));
    // section: chat line markers, each only valid for its own element
    register(Elements.Chat.USER, new LineMatchRule(EditorInterface.USER, userToken));
    register(Elements.Chat.AGENT, new LineMatchRule(EditorInterface.AGENT, agentToken));
    register(Elements.Tools.CONTROL_REQUEST, new LineMatchRule(EditorInterface.CONTROL_REQUEST, agentToken));
    // block: protocol prefix lines, each tied 1:1 to its own AST element
    register(Elements.Agent.THINKING_META, new PrefixLineRule(EditorInterface.THINKING_META, commentToken, 10000));
    register(Elements.Agent.THINKING, new PrefixLineRule(EditorInterface.THINKING, agentToken));
    register(Elements.Agent.TEXT, new PrefixLineRule(EditorInterface.TEXT, agentToken));
    register(Elements.Tools.TOOLUSE, new PrefixLineRule(EditorInterface.TOOLUSE, agentToken));
    register(Elements.Tools.TOOLRESULT, new PrefixLineRule(EditorInterface.TOOLRESULT, agentToken));
    register(Elements.Tools.ANSWER, new PrefixLineRule(AnswerCommand.CMD_ANSWER, commentDarkToken));
    register(Elements.Tools.CALL, new PrefixLineRule(CallCommand.CMD_CALL, commentDarkToken));
    register(Elements.Agent.REASONING_TOKEN, new PrefixLineRule(ProtocolParser.REASONING_TOKEN, commentDarkToken));
    register(Elements.Agent.TOKEN_STATS, new PrefixLineRule(ProtocolParser.TOKEN_STATS, commentDarkToken));
    register(Elements.Agent.SYSTEM_INIT, new PrefixLineRule(ProtocolParser.SYSTEM_INIT, agentToken));
    register(Elements.Agent.RESULT, new PrefixLineRule(AIAnswer.RESULT, agentToken));
    register(Elements.Basics.LINE_COMMENT, new PrefixLineRule(IEditorInterface.LINE_COMMENT + " warning:", commentWarn), new PrefixLineRule(IEditorInterface.LINE_COMMENT, commentToken));
    // block: fenced code, only valid inside a ScriptBlock
    register(Elements.Basics.SCRIPTBLOCK, new BlockRule("```", "```", blueToken));
    // section: paragraph - lists, emphasis, links and quote/glossary prefixes
    List<IRule> rules = new ArrayList<>();
    rules.add(commentRule);
    // glossary syntax
    rules.add(new PrefixLineRule(": ", italic));
    // citation syntax
    rules.add(new PrefixLineRule("> ", italic));
    rules.add(new ListRule(bold));
    rules.add(new EmphasisRule("***", bolditalic));
    rules.add(new EmphasisRule("**", bold));
    rules.add(new EmphasisRule("*", italic));
    rules.add(new EmphasisRule("$", italic));
    // file or variable
    rules.add(new EmphasisRule("`", blueToken));
    // literally
    rules.add(new EmphasisRule("„", "\"", greyToken));
    // literally
    rules.add(new EmphasisRule("\"", greyToken));
    // literally
    rules.add(new EmphasisRule("'", greyToken));
    // literally
    rules.add(new EmphasisRule("»", "«", greyToken));
    // literally
    rules.add(new EmphasisRule("›", "‹", greyToken));
    rules.add(new PrefixLineRule("---", spacerToken));
    rules.add(new LinkRule(underline));
    register(Elements.Basics.PARAGRAPH, rules.toArray(new IRule[0]));
  }

  private void register(AbstractNode node, IRule... rules) {
    RuleBasedScanner scanner = new RuleBasedScanner();
    scanner.setRules(rules);
    scannerByNode.put(node, scanner);
    ruleCache.put(scanner, rules);
  }

  private record Gap(AbstractNode type, int start, int end) {
  }

  private record Slice(Gap gap, int textOffset, int textLength) {
  }

  record ScanPlan(String text, int documentLength, int start, int end, List<Slice> slices) {
  }

  /**
   * Called on the UI thread after the document's incremental AST has caught up.
   */
  ScanPlan snapshot(IDocument document, Node root, int start, int end, int budget) throws BadLocationException {
    int length = document.getLength();
    List<Gap> gaps = new ArrayList<>();
    collect(root, root.getOffset(), start, end, gaps);
    List<Slice> slices = new ArrayList<>();
    StringBuilder text = new StringBuilder();
    for (Gap gap : gaps) {
      int size = gap.end() - gap.start();
      int remaining = budget - text.length();
      if (size > remaining)
        // An oversized rule area gets default styling, not a partial scan.
        continue;
      // Some existing rules consume the LF at the closing boundary. Keep that
      // delimiter when present, but don't scan into the adjacent AST rule area.
      if (gap.end() < length && document.getChar(gap.end()) == '\n') {
        if (size == remaining)
          continue;
        size++;
      }
      slices.add(new Slice(gap, text.length(), size));
      text.append(document.get(gap.start(), size));
    }
    return new ScanPlan(text.toString(), length, start, end, List.copyOf(slices));
  }

  private void addGap(AbstractNode type, int lo, int hi, int start, int end, List<Gap> gaps) {
    if (lo < hi && lo < end && hi > start && scannerByNode.containsKey(type))
      gaps.add(new Gap(type, lo, hi));
  }

  /**
   * Uses only private scanner/rule state and an immutable plan, never the live document.
   */
  List<TokenRun> scan(ScanPlan plan) {
    IDocument snapshot = new Document(plan.text());
    List<TokenRun> runs = new ArrayList<>();
    for (Slice slice : plan.slices()) {
      Gap gap = slice.gap();
      RuleBasedScanner scanner = scannerByNode.get(gap.type());
      for (IRule rule : ruleCache.get(scanner)) if (rule instanceof AbstractRule abstractRule)
        abstractRule.setDocumentBounds(gap.start() == 0, gap.end() == plan.documentLength());
      scanner.setRange(snapshot, slice.textOffset(), slice.textLength());
      for (IToken token = scanner.nextToken(); !token.isEOF(); token = scanner.nextToken()) {
        int offset = gap.start() + (scanner.getTokenOffset() - slice.textOffset());
        if (offset >= gap.end() || offset >= plan.end())
          break;
        int lo = Math.max(offset, plan.start());
        int hi = Math.min(Math.min(offset + scanner.getTokenLength(), gap.end()), plan.end());
        if (lo < hi && !token.isUndefined())
          appendToken(runs, lo, hi, token);
      }
    }
    return List.copyOf(runs);
  }

  private void collect(Node node, int offset, int start, int end, List<Gap> gaps) {
    int nodeEnd = offset + node.length();
    if (nodeEnd <= start || offset >= end)
      return;
    // Children have ordered offsets relative to their parent. Skip the offscreen prefix.
    var children = node.children;
    int low = 0, high = children.size();
    while (low < high) {
      int mid = (low + high) >>> 1;
      if (offset + children.get(mid).end <= start)
        low = mid + 1;
      else
        high = mid;
    }
    int cursor = low == 0 ? offset : offset + children.get(low - 1).end;
    for (int i = low; i < children.size(); i++) {
      Node child = children.get(i);
      int childStart = offset + child.start;
      addGap(node.instance, cursor, childStart, start, end, gaps);
      if (childStart >= end)
        return;
      collect(child, childStart, start, end, gaps);
      cursor = offset + child.end;
    }
    addGap(node.instance, cursor, nodeEnd, start, end, gaps);
  }

  private static void appendToken(List<TokenRun> runs, int start, int end, IToken token) {
    if (!runs.isEmpty()) {
      int index = runs.size() - 1;
      TokenRun last = runs.get(index);
      if (last.token() == token && last.end() == start) {
        runs.set(index, new TokenRun(last.start(), end, token));
        return;
      }
    }
    runs.add(new TokenRun(start, end, token));
  }

  record TokenRun(int start, int end, IToken token) {
  }
  private static Font[] cachedFonts;

  private Font[] getOrCreateFonts(FontData fdata) {
    if (cachedFonts != null)
      return cachedFonts;
    int count = 6;
    Font[] fonts = new Font[count];
    Display display = Display.getDefault();
    for (int i = 0; i < count; i++) fonts[i] = new Font(display, new FontData(fdata.getName(), fdata.getHeight() + (i * 2), fdata.getStyle() | SWT.BOLD));
    return cachedFonts = fonts;
  }
}
