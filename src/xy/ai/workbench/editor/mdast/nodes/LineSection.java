package xy.ai.workbench.editor.mdast.nodes;

public class LineSection extends LinePrefixSection {

	LineSection(String marker, boolean spellcheck, AbstractNode[] childNodes, AbstractNode[] terminalNodes) {
		super(marker + "\n", spellcheck, childNodes, terminalNodes);
	}
}
