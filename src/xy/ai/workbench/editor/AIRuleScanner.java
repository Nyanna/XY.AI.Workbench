package xy.ai.workbench.editor;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import org.eclipse.jface.text.IDocument;
import org.eclipse.jface.text.TextAttribute;
import org.eclipse.jface.text.rules.IRule;
import org.eclipse.jface.text.rules.IToken;
import org.eclipse.jface.text.rules.ITokenScanner;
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
import xy.ai.workbench.editor.mdast.MarkdownDocument;
import xy.ai.workbench.editor.mdast.nodes.AbstractNode;
import xy.ai.workbench.editor.mdast.nodes.Elements;
import xy.ai.workbench.editor.mdast.nodes.Node;

/**
 * AST optimized token scanner: instead of trying every markdown rule at every
 * doc position, the scanner walks the region of the markdown AST
 * ({@link MarkdownDocument}) that overlaps the requested range and, for every
 * node, only applies the (small) subset of rules that is configured for that
 * node's own text. Text that belongs to a child node is only scanned once,
 * using the rules assigned to that child - never using the rules of an
 * ancestor. This way the changed/requested region is scanned exactly once,
 * split into disjoint sub-regions each processed with only the rules that are
 * allowed there.
 */
public class AIRuleScanner implements ITokenScanner {
  public static final TextAttribute DEFAULT_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_WIDGET_FOREGROUND), null, SWT.NONE);
  private static final TextAttribute USER_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(230, 230, 230)), SWT.BOLD);
  private static final TextAttribute AGENT_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(200, 200, 255)), SWT.BOLD);
  private static final TextAttribute BLUE_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(100, 100, 255)), null, SWT.NONE);
  private static final TextAttribute GREY_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(150, 150, 150)), null, SWT.NONE);
  private static final TextAttribute COMMENT_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(200, 200, 200)), null, SWT.NONE);
  private static final TextAttribute COMMENT_DARK_ATTR = new TextAttribute(new Color(Display.getCurrent(), new RGB(130, 130, 130)), null, SWT.NONE);
  private static final TextAttribute COMMENT_WARN = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), Display.getCurrent().getSystemColor(SWT.COLOR_YELLOW), SWT.BOLD);
  private static final TextAttribute SPACER_ATTR = new TextAttribute(Display.getCurrent().getSystemColor(SWT.COLOR_BLACK), new Color(Display.getCurrent(), new RGB(200, 200, 200)), SWT.BOLD);
  /**
   * Token used to reset styling of regions for which no rule is configured.
   */
  private static final IToken RESET_TOKEN = new Token(null);
  private final Map<AbstractNode, RuleBasedScanner> scannerByNode = new IdentityHashMap<>();
  private final Map<RuleBasedScanner, IRule[]> ruleCache = new IdentityHashMap<>();
  private final RuleBasedScanner fallbackScanner = new RuleBasedScanner();
  private final List<TokenRun> pieces = new ArrayList<>();
  private EditorManager updateManager;
  private int pieceIndex;
  private int tokenOffset;
  private int tokenLength;

  public void setUpdateManager(EditorManager updateManager) {
    this.updateManager = updateManager;
  }

  public void init(Font basefont) {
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
    register(Elements.Agent.THINKING_META, new PrefixLineRule(EditorInterface.THINKING_META, commentToken, 5000));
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
    
    // fallback (used while no AST is available
    List<IRule> all = new ArrayList<>();
    for (RuleBasedScanner s : scannerByNode.values()) for (IRule r : ruleCache.getOrDefault(s, new IRule[0])) all.add(r);
    IRule[] allRules = all.toArray(new IRule[0]);
    fallbackScanner.setRules(allRules);
    ruleCache.put(fallbackScanner, allRules);
  }

  private void register(AbstractNode node, IRule... rules) {
    RuleBasedScanner scanner = new RuleBasedScanner();
    scanner.setRules(rules);
    scannerByNode.put(node, scanner);
    ruleCache.put(scanner, rules);
  }

  private void applyDocumentBounds(RuleBasedScanner scanner, IDocument document, int start, int end) {
    IRule[] rules = ruleCache.get(scanner);
    if (rules == null)
      return;
    boolean atDocStart = start == 0;
    boolean atDocEnd = end == document.getLength();
    for (IRule rule : rules) if (rule instanceof AbstractRule abstractRule)
      abstractRule.setDocumentBounds(atDocStart, atDocEnd);
  }

  @Override
  public void setRange(IDocument document, int offset, int length) {
    pieces.clear();
    pieceIndex = 0;
    tokenOffset = offset;
    tokenLength = 0;
    if (length <= 0)
      return;
    MarkdownDocument ast = updateManager.getAst();
    if (ast == null) {
      scanFlat(fallbackScanner, document, offset, offset + length);
      return;
    }
    Node governing = ast.find(offset, offset + length).getNode();
    collect(document, governing, offset, offset + length);
  }

  /**
   * Walks the subtree of {@code node} that overlaps [lo, hi), emitting rule
   * matches for the node's own text (the "gaps" between its children) and
   * recursing into every overlapping child using the child's own rules. Every
   * character of [lo, hi) is visited exactly once.
   */
  private void collect(IDocument document, Node node, int lo, int hi) {
    int cursor = Math.max(node.getOffset(), lo);
    for (Node child : node.children) {
      int cs = child.getOffset();
      int ce = child.getEndOffset();
      if (ce <= lo || cs >= hi)
        // no overlap with requested range
        continue;
      if (cursor < cs)
        scanGap(document, node.instance, cursor, Math.min(cs, hi));
      collect(document, child, lo, hi);
      cursor = ce;
    }
    int nodeEnd = Math.min(node.getEndOffset(), hi);
    if (cursor < nodeEnd)
      scanGap(document, node.instance, cursor, nodeEnd);
  }

  private void scanGap(IDocument document, AbstractNode type, int start, int end) {
    if (start >= end)
      return;
    RuleBasedScanner scanner = scannerByNode.get(type);
    if (scanner == null) {
      appendToken(start, end - start, RESET_TOKEN);
      return;
    }
    applyDocumentBounds(scanner, document, start, end);
    int widenedEnd = Math.min(document.getLength(), end + 1);
    scanner.setRange(document, start, widenedEnd - start);
    while (true) {
      IToken token = scanner.nextToken();
      if (token.isEOF())
        break;
      int off = scanner.getTokenOffset();
      int len = scanner.getTokenLength();
      if (off >= end)
        break;
      if (off + len > end)
        len = end - off;
      if (len <= 0)
        continue;
      appendToken(off, len, token);
    }
  }

  private void scanFlat(RuleBasedScanner scanner, IDocument document, int lo, int hi) {
    applyDocumentBounds(scanner, document, lo, hi);
    scanner.setRange(document, lo, hi - lo);
    while (true) {
      IToken token = scanner.nextToken();
      if (token.isEOF())
        break;
      appendToken(scanner.getTokenOffset(), scanner.getTokenLength(), token);
    }
  }

  private void appendToken(int offset, int length, IToken token) {
    if (length <= 0)
      return;
    // Ranges arrive in document order; only the last run can adjoin this token.
    if (!pieces.isEmpty()) {
      TokenRun last = pieces.get(pieces.size() - 1);
      if (last.token == token && last.offset + last.length == offset) {
        last.length += length;
        return;
      }
    }
    pieces.add(new TokenRun(offset, length, token));
  }

  private static final class TokenRun {
    final int offset;
    int length;
    final IToken token;

    TokenRun(int offset, int length, IToken token) {
      this.offset = offset;
      this.length = length;
      this.token = token;
    }
  }

  @Override
  public IToken nextToken() {
    if (pieceIndex >= pieces.size())
      return Token.EOF;
    TokenRun piece = pieces.get(pieceIndex++);
    tokenOffset = piece.offset;
    tokenLength = piece.length;
    return piece.token;
  }

  @Override
  public int getTokenOffset() {
    return tokenOffset;
  }

  @Override
  public int getTokenLength() {
    return tokenLength;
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
