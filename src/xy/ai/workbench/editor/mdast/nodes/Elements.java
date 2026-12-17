package xy.ai.workbench.editor.mdast.nodes;

import java.util.stream.Stream;

import xy.ai.conscious.commands.AnswerCommand;
import xy.ai.conscious.commands.CallCommand;
import xy.ai.conscious.connector.claudecode.ProtocolParser;
import xy.ai.conscious.core.IEditorInterface;
import xy.ai.conscious.model.AIAnswer;
import xy.ai.workbench.EditorInterface;

/*
 * Sorting must be inverted, root on bottom contains all 
 */
public class Elements {
	public static final AbstractNode[] NONE = new AbstractNode[0];

	public static class Basics {
		public static final ScriptBlock SCRIPTBLOCK = new ScriptBlock();
		public static final LineCommentBlock LINE_COMMENT = new LineCommentBlock(IEditorInterface.LINE_COMMENT);
		public static final Paragraph PARAGRAPH = new Paragraph(NONE); // replaced later
		public static final AbstractNode[] ALL = of(SCRIPTBLOCK, LINE_COMMENT, PARAGRAPH);
	}

	public static class Headings {
		public static final HeadingSection[] HEADINGS = new HeadingSection[HeadingSection.MAX_ORDER];
		static {
			for (int i = 0; i < HEADINGS.length; i++)
				HEADINGS[i] = new HeadingSection(HeadingSection.MAX_ORDER - i, NONE, HEADINGS); // None will be replaced

			for (int i = 0; i < HEADINGS.length; i++) {
				AbstractNode[] childNodes = new AbstractNode[i];
				for (int j = 0; j < i; j++)
					childNodes[j] = HEADINGS[j];

				HEADINGS[i].childNodes = concat( //
						childNodes, //
						of( //
								Basics.SCRIPTBLOCK, //
								Basics.LINE_COMMENT, //
								Basics.PARAGRAPH //
						));
			}
		}
	}

	public static class Agent {
		public static final PrefixBlock THINKING_META = new PrefixBlock(EditorInterface.THINKING_META, false);
		public static final LineSection THINKING = new LineSection(EditorInterface.THINKING, false,
				of(Basics.PARAGRAPH), of(NONE));
		public static final LineSection TEXT = new LineSection(EditorInterface.TEXT, false, of(Basics.PARAGRAPH),
				of(NONE)); // replaced
		public static final PrefixBlock REASONING_TOKEN = new PrefixBlock(ProtocolParser.REASONING_TOKEN, false);
		public static final PrefixBlock TOKEN_STATS = new PrefixBlock(ProtocolParser.TOKEN_STATS, false);
		public static final PrefixBlock SYSTEM_INIT = new PrefixBlock(ProtocolParser.SYSTEM_INIT, false);
		public static final LinePrefixSection RESULT = new LinePrefixSection(AIAnswer.RESULT, false,
				of(Basics.LINE_COMMENT, THINKING, THINKING_META, Basics.PARAGRAPH), of(NONE));
		public static final AbstractNode[] ALL = of(THINKING_META, THINKING, TEXT, REASONING_TOKEN,
				TOKEN_STATS, SYSTEM_INIT, RESULT);
	}

	public static class Tools {
		public static final PrefixBlock ANSWER = new PrefixBlock(AnswerCommand.CMD_ANSWER, true);
		public static final PrefixBlock CALL = new PrefixBlock(CallCommand.CMD_CALL, true);
		public static final LineSection CONTROL_REQUEST = new LineSection(EditorInterface.CONTROL_REQUEST, false, of(//
				ANSWER, //
				Basics.SCRIPTBLOCK), //
				NONE// replaced later
		);
		public static final LineSection TOOLUSE = new LineSection(EditorInterface.TOOLUSE, false, of(//
				CALL, //
				Basics.SCRIPTBLOCK), //
				NONE// replaced later
		);
		public static final LineSection TOOLRESULT = new LineSection(EditorInterface.TOOLRESULT, false, of(//
				Basics.SCRIPTBLOCK), //
				NONE// replaced later
		);
		public static final AbstractNode[] ALL = of(CONTROL_REQUEST, TOOLUSE, TOOLRESULT);
	}

	public static class Page {
		private static final AbstractNode[] PAGE_ELEMENTS = concat( //
				Headings.HEADINGS, //
				of(//
						Basics.PARAGRAPH //
				));
		public static final PageSection PAGE = new PageSection(PAGE_ELEMENTS);
		static {
			for (int i = 0; i < Headings.HEADINGS.length; i++)
				Headings.HEADINGS[i].terminals = concat( //
						of(PAGE), //
						Tools.ALL, //
						Agent.ALL);
		}
	}

