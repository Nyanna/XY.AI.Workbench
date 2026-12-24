package xy.ai.conscious.core;

public class Tools {
	private static String toolList = //
			"ask_user,list,tools,ast_retrieve,ast_edit,run_command,js_script," // top
					+ "file_stats,read_file,grep,search,rag," // retrieve
					+ "write,move,edit_marks,edit_line,edit_block,edit_lines," // edit tools
					+ "ast,ast_read,ast_find,ast_outline,ast_create,ast_delete,ast_edit_block,ast_edit_marks,ast_insert,ast_replace,ast_validate, ast_script," // python ast
					+ "bash,python," // scripting
					+ "markdown,markdown_format," // Dynamic code tools
					+ "colgrep,exa," // research cpabilities
					+ "context7_libraries,context7_documentation," // specialised research
					+ "openalex_search,openalex_semantic_search,openalex_work," + "edit_chars," // seldom used
					+ "agt_python,agt_markdown,agt_web_research,agt_github_research," // subagents
					+ "github_get_file,github_get_tree,github_search_code,github_search_commits," // special github
					+ "github_search_repos,github_issue_read,github_list_issues,github_search_issues";
	public static String[] ALL = toolList.split(",");
}
