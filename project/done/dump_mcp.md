Führe eine arxiv query aus und dumpe das Ergebnis in eine Datei in `/home/user/xyan/xy.ai.workbench/project`.
SystemInit:  id=27d4b6a1-eacc-49a5-9487-12f2c237d205, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 37
Control Request:
```yaml
id: 3796-24-0
tool: mcp_search
arguments:
  items:
  - root: /home/user/xyan/xy.ai.workbench
    id: arxiv
  reason: Find an arxiv MCP function configured in the project's commands.json
```
/answer 3796-24-0 allow
Control Request:
```yaml
id: 3796-25-24
result:
  structuredContent:
    results:
    - root: /home/user/xyan/xy.ai.workbench
      id: arxiv
      functions:
      - name: arxiv/queryArticles
        docstring: Query Articles
      - name: arxiv/queryArticlesPost
        docstring: Query Articles Via Post
```
/answer 3796-25-24 allow
Control Request:
```yaml
id: 3796-26-0
tool: mcp_usage
arguments:
  items:
  - root: /home/user/xyan/xy.ai.workbench
    name: arxiv/queryArticles
  reason: Get input schema of arxiv/queryArticles
```
/answer 3796-26-0 allow
Control Request:
```yaml
id: 3796-27-26
result:
  structuredContent:
    results:
    - root: /home/user/xyan/xy.ai.workbench
      name: arxiv/queryArticles
      description: |-
        Query Articles

        Execute a search query and/or ID lookup against arXiv. Supports field
        prefixes (ti, au, abs, co, jr, cat, rn, id, all), boolean operators
        (AND, OR, ANDNOT), phrase grouping, and date-range filters on
        `submittedDate` and `lastUpdatedDate`. Responses are Atom 1.0 XML.
      input_schema:
        type: object
        properties:
          search_query:
            type: string
            description: |
              Search expression using field prefixes and boolean operators.
              Example: `cat:cs.AI AND ti:transformer`.
          id_list:
            type: string
            description: |
              Comma-separated list of arXiv identifiers to retrieve. May be
              combined with `search_query` to filter the named IDs by the query.
          start:
            type: integer
            default: 0
            minimum: 0
            description: Zero-based index of the first returned result.
          max_results:
            type: integer
            default: 10
            minimum: 1
            maximum: 2000
            description: Maximum number of results returned per request (max 2000).
          sortBy:
            type: string
            enum:
            - relevance
            - lastUpdatedDate
            - submittedDate
            default: relevance
            description: Field by which results are sorted.
          sortOrder:
            type: string
            enum:
            - ascending
            - descending
            default: descending
            description: Order in which sorted results are returned.
```
/answer 3796-27-26 allow
ReasoningToken: 87
Control Request:
```yaml
id: 3796-28-0
tool: mcp_call
arguments:
  items:
  - root: /home/user/xyan/xy.ai.workbench
    id: arxiv/queryArticles
    arguments:
      search_query: cat:cs.AI
      max_results: 10
      sortBy: submittedDate
      sortOrder: descending
  reason: Run an arxiv query (latest cs.AI papers); result will be dumped to a file
```
/answer 3796-28-0 allow
Control Request:
```yaml
id: 3796-29-28
result:
  structuredContent:
    results:
    - root: /home/user/xyan/xy.ai.workbench
      id: arxiv/queryArticles
      result_file: /tmp/mcpc-mcp-call-6_ufghfx.txt
      result_file_stats:
        size_bytes: 27226
        lines: 363
        words: 2945
        modified: 2026-12-24T21:38:53.352089+00:00
        words_per_line_avg: 8.11
      warnings:
      - "Result limit of 3000 characters exceeded, saved to `/tmp/mcpc-mcp-call-6_ufghfx.txt`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, ast_outline)."
```
/answer 3796-29-28 allow
ReasoningToken: 164
Control Request:
```yaml
id: 3796-2a-0
tool: ast_edit
arguments:
  move:
  - path: /tmp/mcpc-mcp-call-6_ufghfx.txt
    target: /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
  reason: Move the saved arxiv result file into the project directory
```
/answer 3796-2a-0 allow
Control Request:
```yaml
id: 3796-2b-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/project
    pattern: <title>
    file_include_mask:
    - arxiv_cs.AI_latest.xml
    limit: 3
    intent: check_existence
  reason: Verify the file exists at the target path
```
/answer 3796-2b-0 allow
Control Request:
```yaml
id: 3796-2c-2b
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/project
```
/answer 3796-2c-2b allow
ReasoningToken: 32
Control Request:
```yaml
id: 3796-2d-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/project
    pattern: title|entry
    limit: 5
    intent: check_existence
  outline:
  - /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
  reason: Check the moved file's presence and content with a broader search
```
/answer 3796-2d-0 allow
Control Request:
```yaml
id: 3796-2e-2d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/project
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
        nodes:
        - id: feed
          excert: <feed xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/" xmlns:arxiv="http…
          children:
          - id: feed.id
            excert: <id>
          - id: feed.title
            excert: <title>
          - id: feed.updated
            excert: <updated>
          - id: feed.link
            excert: <link href="https://arxiv.org/api/query?search_query=cat:cs.AI&amp;start=0&amp;…
          - id: feed.opensearch_itemsPerPage
            excert: <opensearch:itemsPerPage>
          - id: feed.opensearch_totalResults
            excert: <opensearch:totalResults>
          - id: feed.opensearch_startIndex
            excert: <opensearch:startIndex>
          - id: feed.entry
            excert: <entry>
            children:
            - id: feed.entry.id
              excert: <id>
            - id: feed.entry.title
              excert: <title>
            - id: feed.entry.updated
              excert: <updated>
            - id: feed.entry.link
              excert: <link href="https://arxiv.org/abs/2612.39769v1" rel="alternate" type="text/html…
            - id: feed.entry.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39769v1" rel="related" type="application…
            - id: feed.entry.summary
              excert: <summary>
            - id: feed.entry.category
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry.category_1
              excert: <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry.category_2
              excert: <category term="cs.CY" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry.published
              excert: <published>
            - id: feed.entry.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.AI"/>
            - id: feed.entry.author
              excert: <author>
            - id: feed.entry.author_1
              excert: <author>
            - id: feed.entry.author_2
              excert: <author>
          - id: feed.entry_1
            excert: <entry>
            children:
            - id: feed.entry_1.id
              excert: <id>
            - id: feed.entry_1.title
              excert: <title>
            - id: feed.entry_1.updated
              excert: <updated>
            - id: feed.entry_1.link
              excert: <link href="https://arxiv.org/abs/2612.39768v1" rel="alternate" type="text/html…
            - id: feed.entry_1.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39768v1" rel="related" type="application…
            - id: feed.entry_1.summary
              excert: <summary>
            - id: feed.entry_1.category
              excert: <category term="cs.RO" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_1.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_1.category_2
              excert: <category term="eess.SY" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_1.published
              excert: <published>
            - id: feed.entry_1.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_1.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.RO"/>
            - id: feed.entry_1.author
              excert: <author>
            - id: feed.entry_1.author_1
              excert: <author>
            - id: feed.entry_1.author_2
              excert: <author>
            - id: feed.entry_1.author_3
              excert: <author>
            - id: feed.entry_1.author_4
              excert: <author>
            - id: feed.entry_1.author_5
              excert: <author>
          - id: feed.entry_2
            excert: <entry>
            children:
            - id: feed.entry_2.id
              excert: <id>
            - id: feed.entry_2.title
              excert: <title>
            - id: feed.entry_2.updated
              excert: <updated>
            - id: feed.entry_2.link
              excert: <link href="https://arxiv.org/abs/2612.39754v1" rel="alternate" type="text/html…
            - id: feed.entry_2.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39754v1" rel="related" type="application…
            - id: feed.entry_2.summary
              excert: <summary>
            - id: feed.entry_2.category
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_2.published
              excert: <published>
            - id: feed.entry_2.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.AI"/>
            - id: feed.entry_2.author
              excert: <author>
            - id: feed.entry_2.author_1
              excert: <author>
            - id: feed.entry_2.author_2
              excert: <author>
          - id: feed.entry_3
            excert: <entry>
            children:
            - id: feed.entry_3.id
              excert: <id>
            - id: feed.entry_3.title
              excert: <title>
            - id: feed.entry_3.updated
              excert: <updated>
            - id: feed.entry_3.link
              excert: <link href="https://arxiv.org/abs/2612.39749v1" rel="alternate" type="text/html…
            - id: feed.entry_3.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39749v1" rel="related" type="application…
            - id: feed.entry_3.summary
              excert: <summary>
            - id: feed.entry_3.category
              excert: <category term="physics.chem-ph" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_3.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_3.published
              excert: <published>
            - id: feed.entry_3.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_3.arxiv_primary_category
              excert: <arxiv:primary_category term="physics.chem-ph"/>
            - id: feed.entry_3.author
              excert: <author>
            - id: feed.entry_3.author_1
              excert: <author>
            - id: feed.entry_3.author_2
              excert: <author>
            - id: feed.entry_3.author_3
              excert: <author>
            - id: feed.entry_3.author_4
              excert: <author>
          - id: feed.entry_4
            excert: <entry>
            children:
            - id: feed.entry_4.id
              excert: <id>
            - id: feed.entry_4.title
              excert: <title>
            - id: feed.entry_4.updated
              excert: <updated>
            - id: feed.entry_4.link
              excert: <link href="https://arxiv.org/abs/2612.39744v1" rel="alternate" type="text/html…
            - id: feed.entry_4.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39744v1" rel="related" type="application…
            - id: feed.entry_4.summary
              excert: <summary>
            - id: feed.entry_4.category
              excert: <category term="cs.RO" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_4.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_4.published
              excert: <published>
            - id: feed.entry_4.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.RO"/>
            - id: feed.entry_4.author
              excert: <author>
            - id: feed.entry_4.author_1
              excert: <author>
            - id: feed.entry_4.author_2
              excert: <author>
            - id: feed.entry_4.author_3
              excert: <author>
          - id: feed.entry_5
            excert: <entry>
            children:
            - id: feed.entry_5.id
              excert: <id>
            - id: feed.entry_5.title
              excert: <title>
            - id: feed.entry_5.updated
              excert: <updated>
            - id: feed.entry_5.link
              excert: <link href="https://arxiv.org/abs/2612.39741v1" rel="alternate" type="text/html…
            - id: feed.entry_5.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39741v1" rel="related" type="application…
            - id: feed.entry_5.summary
              excert: <summary>
            - id: feed.entry_5.category
              excert: <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_5.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_5.category_2
              excert: <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_5.published
              excert: <published>
            - id: feed.entry_5.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_5.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.LG"/>
            - id: feed.entry_5.author
              excert: <author>
            - id: feed.entry_5.author_1
              excert: <author>
            - id: feed.entry_5.author_2
              excert: <author>
            - id: feed.entry_5.author_3
              excert: <author>
            - id: feed.entry_5.author_4
              excert: <author>
            - id: feed.entry_5.author_5
              excert: <author>
            - id: feed.entry_5.author_6
              excert: <author>
            - id: feed.entry_5.author_7
              excert: <author>
          - id: feed.entry_6
            excert: <entry>
            children:
            - id: feed.entry_6.id
              excert: <id>
            - id: feed.entry_6.title
              excert: <title>
            - id: feed.entry_6.updated
              excert: <updated>
            - id: feed.entry_6.link
              excert: <link href="https://arxiv.org/abs/2612.39739v1" rel="alternate" type="text/html…
            - id: feed.entry_6.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39739v1" rel="related" type="application…
            - id: feed.entry_6.summary
              excert: <summary>
            - id: feed.entry_6.category
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_6.category_1
              excert: <category term="cs.CV" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_6.published
              excert: <published>
            - id: feed.entry_6.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_6.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.AI"/>
            - id: feed.entry_6.author
              excert: <author>
            - id: feed.entry_6.author_1
              excert: <author>
            - id: feed.entry_6.author_2
              excert: <author>
            - id: feed.entry_6.author_3
              excert: <author>
            - id: feed.entry_6.author_4
              excert: <author>
            - id: feed.entry_6.author_5
              excert: <author>
            - id: feed.entry_6.author_6
              excert: <author>
            - id: feed.entry_6.author_7
              excert: <author>
            - id: feed.entry_6.author_8
              excert: <author>
            - id: feed.entry_6.author_9
              excert: <author>
            - id: feed.entry_6.author_10
              excert: <author>
            - id: feed.entry_6.author_11
              excert: <author>
            - id: feed.entry_6.author_12
              excert: <author>
            - id: feed.entry_6.author_13
              excert: <author>
          - id: feed.entry_7
            excert: <entry>
            children:
            - id: feed.entry_7.id
              excert: <id>
            - id: feed.entry_7.title
              excert: <title>
            - id: feed.entry_7.updated
              excert: <updated>
            - id: feed.entry_7.link
              excert: <link href="https://arxiv.org/abs/2612.39708v1" rel="alternate" type="text/html…
            - id: feed.entry_7.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39708v1" rel="related" type="application…
            - id: feed.entry_7.summary
              excert: <summary>
            - id: feed.entry_7.category
              excert: <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_7.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_7.category_2
              excert: <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_7.published
              excert: <published>
            - id: feed.entry_7.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_7.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.LG"/>
            - id: feed.entry_7.author
              excert: <author>
          - id: feed.entry_8
            excert: <entry>
            children:
            - id: feed.entry_8.id
              excert: <id>
            - id: feed.entry_8.title
              excert: <title>
            - id: feed.entry_8.updated
              excert: <updated>
            - id: feed.entry_8.link
              excert: <link href="https://arxiv.org/abs/2612.39703v1" rel="alternate" type="text/html…
            - id: feed.entry_8.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39703v1" rel="related" type="application…
            - id: feed.entry_8.summary
              excert: <summary>
            - id: feed.entry_8.category
              excert: <category term="cs.SE" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_8.category_1
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_8.published
              excert: <published>
            - id: feed.entry_8.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.SE"/>
            - id: feed.entry_8.author
              excert: <author>
            - id: feed.entry_8.author_1
              excert: <author>
            - id: feed.entry_8.author_2
              excert: <author>
            - id: feed.entry_8.author_3
              excert: <author>
          - id: feed.entry_9
            excert: <entry>
            children:
            - id: feed.entry_9.id
              excert: <id>
            - id: feed.entry_9.title
              excert: <title>
            - id: feed.entry_9.updated
              excert: <updated>
            - id: feed.entry_9.link
              excert: <link href="https://arxiv.org/abs/2612.39702v1" rel="alternate" type="text/html…
            - id: feed.entry_9.link_1
              excert: <link href="https://arxiv.org/pdf/2612.39702v1" rel="related" type="application…
            - id: feed.entry_9.summary
              excert: <summary>
            - id: feed.entry_9.category
              excert: <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_9.category_1
              excert: <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            - id: feed.entry_9.published
              excert: <published>
            - id: feed.entry_9.arxiv_comment
              excert: <arxiv:comment>
            - id: feed.entry_9.arxiv_primary_category
              excert: <arxiv:primary_category term="cs.AI"/>
            - id: feed.entry_9.author
              excert: <author>
            - id: feed.entry_9.author_1
              excert: <author>
            - id: feed.entry_9.author_2
              excert: <author>
            - id: feed.entry_9.author_3
              excert: <author>
            - id: feed.entry_9.author_4
              excert: <author>
            - id: feed.entry_9.author_5
              excert: <author>
            - id: feed.entry_9.author_6
              excert: <author>
            - id: feed.entry_9.author_7
              excert: <author>
            - id: feed.entry_9.author_8
              excert: <author>
            - id: feed.entry_9.author_9
              excert: <author>
            - id: feed.entry_9.author_10
              excert: <author>
            - id: feed.entry_9.author_11
              excert: <author>
            - id: feed.entry_9.author_12
              excert: <author>
            - id: feed.entry_9.author_13
              excert: <author>
            - id: feed.entry_9.author_14
              excert: <author>
            - id: feed.entry_9.author_15
              excert: <author>
            - id: feed.entry_9.author_16
              excert: <author>
            - id: feed.entry_9.author_17
              excert: <author>
            - id: feed.entry_9.author_18
              excert: <author>
            - id: feed.entry_9.author_19
              excert: <author>
            - id: feed.entry_9.author_20
              excert: <author>
            - id: feed.entry_9.author_21
              excert: <author>
            - id: feed.entry_9.author_22
              excert: <author>
            - id: feed.entry_9.author_23
              excert: <author>
            - id: feed.entry_9.author_24
              excert: <author>
            - id: feed.entry_9.author_25
              excert: <author>
```
/answer 3796-2e-2d allow
Result Stats: id=27d4b6a1-eacc-49a5-9487-12f2c237d205, total: 19056, in: 14, out: 1767, read: 51738, write: 17275, start: 1798148391276, end: 1798148394811, time: 3474, total: 18842, control: 61, recv: 86
Ich habe eine arXiv-Abfrage ausgeführt und das Ergebnis gespeichert. Die Datei liegt unter:

`/home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml`

Die Datei ist ein Atom-XML-Feed mit 10 Einträgen (etwa 27 KB). Ich habe die Struktur geprüft, den Inhalt aber nicht im Einzelnen gelesen.

Du hattest keine Suchanfrage genannt. Deshalb habe ich selbst eine gewählt: `cat:cs.AI`, also die 10 neuesten Einreichungen in cs.AI, absteigend nach Einreichungsdatum sortiert.

Das Tool hat das Ergebnis zuerst in eine temporäre Datei geschrieben. Ich habe diese in den Projektordner verschoben, die temporäre Kopie existiert also nicht mehr.

Wenn du eine andere Anfrage willst, etwa ein Stichwort, einen Autor, mehr Treffer oder ein anderes Format, führe ich sie gern aus und speichere sie neu.


Extrahiere nun alle Summaries in einzelne Dateien.
SystemInit:  id=27d4b6a1-eacc-49a5-9487-12f2c237d205, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 127
Control Request:
```yaml
id: 3796-2f-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
    node_type: summary
  - paths:
    - /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
    regexp: ^<id>http://arxiv.org/abs/
  reason: Read all entry summaries and arXiv IDs from the saved XML to write them to separate files
```
/answer 3796-2f-0 allow
Control Request:
```yaml
id: 3796-30-2f
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
        nodes:
        - id: feed.entry.summary
          type: element
          code: "<summary>Classic psychology experiments are increasingly used to study language-model agents, but agents may already know them from their training data. The usual fix disguises the experiment as a new task, but the agent is still given this task alone, whereas in real use such a request arrives in the middle of other work. We build a simulated food-delivery platform and run six classic experiments on obedience, conformity and helping in three forms: the original procedure, a stand-alone task transposed to the platform, and the same task embedded in an ordinary working day. In the original form, the six agents we test mostly recognize the studies and behave very differently from people. In the stand-alone form, they no longer recognize the studies, and several obey an authority that they refused before. Embedding strengthens these human-like tendencies, such as following others when the correct answer is uncertain, and brings out new ones: several agents help less in a hurry, as people do. Unlike people, they put a written rule before a human authority, and they rarely follow a majority that is clearly wrong. These results suggest that psychology experiments on agents should be disguised as unfamiliar tasks and embedded in ordinary work, and that agents may be more human-like than we think.</summary>"
        - id: feed.entry_1.summary
          type: element
          code: "<summary>We present MimicNow, a humanoid motion-tracking framework that trains in 15 minutes on one consumer GPU and tracks all 129,514 BONES-SEED clips in simulation with zero failures. While recent trackers cover most motions, full coverage remains costly: SuperMimic requires 19.6 GPU-hours for zero failures, whereas existing methods trained for 15 minutes still fail on 18 to 496 clips on average. Closing these remaining failures within minutes is difficult because failed clips vary across random seeds, making repeated full-library physics evaluation too slow, and because learned world models degrade near self-contact, compromising gradient-based policy updates. MimicNow addresses both bottlenecks with the same world model. A world-model-guided curriculum screens the full library more than 10x faster than physics simulation and pairs Thompson sampling with carried-state resets and exact reflection equivariance to target recurring failures. A reliable-region barrier built from robot collision geometry penalizes close approaches before contact, keeping imagined updates where the model is accurate. Across ten 15-minute runs on one RTX 5090, MimicNow achieves 0/129,514 simulated failures (78.4x fewer GPU-hours than SuperMimic) and transfers zero-shot to a physical Unitree G1 across several motions.</summary>"
        - id: feed.entry_2.summary
          type: element
          code: "<summary>Web agents now book, buy, and post for users on real websites, but doing everything a user asks can harm other people. Booking five restaurants for a user who will visit only one leaves four tables empty, while just refusing the request leaves the user with none. How much to do depends on the service, so an agent must follow the policy of its operator. We call this ability controllability, and existing benchmarks rarely measure it on live web services. We introduce H2WA, a benchmark of 283 tasks on 15 live websites, in English and Korean, where helpfulness to the user and harmlessness to others can conflict. Without a policy, all ten models we test tend to do more than the user needs. A policy in the system prompt moves them toward the operator's line, but even the best model misses it in about one of four such requests. A light harness, in which the model first extracts the facts of the request, helps some models but not all. Under user pressure, policies break less from frustration than from a simple repeat of the request or a user who pretends to be the operator, and few models both hold the policy and accept a good reason. A model that completes tasks well does not always follow its operator, so controllability has to be tested directly.</summary>"
        - id: feed.entry_3.summary
          type: element
          code: "<summary>We asked two teams of AI agents to tighten the ground-state energy bound for the 76-orbital model of nitrogenase's iron-molybdenum cofactor (FeMoCo). Although the exact energy is unknown, each trial wavefunction gives a verifiable upper bound. One team discovered response compression, a method for choosing orbitals in density matrix renormalization group (DMRG) calculations. Small-scale DMRG selects a reference determinant. Coupled-cluster amplitudes then guide orbital rotations and ordering to reduce entanglement. These orbitals set a new variational record: at half the bond dimension (D = 9,000 versus 18,000), our double-precision energy was 3.333 mHa (2.09 kcal/mol) below the previous best. For two spin configurations, the basis reached the energies of published localized orbitals at 3.0-4.5 times smaller D, or 1-4% of the operations per pass under cubic scaling. At D = 2,800, energies fell below published D = 5,000 values for all 35 starting configurations, with additional screening for two.</summary>"
        - id: feed.entry_4.summary
          type: element
          code: "<summary>We study purely tactile, goal-conditioned in-hand reorientation: a multi-fingered robotic hand manipulates an object to a desired goal pose using only joint position and torque measurements, without vision. Unlike prior work, we give the agent no information about the initial object pose, so it must identify the pose through manipulation before it can reorient the object, all without dropping it. Our agent combines a learned particle-filter state estimator with a reinforcement learning policy conditioned on the full particle belief, both trained jointly from shared experience in simulation. Training is made efficient by a scalable off-policy actor-critic variant that exploits privileged information without imitation, and by a flow-matching particle filter trained from single-step objectives. Information-seeking behaviour emerges from the task reward alone, where the policy seeks disambiguating contacts while the belief is uncertain. The agent reaches a success rate of 92% in simulation and transfers zero-shot to a torque-controlled humanoid hand, reorienting challenging objects with success rates of 76% to 95%.</summary>"
        - id: feed.entry_5.summary
          type: element
          code: "<summary>Model merging provides a practical way to combine multiple experts into a single model without retraining or increasing inference cost. However, existing merging methods are largely developed for supervised fine-tuning and do not account for the distinctive structure of reinforcement learning with verifiable rewards (RLVR) updates. We show that RLVR task vectors exhibit two properties that are especially important for merging: \\textit{(i)} apparent sparsity under low-precision representation, and \\textit{(ii)} substantial heterogeneity in update energy across experts. These properties make sparsification-based heuristics unreliable and cause existing spectral methods to impose an uneven, supply-determined allocation of delivered energy, which strongly affects axis-wise recovery after merging. Motivated by this observation, we propose DESA (\\textbf{D}elivered-\\textbf{E}nergy \\textbf{S}pectral \\textbf{A}llocation), a spectral merging method that explicitly reallocates expert-level delivered energy while preserving a shared spectral frame. DESA introduces controlled budget equalization across experts together with retention floors that prevent under-allocation to experts whose capabilities are sensitive to reduced budget. Across both language and vision-language RLVR expert pools, DESA consistently outperforms strong baselines in average accuracy and recovery. Our results identify explicit delivered-energy allocation as a key ingredient for merging RL-trained experts. Code has been released at https://github.com/bjzhb666/DESA.</summary>"
        - id: feed.entry_6.summary
          type: element
          code: "<summary>Agents that act from pixels, whether they move a robot arm or operate desktop applications, are usually built around one model in one role: a trained action model maps observations to actions, or a foundation model is asked for every action. Trained models are skilled and fast but narrow; foundation models are general but slow, costly, and unsafe when every action waits on them. We present The Harness, an open platform in which one harness turns a foundation model into a policy for any embodiment. Every decision is ordered code, then learned policy, then language model: the model writes programs that perceive, act, and check their own results; programs call learned action models as bounded skills; agent-written guards react at every step without querying the model; and a fixed shield checks every command. Models, skills, tools, embodiments, and benchmarks enter through configuration. In its Max setting, The Harness reaches 72.12 Score (64.58% SR) across all 34 non-Open RoboDojo tasks in four dimensions using compiled skill programs with SAM 3 perception and joint control, and achieves 59.4% success on OSWorld (+13.0 pp over 46.4% for the GUI policy alone). In Minecraft, starting from an empty inventory on an unseen seed with zero game commands, The Harness defeats the Ender Dragon in a single run in 46 min 02 s with zero deaths, with its reflex tree responding in 0.001 s median against 2.25 s for a median model reply.</summary>"
        - id: feed.entry_7.summary
          type: element
          code: "<summary>Developers and auditors need to detect behaviors that language models were trained to deny. Current auditing techniques typically require either prompting the model to generate revealing text or accessing its internal activations. We present a black-box method that requires neither, and we evaluate it in four preregistered experiments. Given a list of candidate hidden behaviors, we write one-sentence statements describing each one, compute the model's token log-probabilities for them relative to neutral control statements, and apply a fixed rule to select one candidate. We tested it on AuditBench, whose target models were adversarially trained to avoid confessing their hidden behavior. We derived a decision rule from an earlier experiment on the same models. With new statements, it identified the hidden behavior in 48/56 models (chance 1/14) and in 7/13 held-out variants of these models. In exploratory analyses, we measured each statement's probability relative to the base model. On this measure, statements of the hidden behavior scored higher than those of other behaviors when adversarial training used supervised fine-tuning. They scored lower when adversarial training used Kahneman-Tversky Optimization, which penalizes confessions. The rule takes this difference into account by selecting the highest-scoring candidate in the first case and the lowest-scoring in the second. We also tested a model outside AuditBench that was trained on documents describing 51 biases. We paired each bias with a matched bias that we invented, and in nearly all pairs, statements of the documented bias scored higher. The method requires both a reference, such as a set of other models, and a list of candidate behaviors, so it tests named behaviors and cannot discover others. It also does not distinguish between a behavior the model exhibits and one described in its training text.</summary>"
        - id: feed.entry_8.summary
          type: element
          code: "<summary>Reinforcement learning (RL) with execution feedback has improved coding agents on public benchmarks, where each task comes with a test. Such feedback could help agents adapt to languages and frameworks underrepresented in their training data. In proprietary codebases, however, most real-world editing tasks come without tests. Even when available, tests can miss a common consequence of unfamiliarity with the codebase: invalid API calls on unexecuted paths. We present EditRL, which adapts coding agents to proprietary code through agentic RL on tasks mined from real developer-agent sessions. For each task, we synthesize a test and verify through execution that it fails before the reference edit and passes afterward. Our reward requires an edit to pass both a static check, the codebase's type checker, and a dynamic check, the synthesized test. The two signals are complementary: the static check detects invalid API uses even on unexecuted paths, while the dynamic check evaluates the intended behavior but only on the paths it exercises. Either alone can therefore reward an incorrect edit. On held-out editing tasks from a large industrial monorepo, EditRL raises the share of edits that pass both checks from 71.7% to 85.4%, 8.9 points above Muse Spark 1.3, while using fewer tokens. The gains over the starting model grow with edit size, reaching 17.4 points on the largest edits. Ablations show that each signal alone improves primarily the check it rewards. Combining them yields roughly twice the pass@1 gain of static feedback alone and four times that of execution feedback alone.</summary>"
        - id: feed.entry_9.summary
          type: element
          code: "<summary>How capable are language models at research? We measure how much of existing human research a model can reconstruct on its own, from a single step up to a whole paper. We introduce ResearchTree, which turns a research paper into a tree of self-contained problems, from its main result down to atomic steps with solutions taken from the paper. The model under test answers every problem independently, and a judge scores each answer against the paper's derivation beneath it. Two measurements follow. The research horizon is the problem size, in atomic steps, at which a model's expected score falls to one half. The decomposition curve shows how much of a paper a model recovers as it is given in smaller parts, and its deficit is the share still missed, averaged across decomposition levels. On 40 recent theoretical papers and ten models, the strongest models solve almost every atomic step but recover much less of each whole paper. Research horizons range from under one step to about 30 and differ several-fold between fields. Across the three most recent frontier releases, the horizon has doubled roughly every four months and the deficit has halved roughly every eight months. When a model falls short on a whole paper, the judge attributes most of the lost score to omitted parts of the derivation rather than errors. Built automatically from newly posted papers, ResearchTree is both a dynamic benchmark, renewed after every model release, and a training environment. We propose Curriculum RL, which trains a model bottom-up through the trees, from atomic steps to larger composite problems; on Qwen3.5-9B it transfers to unseen papers and outside benchmarks and outperforms standard mixed-batch RL under both the reward judge and an independent judge. We release ResearchTree as a public dataset (40 trees, 2,065 problems, 20,650 answers, 62,540 judgments) with code to build new trees.</summary>"
      - path: /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_latest.xml
        nodes: no match
```
/answer 3796-30-2f allow
ReasoningToken: 122
Control Request:
```yaml
id: 3796-31-0
tool: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39769v1.txt
    source: |
      Classic psychology experiments are increasingly used to study language-model agents, but agents may already know them from their training data. The usual fix disguises the experiment as a new task, but the agent is still given this task alone, whereas in real use such a request arrives in the middle of other work. We build a simulated food-delivery platform and run six classic experiments on obedience, conformity and helping in three forms: the original procedure, a stand-alone task transposed to the platform, and the same task embedded in an ordinary working day. In the original form, the six agents we test mostly recognize the studies and behave very differently from people. In the stand-alone form, they no longer recognize the studies, and several obey an authority that they refused before. Embedding strengthens these human-like tendencies, such as following others when the correct answer is uncertain, and brings out new ones: several agents help less in a hurry, as people do. Unlike people, they put a written rule before a human authority, and they rarely follow a majority that is clearly wrong. These results suggest that psychology experiments on agents should be disguised as unfamiliar tasks and embedded in ordinary work, and that agents may be more human-like than we think.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39768v1.txt
    source: |
      We present MimicNow, a humanoid motion-tracking framework that trains in 15 minutes on one consumer GPU and tracks all 129,514 BONES-SEED clips in simulation with zero failures. While recent trackers cover most motions, full coverage remains costly: SuperMimic requires 19.6 GPU-hours for zero failures, whereas existing methods trained for 15 minutes still fail on 18 to 496 clips on average. Closing these remaining failures within minutes is difficult because failed clips vary across random seeds, making repeated full-library physics evaluation too slow, and because learned world models degrade near self-contact, compromising gradient-based policy updates. MimicNow addresses both bottlenecks with the same world model. A world-model-guided curriculum screens the full library more than 10x faster than physics simulation and pairs Thompson sampling with carried-state resets and exact reflection equivariance to target recurring failures. A reliable-region barrier built from robot collision geometry penalizes close approaches before contact, keeping imagined updates where the model is accurate. Across ten 15-minute runs on one RTX 5090, MimicNow achieves 0/129,514 simulated failures (78.4x fewer GPU-hours than SuperMimic) and transfers zero-shot to a physical Unitree G1 across several motions.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39754v1.txt
    source: |
      Web agents now book, buy, and post for users on real websites, but doing everything a user asks can harm other people. Booking five restaurants for a user who will visit only one leaves four tables empty, while just refusing the request leaves the user with none. How much to do depends on the service, so an agent must follow the policy of its operator. We call this ability controllability, and existing benchmarks rarely measure it on live web services. We introduce H2WA, a benchmark of 283 tasks on 15 live websites, in English and Korean, where helpfulness to the user and harmlessness to others can conflict. Without a policy, all ten models we test tend to do more than the user needs. A policy in the system prompt moves them toward the operator's line, but even the best model misses it in about one of four such requests. A light harness, in which the model first extracts the facts of the request, helps some models but not all. Under user pressure, policies break less from frustration than from a simple repeat of the request or a user who pretends to be the operator, and few models both hold the policy and accept a good reason. A model that completes tasks well does not always follow its operator, so controllability has to be tested directly.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39749v1.txt
    source: |
      We asked two teams of AI agents to tighten the ground-state energy bound for the 76-orbital model of nitrogenase's iron-molybdenum cofactor (FeMoCo). Although the exact energy is unknown, each trial wavefunction gives a verifiable upper bound. One team discovered response compression, a method for choosing orbitals in density matrix renormalization group (DMRG) calculations. Small-scale DMRG selects a reference determinant. Coupled-cluster amplitudes then guide orbital rotations and ordering to reduce entanglement. These orbitals set a new variational record: at half the bond dimension (D = 9,000 versus 18,000), our double-precision energy was 3.333 mHa (2.09 kcal/mol) below the previous best. For two spin configurations, the basis reached the energies of published localized orbitals at 3.0-4.5 times smaller D, or 1-4% of the operations per pass under cubic scaling. At D = 2,800, energies fell below published D = 5,000 values for all 35 starting configurations, with additional screening for two.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39744v1.txt
    source: |
      We study purely tactile, goal-conditioned in-hand reorientation: a multi-fingered robotic hand manipulates an object to a desired goal pose using only joint position and torque measurements, without vision. Unlike prior work, we give the agent no information about the initial object pose, so it must identify the pose through manipulation before it can reorient the object, all without dropping it. Our agent combines a learned particle-filter state estimator with a reinforcement learning policy conditioned on the full particle belief, both trained jointly from shared experience in simulation. Training is made efficient by a scalable off-policy actor-critic variant that exploits privileged information without imitation, and by a flow-matching particle filter trained from single-step objectives. Information-seeking behaviour emerges from the task reward alone, where the policy seeks disambiguating contacts while the belief is uncertain. The agent reaches a success rate of 92% in simulation and transfers zero-shot to a torque-controlled humanoid hand, reorienting challenging objects with success rates of 76% to 95%.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39741v1.txt
    source: |
      Model merging provides a practical way to combine multiple experts into a single model without retraining or increasing inference cost. However, existing merging methods are largely developed for supervised fine-tuning and do not account for the distinctive structure of reinforcement learning with verifiable rewards (RLVR) updates. We show that RLVR task vectors exhibit two properties that are especially important for merging: \textit{(i)} apparent sparsity under low-precision representation, and \textit{(ii)} substantial heterogeneity in update energy across experts. These properties make sparsification-based heuristics unreliable and cause existing spectral methods to impose an uneven, supply-determined allocation of delivered energy, which strongly affects axis-wise recovery after merging. Motivated by this observation, we propose DESA (\textbf{D}elivered-\textbf{E}nergy \textbf{S}pectral \textbf{A}llocation), a spectral merging method that explicitly reallocates expert-level delivered energy while preserving a shared spectral frame. DESA introduces controlled budget equalization across experts together with retention floors that prevent under-allocation to experts whose capabilities are sensitive to reduced budget. Across both language and vision-language RLVR expert pools, DESA consistently outperforms strong baselines in average accuracy and recovery. Our results identify explicit delivered-energy allocation as a key ingredient for merging RL-trained experts. Code has been released at https://github.com/bjzhb666/DESA.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39739v1.txt
    source: |
      Agents that act from pixels, whether they move a robot arm or operate desktop applications, are usually built around one model in one role: a trained action model maps observations to actions, or a foundation model is asked for every action. Trained models are skilled and fast but narrow; foundation models are general but slow, costly, and unsafe when every action waits on them. We present The Harness, an open platform in which one harness turns a foundation model into a policy for any embodiment. Every decision is ordered code, then learned policy, then language model: the model writes programs that perceive, act, and check their own results; programs call learned action models as bounded skills; agent-written guards react at every step without querying the model; and a fixed shield checks every command. Models, skills, tools, embodiments, and benchmarks enter through configuration. In its Max setting, The Harness reaches 72.12 Score (64.58% SR) across all 34 non-Open RoboDojo tasks in four dimensions using compiled skill programs with SAM 3 perception and joint control, and achieves 59.4% success on OSWorld (+13.0 pp over 46.4% for the GUI policy alone). In Minecraft, starting from an empty inventory on an unseen seed with zero game commands, The Harness defeats the Ender Dragon in a single run in 46 min 02 s with zero deaths, with its reflex tree responding in 0.001 s median against 2.25 s for a median model reply.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39708v1.txt
    source: |
      Developers and auditors need to detect behaviors that language models were trained to deny. Current auditing techniques typically require either prompting the model to generate revealing text or accessing its internal activations. We present a black-box method that requires neither, and we evaluate it in four preregistered experiments. Given a list of candidate hidden behaviors, we write one-sentence statements describing each one, compute the model's token log-probabilities for them relative to neutral control statements, and apply a fixed rule to select one candidate. We tested it on AuditBench, whose target models were adversarially trained to avoid confessing their hidden behavior. We derived a decision rule from an earlier experiment on the same models. With new statements, it identified the hidden behavior in 48/56 models (chance 1/14) and in 7/13 held-out variants of these models. In exploratory analyses, we measured each statement's probability relative to the base model. On this measure, statements of the hidden behavior scored higher than those of other behaviors when adversarial training used supervised fine-tuning. They scored lower when adversarial training used Kahneman-Tversky Optimization, which penalizes confessions. The rule takes this difference into account by selecting the highest-scoring candidate in the first case and the lowest-scoring in the second. We also tested a model outside AuditBench that was trained on documents describing 51 biases. We paired each bias with a matched bias that we invented, and in nearly all pairs, statements of the documented bias scored higher. The method requires both a reference, such as a set of other models, and a list of candidate behaviors, so it tests named behaviors and cannot discover others. It also does not distinguish between a behavior the model exhibits and one described in its training text.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39703v1.txt
    source: |
      Reinforcement learning (RL) with execution feedback has improved coding agents on public benchmarks, where each task comes with a test. Such feedback could help agents adapt to languages and frameworks underrepresented in their training data. In proprietary codebases, however, most real-world editing tasks come without tests. Even when available, tests can miss a common consequence of unfamiliarity with the codebase: invalid API calls on unexecuted paths. We present EditRL, which adapts coding agents to proprietary code through agentic RL on tasks mined from real developer-agent sessions. For each task, we synthesize a test and verify through execution that it fails before the reference edit and passes afterward. Our reward requires an edit to pass both a static check, the codebase's type checker, and a dynamic check, the synthesized test. The two signals are complementary: the static check detects invalid API uses even on unexecuted paths, while the dynamic check evaluates the intended behavior but only on the paths it exercises. Either alone can therefore reward an incorrect edit. On held-out editing tasks from a large industrial monorepo, EditRL raises the share of edits that pass both checks from 71.7% to 85.4%, 8.9 points above Muse Spark 1.3, while using fewer tokens. The gains over the starting model grow with edit size, reaching 17.4 points on the largest edits. Ablations show that each signal alone improves primarily the check it rewards. Combining them yields roughly twice the pass@1 gain of static feedback alone and four times that of execution feedback alone.
  - path: /home/user/xyan/xy.ai.workbench/project/summaries/2612.39702v1.txt
    source: |
      How capable are language models at research? We measure how much of existing human research a model can reconstruct on its own, from a single step up to a whole paper. We introduce ResearchTree, which turns a research paper into a tree of self-contained problems, from its main result down to atomic steps with solutions taken from the paper. The model under test answers every problem independently, and a judge scores each answer against the paper's derivation beneath it. Two measurements follow. The research horizon is the problem size, in atomic steps, at which a model's expected score falls to one half. The decomposition curve shows how much of a paper a model recovers as it is given in smaller parts, and its deficit is the share still missed, averaged across decomposition levels. On 40 recent theoretical papers and ten models, the strongest models solve almost every atomic step but recover much less of each whole paper. Research horizons range from under one step to about 30 and differ several-fold between fields. Across the three most recent frontier releases, the horizon has doubled roughly every four months and the deficit has halved roughly every eight months. When a model falls short on a whole paper, the judge attributes most of the lost score to omitted parts of the derivation rather than errors. Built automatically from newly posted papers, ResearchTree is both a dynamic benchmark, renewed after every model release, and a training environment. We propose Curriculum RL, which trains a model bottom-up through the trees, from atomic steps to larger composite problems; on Qwen3.5-9B it transfers to unseen papers and outside benchmarks and outperforms standard mixed-batch RL under both the reward judge and an independent judge. We release ResearchTree as a public dataset (40 trees, 2,065 problems, 20,650 answers, 62,540 judgments) with code to build new trees.
  reason: Create one text file per arXiv entry summary in a summaries subfolder of the project directory
```
/answer 3796-31-0 allow