	public static class Chat {
		private static final AbstractNode[] USER_ELEMENTS = concat( //
				Headings.HEADINGS, //
				of( //
						Basics.SCRIPTBLOCK, //
						Basics.LINE_COMMENT, //
						Page.PAGE, //
						Basics.PARAGRAPH //
				));

		public static final LineSection USER = new LineSection(EditorInterface.USER, true, USER_ELEMENTS, //
				NONE); // later replaced

		private static final AbstractNode[] AGENT_ONLY = of( //
				Tools.CONTROL_REQUEST, //
				Agent.THINKING_META, //
				Agent.THINKING, //
				Agent.TEXT, //
				Tools.TOOLUSE, //
				Tools.TOOLRESULT, //
				Agent.REASONING_TOKEN, //
				Agent.TOKEN_STATS, //
				Agent.SYSTEM_INIT, //
				Agent.RESULT //
		);
		private static final AbstractNode[] AGENT_ELEMENTS = concat( //
				AGENT_ONLY, //
				USER_ELEMENTS //
		);
		public static final LineSection AGENT = new LineSection(EditorInterface.AGENT, false, AGENT_ELEMENTS, of(USER));
		public static final AbstractNode[] ALL = of(USER, AGENT);

		static {
			USER.terminalNodes = of(AGENT);
			Agent.THINKING.terminalNodes = AGENT_ONLY;
			Agent.TEXT.terminalNodes = AGENT_ONLY;
			Agent.RESULT.terminalNodes = of(//
						Tools.CONTROL_REQUEST,
						Tools.TOOLUSE,
						Agent.RESULT
					);
			Tools.CONTROL_REQUEST.terminalNodes = concat(//
					of(USER, AGENT, //
							Tools.CONTROL_REQUEST //
					), //
					Headings.HEADINGS, //
					of(Agent.THINKING, //
							Agent.TEXT, //
							Tools.TOOLUSE, //
							Tools.TOOLRESULT, //
							Agent.REASONING_TOKEN, //
							Agent.TOKEN_STATS, //
							Agent.SYSTEM_INIT, //
							Agent.RESULT, //
							Basics.PARAGRAPH //
					));
			Tools.TOOLUSE.terminalNodes = concat(//
					of(USER, AGENT, //
							Tools.TOOLUSE //
					), //
					Headings.HEADINGS, //
					of(Agent.THINKING, //
							Agent.TEXT, //
							Tools.CONTROL_REQUEST, //
							Tools.TOOLRESULT, //
							Agent.REASONING_TOKEN, //
							Agent.TOKEN_STATS, //
							Agent.SYSTEM_INIT, //
							Agent.RESULT, //
							Basics.PARAGRAPH //
					));
			Tools.TOOLRESULT.terminalNodes = concat(//
					of(USER, AGENT, //
							Tools.TOOLRESULT //
					), //
					Headings.HEADINGS, //
					of(Agent.THINKING, //
							Agent.TEXT, //
							Tools.CONTROL_REQUEST, //
							Tools.TOOLUSE, //
							Tools.CONTROL_REQUEST, //
							Agent.REASONING_TOKEN, //
							Agent.TOKEN_STATS, //
							Agent.SYSTEM_INIT, //
							Agent.RESULT, //
							Basics.PARAGRAPH //
					));
		}
	}

	public static class Roots {
		private static final AbstractNode[] ROOT_ELEMENTS = concat( //
				of(Page.PAGE), //
				Headings.HEADINGS, //
				Chat.ALL, //
				Agent.ALL, //
				Tools.ALL, //
				Basics.ALL //
		);

		public static final Root ROOT = new Root(ROOT_ELEMENTS);

		static {
			// all execpt itself
			Basics.PARAGRAPH.terminals = Stream.of(ROOT_ELEMENTS).filter(e -> e != Basics.PARAGRAPH)
					.toArray(AbstractNode[]::new);
		}

	}

	public static final Root ROOT = Roots.ROOT;

	private static AbstractNode[] of(AbstractNode... nodes) {
		return nodes;
	}

	private static AbstractNode[] concat(AbstractNode[]... s) {
		Stream<AbstractNode> ss = Stream.of(s[0]);
		for (int i = 1; i < s.length; i++)
			ss = Stream.concat(ss, Stream.of(s[i]));
		return ss.toArray(AbstractNode[]::new);
	}
}
