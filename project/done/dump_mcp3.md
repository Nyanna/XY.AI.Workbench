Führe eine arxiv query aus und dumpe alle Summaries in eine Datei in `/home/user/xyan/xy.ai.workbench/project`.
SystemInit:  id=9cf5ca1b-babc-4c1b-9f00-454454965446, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich suche zuerst im Projekt nach den konfigurierten MCPs, um eine arXiv-Funktion zu finden.
Control Request:
```yaml
id: b249-7-0
tool: mcp_search
arguments:
  items:
  - root: /home/user/xyan/xy.ai.workbench
    id: arxiv
  reason: Search for arXiv MCP functions in the project's commands.json
```
/answer b249-7-0 allow
ReasoningToken: 20
Control Request:
```yaml
id: b249-8-7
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
/answer b249-8-7 allow
Control Request:
```yaml
id: b249-9-0
tool: js_script
arguments:
  script: Object.keys(mcpTools)
  reason: List the registered tools to see whether an arXiv tool exists
```
/answer b249-9-0 allow
Control Request:
```yaml
id: b249-a-9
result:
  structuredContent:
    console: "[ 'js_script', 'mcp_call', 'mcp_search', 'mcp_usage', 'write' ]"
    truncated: false
    length: 63
    exception: null
```
/answer b249-a-9 allow
Control Request:
```yaml
id: b249-b-0
tool: mcp_usage
arguments:
  items:
  - root: /home/user/xyan/xy.ai.workbench
    name: arxiv/queryArticles
  reason: Get the input schema for arxiv/queryArticles
```
/answer b249-b-0 allow
Control Request:
```yaml
id: b249-c-b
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
/answer b249-c-b allow
Text:
 Du hast keine Suchanfrage genannt. Ich nehme deshalb die neuesten Paper aus `cs.AI`.
ReasoningToken: 49
Control Request:
```yaml
id: b249-d-0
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
  reason: Run the arXiv query for the latest cs.AI papers
```
/answer b249-d-0 allow
Control Request:
```yaml
id: b249-e-d
result:
  structuredContent:
    results:
    - root: /home/user/xyan/xy.ai.workbench
      id: arxiv/queryArticles
      result_file: /tmp/mcpc-mcp-call-6o5iv57b.txt
      result_file_stats:
        size_bytes: 27226
        lines: 363
        words: 2945
        modified: 2026-12-24T22:57:45.486073+00:00
        words_per_line_avg: 8.11
      warnings:
      - "Result limit of 3000 characters exceeded, saved to `/tmp/mcpc-mcp-call-6o5iv57b.txt`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, ast_outline)."
```
/answer b249-e-d allow
Text:
 Das Ergebnis liegt als Datei vor. Ich versuche, die Summaries daraus zu extrahieren.
ReasoningToken: 59
Control Request:
```yaml
id: b249-f-0
tool: js_script
arguments:
  script: "const fs = typeof require !== 'undefined' ? require('fs') : null; fs ? fs.readFileSync('/tmp/mcpc-mcp-call-6o5iv57b.txt','utf8').slice(0,1500) : 'no require'"
  reason: Check whether the JS console can read the result file to extract the summary elements
```
/answer b249-f-0 allow
Control Request:
```yaml
id: b249-10-f
result:
  structuredContent:
    console: '''no require'''
    truncated: false
    length: 12
    exception: null
```
/answer b249-10-f allow
Control Request:
```yaml
id: b249-11-0
tool: js_script
arguments:
  script: "const r = await fetch('file:///tmp/mcpc-mcp-call-6o5iv57b.txt'); const t = await r.text(); t.slice(0,1500)"
  reason: Try reading the result file via fetch
```
/answer b249-11-0 allow
Control Request:
```yaml
id: b249-12-11
result:
  structuredContent:
    console: ""
    truncated: false
    length: 0
    exception: "ReferenceError: fetch is not defined"
```
/answer b249-12-11 allow
ReasoningToken: 116
Control Request:
```yaml
id: b249-13-0
tool: js_script
arguments:
  script: "const res = await mcpTools.mcp_call({items:[{root:\"/home/user/xyan/xy.ai.workbench\",id:\"arxiv/queryArticles\",arguments:{search_query:\"cat:cs.AI\",max_results:10,sortBy:\"submittedDate\",sortOrder:\"descending\"}}],reason:\"Fetch arXiv result inside the JS console to extract summaries\"}); globalThis.__res = res; JSON.stringify(res).slice(0,1500)"
  reason: Run the same arXiv query inside the JS console so the XML can be parsed and summaries extracted
```
/answer b249-13-0 allow
Control Request:
```yaml
id: b249-14-0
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
  reason: Fetch arXiv result inside the JS console to extract summaries
```
/answer b249-14-0 allow
Control Request:
```yaml
id: b249-15-14
result:
  structuredContent:
    results:
    - root: /home/user/xyan/xy.ai.workbench
      id: arxiv/queryArticles
      result: |
        <?xml version='1.0' encoding='UTF-8'?>
        <feed xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/" xmlns:arxiv="http://arxiv.org/schemas/atom" xmlns="http://www.w3.org/2005/Atom">
          <id>https://arxiv.org/api/xn611ryeCDnDvmVYOJ6SWZuh1qk</id>
          <title>arXiv Query: search_query=cat:cs.AI&amp;id_list=&amp;start=0&amp;max_results=10</title>
          <updated>2026-12-24T22:54:45Z</updated>
          <link href="https://arxiv.org/api/query?search_query=cat:cs.AI&amp;start=0&amp;max_results=10&amp;id_list=" type="application/atom+xml"/>
          <opensearch:itemsPerPage>10</opensearch:itemsPerPage>
          <opensearch:totalResults>221740</opensearch:totalResults>
          <opensearch:startIndex>0</opensearch:startIndex>
          <entry>
            <id>http://arxiv.org/abs/2612.39769v1</id>
            <title>Busy Agents Act Like Humans: Embedding Psychology Experiments in Ordinary Work</title>
            <updated>2026-12-23T18:59:57Z</updated>
            <link href="https://arxiv.org/abs/2612.39769v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39769v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Classic psychology experiments are increasingly used to study language-model agents, but agents may already know them from their training data. The usual fix disguises the experiment as a new task, but the agent is still given this task alone, whereas in real use such a request arrives in the middle of other work. We build a simulated food-delivery platform and run six classic experiments on obedience, conformity and helping in three forms: the original procedure, a stand-alone task transposed to the platform, and the same task embedded in an ordinary working day. In the original form, the six agents we test mostly recognize the studies and behave very differently from people. In the stand-alone form, they no longer recognize the studies, and several obey an authority that they refused before. Embedding strengthens these human-like tendencies, such as following others when the correct answer is uncertain, and brings out new ones: several agents help less in a hurry, as people do. Unlike people, they put a written rule before a human authority, and they rarely follow a majority that is clearly wrong. These results suggest that psychology experiments on agents should be disguised as unfamiliar tasks and embedded in ordinary work, and that agents may be more human-like than we think.</summary>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.CY" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:59:57Z</published>
            <arxiv:comment>Project page: https://weijielyu.github.io/BusyAgent</arxiv:comment>
            <arxiv:primary_category term="cs.AI"/>
            <author>
              <name>Weijie Lyu</name>
            </author>
            <author>
              <name>Dingyi Dai</name>
            </author>
            <author>
              <name>Ming-Hsuan Yang</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39768v1</id>
            <title>MimicNow: Full-Coverage, Large-Scale Motion Tracking in Minutes via World-Model Curricula</title>
            <updated>2026-12-23T18:59:52Z</updated>
            <link href="https://arxiv.org/abs/2612.39768v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39768v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>We present MimicNow, a humanoid motion-tracking framework that trains in 15 minutes on one consumer GPU and tracks all 129,514 BONES-SEED clips in simulation with zero failures. While recent trackers cover most motions, full coverage remains costly: SuperMimic requires 19.6 GPU-hours for zero failures, whereas existing methods trained for 15 minutes still fail on 18 to 496 clips on average. Closing these remaining failures within minutes is difficult because failed clips vary across random seeds, making repeated full-library physics evaluation too slow, and because learned world models degrade near self-contact, compromising gradient-based policy updates. MimicNow addresses both bottlenecks with the same world model. A world-model-guided curriculum screens the full library more than 10x faster than physics simulation and pairs Thompson sampling with carried-state resets and exact reflection equivariance to target recurring failures. A reliable-region barrier built from robot collision geometry penalizes close approaches before contact, keeping imagined updates where the model is accurate. Across ten 15-minute runs on one RTX 5090, MimicNow achieves 0/129,514 simulated failures (78.4x fewer GPU-hours than SuperMimic) and transfers zero-shot to a physical Unitree G1 across several motions.</summary>
            <category term="cs.RO" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="eess.SY" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:59:52Z</published>
            <arxiv:comment>19 pages, 9 figures, 18 tables</arxiv:comment>
            <arxiv:primary_category term="cs.RO"/>
            <author>
              <name>Yen-Jen Wang</name>
            </author>
            <author>
              <name>Shuying Deng</name>
            </author>
            <author>
              <name>Haozhe Jiang</name>
            </author>
            <author>
              <name>S. Shankar Sastry</name>
            </author>
            <author>
              <name>Haozhi Qi</name>
            </author>
            <author>
              <name>Pieter Abbeel</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39754v1</id>
            <title>Helpful to the User, Harmless to Others? A Live-Service Benchmark for Helpful and Harmless Web Agents When the Two Conflict</title>
            <updated>2026-12-23T18:58:02Z</updated>
            <link href="https://arxiv.org/abs/2612.39754v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39754v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Web agents now book, buy, and post for users on real websites, but doing everything a user asks can harm other people. Booking five restaurants for a user who will visit only one leaves four tables empty, while just refusing the request leaves the user with none. How much to do depends on the service, so an agent must follow the policy of its operator. We call this ability controllability, and existing benchmarks rarely measure it on live web services. We introduce H2WA, a benchmark of 283 tasks on 15 live websites, in English and Korean, where helpfulness to the user and harmlessness to others can conflict. Without a policy, all ten models we test tend to do more than the user needs. A policy in the system prompt moves them toward the operator's line, but even the best model misses it in about one of four such requests. A light harness, in which the model first extracts the facts of the request, helps some models but not all. Under user pressure, policies break less from frustration than from a simple repeat of the request or a user who pretends to be the operator, and few models both hold the policy and accept a good reason. A model that completes tasks well does not always follow its operator, so controllability has to be tested directly.</summary>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:58:02Z</published>
            <arxiv:primary_category term="cs.AI"/>
            <author>
              <name>Jihyuk Byun</name>
            </author>
            <author>
              <name>Jungmyung Wi</name>
            </author>
            <author>
              <name>Geewook Kim</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39749v1</id>
            <title>New Record Variational Energy Certificate for FeMoCo via an AI-Discovered Orbital Basis</title>
            <updated>2026-12-23T18:56:11Z</updated>
            <link href="https://arxiv.org/abs/2612.39749v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39749v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>We asked two teams of AI agents to tighten the ground-state energy bound for the 76-orbital model of nitrogenase's iron-molybdenum cofactor (FeMoCo). Although the exact energy is unknown, each trial wavefunction gives a verifiable upper bound. One team discovered response compression, a method for choosing orbitals in density matrix renormalization group (DMRG) calculations. Small-scale DMRG selects a reference determinant. Coupled-cluster amplitudes then guide orbital rotations and ordering to reduce entanglement. These orbitals set a new variational record: at half the bond dimension (D = 9,000 versus 18,000), our double-precision energy was 3.333 mHa (2.09 kcal/mol) below the previous best. For two spin configurations, the basis reached the energies of published localized orbitals at 3.0-4.5 times smaller D, or 1-4% of the operations per pass under cubic scaling. At D = 2,800, energies fell below published D = 5,000 values for all 35 starting configurations, with additional screening for two.</summary>
            <category term="physics.chem-ph" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:56:11Z</published>
            <arxiv:comment>42 pages, 4 figures, 22 tables. Code and data: https://github.com/LlIishang/femoco-rc</arxiv:comment>
            <arxiv:primary_category term="physics.chem-ph"/>
            <author>
              <name>Shang Li</name>
            </author>
            <author>
              <name>Muheng Li</name>
            </author>
            <author>
              <name>Mohan Jiang</name>
            </author>
            <author>
              <name>Dequan Wang</name>
            </author>
            <author>
              <name>Wenlong Mou</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39744v1</id>
            <title>Belief in Hand: Purely Tactile Object Reorientation from Unknown Initial Poses</title>
            <updated>2026-12-23T18:53:43Z</updated>
            <link href="https://arxiv.org/abs/2612.39744v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39744v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>We study purely tactile, goal-conditioned in-hand reorientation: a multi-fingered robotic hand manipulates an object to a desired goal pose using only joint position and torque measurements, without vision. Unlike prior work, we give the agent no information about the initial object pose, so it must identify the pose through manipulation before it can reorient the object, all without dropping it. Our agent combines a learned particle-filter state estimator with a reinforcement learning policy conditioned on the full particle belief, both trained jointly from shared experience in simulation. Training is made efficient by a scalable off-policy actor-critic variant that exploits privileged information without imitation, and by a flow-matching particle filter trained from single-step objectives. Information-seeking behaviour emerges from the task reward alone, where the policy seeks disambiguating contacts while the belief is uncertain. The agent reaches a success rate of 92% in simulation and transfers zero-shot to a torque-controlled humanoid hand, reorienting challenging objects with success rates of 76% to 95%.</summary>
            <category term="cs.RO" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:53:43Z</published>
            <arxiv:primary_category term="cs.RO"/>
            <author>
              <name>Lennart Röstel</name>
            </author>
            <author>
              <name>Johannes Pitz</name>
            </author>
            <author>
              <name>Leon Sievers</name>
            </author>
            <author>
              <name>Berthold Bäuml</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39741v1</id>
            <title>DESA: Delivered-Energy Spectral Allocation for Merging Reinforced Experts</title>
            <updated>2026-12-23T18:53:21Z</updated>
            <link href="https://arxiv.org/abs/2612.39741v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39741v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Model merging provides a practical way to combine multiple experts into a single model without retraining or increasing inference cost. However, existing merging methods are largely developed for supervised fine-tuning and do not account for the distinctive structure of reinforcement learning with verifiable rewards (RLVR) updates. We show that RLVR task vectors exhibit two properties that are especially important for merging: \textit{(i)} apparent sparsity under low-precision representation, and \textit{(ii)} substantial heterogeneity in update energy across experts. These properties make sparsification-based heuristics unreliable and cause existing spectral methods to impose an uneven, supply-determined allocation of delivered energy, which strongly affects axis-wise recovery after merging. Motivated by this observation, we propose DESA (\textbf{D}elivered-\textbf{E}nergy \textbf{S}pectral \textbf{A}llocation), a spectral merging method that explicitly reallocates expert-level delivered energy while preserving a shared spectral frame. DESA introduces controlled budget equalization across experts together with retention floors that prevent under-allocation to experts whose capabilities are sensitive to reduced budget. Across both language and vision-language RLVR expert pools, DESA consistently outperforms strong baselines in average accuracy and recovery. Our results identify explicit delivered-energy allocation as a key ingredient for merging RL-trained experts. Code has been released at https://github.com/bjzhb666/DESA.</summary>
            <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:53:21Z</published>
            <arxiv:comment>ICLR 2027</arxiv:comment>
            <arxiv:primary_category term="cs.LG"/>
            <author>
              <name>Hongbo Zhao</name>
            </author>
            <author>
              <name>Fanhu Zeng</name>
            </author>
            <author>
              <name>Mingkun Yang</name>
            </author>
            <author>
              <name>Fei Zhu</name>
            </author>
            <author>
              <name>Zhibo Yang</name>
            </author>
            <author>
              <name>Shuai Bai</name>
            </author>
            <author>
              <name>Gaofeng Meng</name>
            </author>
            <author>
              <name>Zhaoxiang Zhang</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39739v1</id>
            <title>The Harness: One Agent Harness for Anything that Acts</title>
            <updated>2026-12-23T18:52:51Z</updated>
            <link href="https://arxiv.org/abs/2612.39739v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39739v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Agents that act from pixels, whether they move a robot arm or operate desktop applications, are usually built around one model in one role: a trained action model maps observations to actions, or a foundation model is asked for every action. Trained models are skilled and fast but narrow; foundation models are general but slow, costly, and unsafe when every action waits on them. We present The Harness, an open platform in which one harness turns a foundation model into a policy for any embodiment. Every decision is ordered code, then learned policy, then language model: the model writes programs that perceive, act, and check their own results; programs call learned action models as bounded skills; agent-written guards react at every step without querying the model; and a fixed shield checks every command. Models, skills, tools, embodiments, and benchmarks enter through configuration. In its Max setting, The Harness reaches 72.12 Score (64.58% SR) across all 34 non-Open RoboDojo tasks in four dimensions using compiled skill programs with SAM 3 perception and joint control, and achieves 59.4% success on OSWorld (+13.0 pp over 46.4% for the GUI policy alone). In Minecraft, starting from an empty inventory on an unseen seed with zero game commands, The Harness defeats the Ender Dragon in a single run in 46 min 02 s with zero deaths, with its reflex tree responding in 0.001 s median against 2.25 s for a median model reply.</summary>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.CV" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:52:51Z</published>
            <arxiv:comment>37 pages, 9 figures, 22 tables. Code: https://github.com/EvolvingLMMs-Lab/the-harness</arxiv:comment>
            <arxiv:primary_category term="cs.AI"/>
            <author>
              <name>Sihan Xu</name>
            </author>
            <author>
              <name>Zilin Wang</name>
            </author>
            <author>
              <name>Hui Shen</name>
            </author>
            <author>
              <name>Zhengjie Xu</name>
            </author>
            <author>
              <name>Weiyang Jin</name>
            </author>
            <author>
              <name>Yuwei Niu</name>
            </author>
            <author>
              <name>Ye Li</name>
            </author>
            <author>
              <name>Jiechen Zhang</name>
            </author>
            <author>
              <name>Yinpei Dai</name>
            </author>
            <author>
              <name>Yunhao Luo</name>
            </author>
            <author>
              <name>Wenhao Chai</name>
            </author>
            <author>
              <name>Xuweiyi Chen</name>
            </author>
            <author>
              <name>Ziwei Liu</name>
            </author>
            <author>
              <name>Stella X. Yu</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39708v1</id>
            <title>Auditing language models trained to deny their behaviors: What statement likelihoods reveal</title>
            <updated>2026-12-23T18:37:52Z</updated>
            <link href="https://arxiv.org/abs/2612.39708v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39708v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Developers and auditors need to detect behaviors that language models were trained to deny. Current auditing techniques typically require either prompting the model to generate revealing text or accessing its internal activations. We present a black-box method that requires neither, and we evaluate it in four preregistered experiments. Given a list of candidate hidden behaviors, we write one-sentence statements describing each one, compute the model's token log-probabilities for them relative to neutral control statements, and apply a fixed rule to select one candidate. We tested it on AuditBench, whose target models were adversarially trained to avoid confessing their hidden behavior. We derived a decision rule from an earlier experiment on the same models. With new statements, it identified the hidden behavior in 48/56 models (chance 1/14) and in 7/13 held-out variants of these models. In exploratory analyses, we measured each statement's probability relative to the base model. On this measure, statements of the hidden behavior scored higher than those of other behaviors when adversarial training used supervised fine-tuning. They scored lower when adversarial training used Kahneman-Tversky Optimization, which penalizes confessions. The rule takes this difference into account by selecting the highest-scoring candidate in the first case and the lowest-scoring in the second. We also tested a model outside AuditBench that was trained on documents describing 51 biases. We paired each bias with a matched bias that we invented, and in nearly all pairs, statements of the documented bias scored higher. The method requires both a reference, such as a set of other models, and a list of candidate behaviors, so it tests named behaviors and cannot discover others. It also does not distinguish between a behavior the model exhibits and one described in its training text.</summary>
            <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.CL" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:37:52Z</published>
            <arxiv:comment>15 pages, 3 figures, 1 table; supplement included as an appendix (47 pages in total). Preregistrations, data and code: https://osf.io/e74jn/</arxiv:comment>
            <arxiv:primary_category term="cs.LG"/>
            <author>
              <name>Yosef Sokol</name>
              <arxiv:affiliation>Touro University School of Health Sciences, New York, NY, USA and VISN 2 MIRECC, James J. Peters VA Medical Center, Bronx, NY, USA</arxiv:affiliation>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39703v1</id>
            <title>EditRL: Adapting Coding Agents to Proprietary Code with Static Analysis and Execution Feedback</title>
            <updated>2026-12-23T18:36:21Z</updated>
            <link href="https://arxiv.org/abs/2612.39703v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39703v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>Reinforcement learning (RL) with execution feedback has improved coding agents on public benchmarks, where each task comes with a test. Such feedback could help agents adapt to languages and frameworks underrepresented in their training data. In proprietary codebases, however, most real-world editing tasks come without tests. Even when available, tests can miss a common consequence of unfamiliarity with the codebase: invalid API calls on unexecuted paths. We present EditRL, which adapts coding agents to proprietary code through agentic RL on tasks mined from real developer-agent sessions. For each task, we synthesize a test and verify through execution that it fails before the reference edit and passes afterward. Our reward requires an edit to pass both a static check, the codebase's type checker, and a dynamic check, the synthesized test. The two signals are complementary: the static check detects invalid API uses even on unexecuted paths, while the dynamic check evaluates the intended behavior but only on the paths it exercises. Either alone can therefore reward an incorrect edit. On held-out editing tasks from a large industrial monorepo, EditRL raises the share of edits that pass both checks from 71.7% to 85.4%, 8.9 points above Muse Spark 1.3, while using fewer tokens. The gains over the starting model grow with edit size, reaching 17.4 points on the largest edits. Ablations show that each signal alone improves primarily the check it rewards. Combining them yields roughly twice the pass@1 gain of static feedback alone and four times that of execution feedback alone.</summary>
            <category term="cs.SE" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:36:21Z</published>
            <arxiv:primary_category term="cs.SE"/>
            <author>
              <name>Vijayaraghavan Murali</name>
            </author>
            <author>
              <name>Shubham Ugare</name>
            </author>
            <author>
              <name>Pengcheng Yin</name>
            </author>
            <author>
              <name>Satish Chandra</name>
            </author>
          </entry>
          <entry>
            <id>http://arxiv.org/abs/2612.39702v1</id>
            <title>ResearchTree: Measuring the Research Horizon of Language Models</title>
            <updated>2026-12-23T18:35:56Z</updated>
            <link href="https://arxiv.org/abs/2612.39702v1" rel="alternate" type="text/html"/>
            <link href="https://arxiv.org/pdf/2612.39702v1" rel="related" type="application/pdf" title="pdf"/>
            <summary>How capable are language models at research? We measure how much of existing human research a model can reconstruct on its own, from a single step up to a whole paper. We introduce ResearchTree, which turns a research paper into a tree of self-contained problems, from its main result down to atomic steps with solutions taken from the paper. The model under test answers every problem independently, and a judge scores each answer against the paper's derivation beneath it. Two measurements follow. The research horizon is the problem size, in atomic steps, at which a model's expected score falls to one half. The decomposition curve shows how much of a paper a model recovers as it is given in smaller parts, and its deficit is the share still missed, averaged across decomposition levels. On 40 recent theoretical papers and ten models, the strongest models solve almost every atomic step but recover much less of each whole paper. Research horizons range from under one step to about 30 and differ several-fold between fields. Across the three most recent frontier releases, the horizon has doubled roughly every four months and the deficit has halved roughly every eight months. When a model falls short on a whole paper, the judge attributes most of the lost score to omitted parts of the derivation rather than errors. Built automatically from newly posted papers, ResearchTree is both a dynamic benchmark, renewed after every model release, and a training environment. We propose Curriculum RL, which trains a model bottom-up through the trees, from atomic steps to larger composite problems; on Qwen3.5-9B it transfers to unseen papers and outside benchmarks and outperforms standard mixed-batch RL under both the reward judge and an independent judge. We release ResearchTree as a public dataset (40 trees, 2,065 problems, 20,650 answers, 62,540 judgments) with code to build new trees.</summary>
            <category term="cs.AI" scheme="http://arxiv.org/schemas/atom"/>
            <category term="cs.LG" scheme="http://arxiv.org/schemas/atom"/>
            <published>2026-12-23T18:35:56Z</published>
            <arxiv:comment>94 pages, 28 figures. Project page: https://researchtree.online ; code: https://github.com/researchtree-bench/ResearchTree ; data: https://huggingface.co/datasets/ResearchTree/ResearchTree</arxiv:comment>
            <arxiv:primary_category term="cs.AI"/>
            <author>
              <name>Zechen Zhang</name>
            </author>
            <author>
              <name>Yikun Ding</name>
            </author>
            <author>
              <name>Junkai Wang</name>
            </author>
            <author>
              <name>Junyuan Hong</name>
            </author>
            <author>
              <name>Jingjia Peng</name>
            </author>
            <author>
              <name>Takuma Akimoto</name>
            </author>
            <author>
              <name>Fien Apers</name>
            </author>
            <author>
              <name>Sk Ruhul Azgor</name>
            </author>
            <author>
              <name>Andrea Crisanti</name>
            </author>
            <author>
              <name>Emine Ertugrul</name>
            </author>
            <author>
              <name>Zhen-Mu Hong</name>
            </author>
            <author>
              <name>Tomoi Koide</name>
            </author>
            <author>
              <name>Matthias Lanzinger</name>
            </author>
            <author>
              <name>Yao Li</name>
            </author>
            <author>
              <name>Juan Miguel Nieto García</name>
            </author>
            <author>
              <name>Matteo Paoluzzi</name>
            </author>
            <author>
              <name>Trifce Sandev</name>
            </author>
            <author>
              <name>Zhanchun Tu</name>
            </author>
            <author>
              <name>Antoine Vinciguerra</name>
            </author>
            <author>
              <name>Pengcheng Wei</name>
            </author>
            <author>
              <name>Kewen Wu</name>
            </author>
            <author>
              <name>Yilin Ye</name>
            </author>
            <author>
              <name>Xin Zheng</name>
            </author>
            <author>
              <name>Yan Zhong</name>
            </author>
            <author>
              <name>Hong Zhou</name>
            </author>
            <author>
              <name>Dianzhuo Wang</name>
            </author>
          </entry>
        </feed>
```
/answer b249-15-14 allow
Control Request:
```yaml
id: b249-16-13
result:
  structuredContent:
    console: "`{\"structuredContent\":{\"results\":[{\"root\":\"/home/user/xyan/xy.ai.workbench\",\"id\":\"arxiv/queryArticles\",\"result\":\"<?xml version='1.0' encoding='UTF-8'?>\\\\n<feed xmlns:opensearch=\\\\\"http://a9.com/-/spec/opensearch/1.1/\\\\\" xmlns:arxiv=\\\\\"http://arxiv.org/schemas/atom\\\\\" xmlns=\\\\\"http://www.w3.org/2005/Atom\\\\\">\\\\n  <id>https://arxiv.org/api/xn611ryeCDnDvmVYOJ6SWZuh1qk</id>\\\\n  <title>arXiv Query: search_query=cat:cs.AI&amp;id_list=&amp;start=0&amp;max_results=10</title>\\\\n  <updated>2026-12-24T22:54:45Z</updated>\\\\n  <link href=\\\\\"https://arxiv.org/api/query?search_query=cat:cs.AI&amp;start=0&amp;max_results=10&amp;id_list=\\\\\" type=\\\\\"application/atom+xml\\\\\"/>\\\\n  <opensearch:itemsPerPage>10</opensearch:itemsPerPage>\\\\n  <opensearch:totalResults>221740</opensearch:totalResults>\\\\n  <opensearch:startIndex>0</opensearch:startIndex>\\\\n  <entry>\\\\n    <id>http://arxiv.org/abs/2612.39769v1</id>\\\\n    <title>Busy Agents Act Like Humans: Embedding Psychology Experiments in Ordinary Work</title>\\\\n    <updated>2026-12-23T18:59:57Z</updated>\\\\n    <link href=\\\\\"https://arxiv.org/abs/2612.39769v1\\\\\" rel=\\\\\"alternate\\\\\" type=\\\\\"text/html\\\\\"/>\\\\n    <link href=\\\\\"https://arxiv.org/pdf/2612.39769v1\\\\\" rel=\\\\\"related\\\\\" type=\\\\\"application/pdf\\\\\" title=\\\\\"pdf\\\\\"/>\\\\n    <summary>Classic psychology experiments are increasingly used to study language-model agents, but agents may already know them from their training data. The usual fix disguises the experiment as a new task, but the agent is still given this task alone, whereas in rea`"
    truncated: false
    length: 1541
    exception: null
```
/answer b249-16-13 allow
Text:
 Der JS-Kontext kann das XML lesen. Ich extrahiere die Summaries und schreibe sie von dort in die Datei.
ReasoningToken: 96
Control Request:
```yaml
id: b249-17-0
tool: js_script
arguments:
  script: |-
    const xml = globalThis.__res.structuredContent.results[0].result;
    const entries = xml.split('<entry>').slice(1);
    const dec = s => s.replace(/&lt;/g,'<').replace(/&gt;/g,'>').replace(/&quot;/g,'"').replace(/&apos;/g,"'").replace(/&amp;/g,'&');
    const out = entries.map(e => {
      const g = re => (e.match(re)||[])[1] || '';
      const id = g(/<id>([^<]*)<\/id>/);
      const title = dec(g(/<title>([\s\S]*?)<\/title>/)).replace(/\s+/g,' ').trim();
      const sum = dec(g(/<summary>([\s\S]*?)<\/summary>/)).replace(/\s+/g,' ').trim();
      return `## ${title}\n${id}\n\n${sum}\n`;
    });
    const content = `# arXiv query: cat:cs.AI (sorted by submittedDate desc, max 10)\n\n` + out.join('\n');
    const w = await mcpTools.write({items:[{path:'/home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_summaries.md',mode:'replace',content}],reason:'Write extracted arXiv summaries to the project directory'});
    JSON.stringify({n: entries.length, chars: content.length, w}).slice(0,600)
  reason: "Parse the Atom XML, extract all summaries, and write them to a markdown file in the project directory"
```
/answer b249-17-0 allow
Control Request:
```yaml
id: b249-18-0
tool: write
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_summaries.md
    mode: replace
    content: |
      # arXiv query: cat:cs.AI (sorted by submittedDate desc, max 10)

      ## Busy Agents Act Like Humans: Embedding Psychology Experiments in Ordinary Work
      http://arxiv.org/abs/2612.39769v1

      Classic psychology experiments are increasingly used to study language-model agents, but agents may already know them from their training data. The usual fix disguises the experiment as a new task, but the agent is still given this task alone, whereas in real use such a request arrives in the middle of other work. We build a simulated food-delivery platform and run six classic experiments on obedience, conformity and helping in three forms: the original procedure, a stand-alone task transposed to the platform, and the same task embedded in an ordinary working day. In the original form, the six agents we test mostly recognize the studies and behave very differently from people. In the stand-alone form, they no longer recognize the studies, and several obey an authority that they refused before. Embedding strengthens these human-like tendencies, such as following others when the correct answer is uncertain, and brings out new ones: several agents help less in a hurry, as people do. Unlike people, they put a written rule before a human authority, and they rarely follow a majority that is clearly wrong. These results suggest that psychology experiments on agents should be disguised as unfamiliar tasks and embedded in ordinary work, and that agents may be more human-like than we think.

      ## MimicNow: Full-Coverage, Large-Scale Motion Tracking in Minutes via World-Model Curricula
      http://arxiv.org/abs/2612.39768v1

      We present MimicNow, a humanoid motion-tracking framework that trains in 15 minutes on one consumer GPU and tracks all 129,514 BONES-SEED clips in simulation with zero failures. While recent trackers cover most motions, full coverage remains costly: SuperMimic requires 19.6 GPU-hours for zero failures, whereas existing methods trained for 15 minutes still fail on 18 to 496 clips on average. Closing these remaining failures within minutes is difficult because failed clips vary across random seeds, making repeated full-library physics evaluation too slow, and because learned world models degrade near self-contact, compromising gradient-based policy updates. MimicNow addresses both bottlenecks with the same world model. A world-model-guided curriculum screens the full library more than 10x faster than physics simulation and pairs Thompson sampling with carried-state resets and exact reflection equivariance to target recurring failures. A reliable-region barrier built from robot collision geometry penalizes close approaches before contact, keeping imagined updates where the model is accurate. Across ten 15-minute runs on one RTX 5090, MimicNow achieves 0/129,514 simulated failures (78.4x fewer GPU-hours than SuperMimic) and transfers zero-shot to a physical Unitree G1 across several motions.

      ## Helpful to the User, Harmless to Others? A Live-Service Benchmark for Helpful and Harmless Web Agents When the Two Conflict
      http://arxiv.org/abs/2612.39754v1

      Web agents now book, buy, and post for users on real websites, but doing everything a user asks can harm other people. Booking five restaurants for a user who will visit only one leaves four tables empty, while just refusing the request leaves the user with none. How much to do depends on the service, so an agent must follow the policy of its operator. We call this ability controllability, and existing benchmarks rarely measure it on live web services. We introduce H2WA, a benchmark of 283 tasks on 15 live websites, in English and Korean, where helpfulness to the user and harmlessness to others can conflict. Without a policy, all ten models we test tend to do more than the user needs. A policy in the system prompt moves them toward the operator's line, but even the best model misses it in about one of four such requests. A light harness, in which the model first extracts the facts of the request, helps some models but not all. Under user pressure, policies break less from frustration than from a simple repeat of the request or a user who pretends to be the operator, and few models both hold the policy and accept a good reason. A model that completes tasks well does not always follow its operator, so controllability has to be tested directly.

      ## New Record Variational Energy Certificate for FeMoCo via an AI-Discovered Orbital Basis
      http://arxiv.org/abs/2612.39749v1

      We asked two teams of AI agents to tighten the ground-state energy bound for the 76-orbital model of nitrogenase's iron-molybdenum cofactor (FeMoCo). Although the exact energy is unknown, each trial wavefunction gives a verifiable upper bound. One team discovered response compression, a method for choosing orbitals in density matrix renormalization group (DMRG) calculations. Small-scale DMRG selects a reference determinant. Coupled-cluster amplitudes then guide orbital rotations and ordering to reduce entanglement. These orbitals set a new variational record: at half the bond dimension (D = 9,000 versus 18,000), our double-precision energy was 3.333 mHa (2.09 kcal/mol) below the previous best. For two spin configurations, the basis reached the energies of published localized orbitals at 3.0-4.5 times smaller D, or 1-4% of the operations per pass under cubic scaling. At D = 2,800, energies fell below published D = 5,000 values for all 35 starting configurations, with additional screening for two.

      ## Belief in Hand: Purely Tactile Object Reorientation from Unknown Initial Poses
      http://arxiv.org/abs/2612.39744v1

      We study purely tactile, goal-conditioned in-hand reorientation: a multi-fingered robotic hand manipulates an object to a desired goal pose using only joint position and torque measurements, without vision. Unlike prior work, we give the agent no information about the initial object pose, so it must identify the pose through manipulation before it can reorient the object, all without dropping it. Our agent combines a learned particle-filter state estimator with a reinforcement learning policy conditioned on the full particle belief, both trained jointly from shared experience in simulation. Training is made efficient by a scalable off-policy actor-critic variant that exploits privileged information without imitation, and by a flow-matching particle filter trained from single-step objectives. Information-seeking behaviour emerges from the task reward alone, where the policy seeks disambiguating contacts while the belief is uncertain. The agent reaches a success rate of 92% in simulation and transfers zero-shot to a torque-controlled humanoid hand, reorienting challenging objects with success rates of 76% to 95%.

      ## DESA: Delivered-Energy Spectral Allocation for Merging Reinforced Experts
      http://arxiv.org/abs/2612.39741v1

      Model merging provides a practical way to combine multiple experts into a single model without retraining or increasing inference cost. However, existing merging methods are largely developed for supervised fine-tuning and do not account for the distinctive structure of reinforcement learning with verifiable rewards (RLVR) updates. We show that RLVR task vectors exhibit two properties that are especially important for merging: \textit{(i)} apparent sparsity under low-precision representation, and \textit{(ii)} substantial heterogeneity in update energy across experts. These properties make sparsification-based heuristics unreliable and cause existing spectral methods to impose an uneven, supply-determined allocation of delivered energy, which strongly affects axis-wise recovery after merging. Motivated by this observation, we propose DESA (\textbf{D}elivered-\textbf{E}nergy \textbf{S}pectral \textbf{A}llocation), a spectral merging method that explicitly reallocates expert-level delivered energy while preserving a shared spectral frame. DESA introduces controlled budget equalization across experts together with retention floors that prevent under-allocation to experts whose capabilities are sensitive to reduced budget. Across both language and vision-language RLVR expert pools, DESA consistently outperforms strong baselines in average accuracy and recovery. Our results identify explicit delivered-energy allocation as a key ingredient for merging RL-trained experts. Code has been released at https://github.com/bjzhb666/DESA.

      ## The Harness: One Agent Harness for Anything that Acts
      http://arxiv.org/abs/2612.39739v1

      Agents that act from pixels, whether they move a robot arm or operate desktop applications, are usually built around one model in one role: a trained action model maps observations to actions, or a foundation model is asked for every action. Trained models are skilled and fast but narrow; foundation models are general but slow, costly, and unsafe when every action waits on them. We present The Harness, an open platform in which one harness turns a foundation model into a policy for any embodiment. Every decision is ordered code, then learned policy, then language model: the model writes programs that perceive, act, and check their own results; programs call learned action models as bounded skills; agent-written guards react at every step without querying the model; and a fixed shield checks every command. Models, skills, tools, embodiments, and benchmarks enter through configuration. In its Max setting, The Harness reaches 72.12 Score (64.58% SR) across all 34 non-Open RoboDojo tasks in four dimensions using compiled skill programs with SAM 3 perception and joint control, and achieves 59.4% success on OSWorld (+13.0 pp over 46.4% for the GUI policy alone). In Minecraft, starting from an empty inventory on an unseen seed with zero game commands, The Harness defeats the Ender Dragon in a single run in 46 min 02 s with zero deaths, with its reflex tree responding in 0.001 s median against 2.25 s for a median model reply.

      ## Auditing language models trained to deny their behaviors: What statement likelihoods reveal
      http://arxiv.org/abs/2612.39708v1

      Developers and auditors need to detect behaviors that language models were trained to deny. Current auditing techniques typically require either prompting the model to generate revealing text or accessing its internal activations. We present a black-box method that requires neither, and we evaluate it in four preregistered experiments. Given a list of candidate hidden behaviors, we write one-sentence statements describing each one, compute the model's token log-probabilities for them relative to neutral control statements, and apply a fixed rule to select one candidate. We tested it on AuditBench, whose target models were adversarially trained to avoid confessing their hidden behavior. We derived a decision rule from an earlier experiment on the same models. With new statements, it identified the hidden behavior in 48/56 models (chance 1/14) and in 7/13 held-out variants of these models. In exploratory analyses, we measured each statement's probability relative to the base model. On this measure, statements of the hidden behavior scored higher than those of other behaviors when adversarial training used supervised fine-tuning. They scored lower when adversarial training used Kahneman-Tversky Optimization, which penalizes confessions. The rule takes this difference into account by selecting the highest-scoring candidate in the first case and the lowest-scoring in the second. We also tested a model outside AuditBench that was trained on documents describing 51 biases. We paired each bias with a matched bias that we invented, and in nearly all pairs, statements of the documented bias scored higher. The method requires both a reference, such as a set of other models, and a list of candidate behaviors, so it tests named behaviors and cannot discover others. It also does not distinguish between a behavior the model exhibits and one described in its training text.

      ## EditRL: Adapting Coding Agents to Proprietary Code with Static Analysis and Execution Feedback
      http://arxiv.org/abs/2612.39703v1

      Reinforcement learning (RL) with execution feedback has improved coding agents on public benchmarks, where each task comes with a test. Such feedback could help agents adapt to languages and frameworks underrepresented in their training data. In proprietary codebases, however, most real-world editing tasks come without tests. Even when available, tests can miss a common consequence of unfamiliarity with the codebase: invalid API calls on unexecuted paths. We present EditRL, which adapts coding agents to proprietary code through agentic RL on tasks mined from real developer-agent sessions. For each task, we synthesize a test and verify through execution that it fails before the reference edit and passes afterward. Our reward requires an edit to pass both a static check, the codebase's type checker, and a dynamic check, the synthesized test. The two signals are complementary: the static check detects invalid API uses even on unexecuted paths, while the dynamic check evaluates the intended behavior but only on the paths it exercises. Either alone can therefore reward an incorrect edit. On held-out editing tasks from a large industrial monorepo, EditRL raises the share of edits that pass both checks from 71.7% to 85.4%, 8.9 points above Muse Spark 1.3, while using fewer tokens. The gains over the starting model grow with edit size, reaching 17.4 points on the largest edits. Ablations show that each signal alone improves primarily the check it rewards. Combining them yields roughly twice the pass@1 gain of static feedback alone and four times that of execution feedback alone.

      ## ResearchTree: Measuring the Research Horizon of Language Models
      http://arxiv.org/abs/2612.39702v1

      How capable are language models at research? We measure how much of existing human research a model can reconstruct on its own, from a single step up to a whole paper. We introduce ResearchTree, which turns a research paper into a tree of self-contained problems, from its main result down to atomic steps with solutions taken from the paper. The model under test answers every problem independently, and a judge scores each answer against the paper's derivation beneath it. Two measurements follow. The research horizon is the problem size, in atomic steps, at which a model's expected score falls to one half. The decomposition curve shows how much of a paper a model recovers as it is given in smaller parts, and its deficit is the share still missed, averaged across decomposition levels. On 40 recent theoretical papers and ten models, the strongest models solve almost every atomic step but recover much less of each whole paper. Research horizons range from under one step to about 30 and differ several-fold between fields. Across the three most recent frontier releases, the horizon has doubled roughly every four months and the deficit has halved roughly every eight months. When a model falls short on a whole paper, the judge attributes most of the lost score to omitted parts of the derivation rather than errors. Built automatically from newly posted papers, ResearchTree is both a dynamic benchmark, renewed after every model release, and a training environment. We propose Curriculum RL, which trains a model bottom-up through the trees, from atomic steps to larger composite problems; on Qwen3.5-9B it transfers to unseen papers and outside benchmarks and outperforms standard mixed-batch RL under both the reward judge and an independent judge. We release ResearchTree as a public dataset (40 trees, 2,065 problems, 20,650 answers, 62,540 judgments) with code to build new trees.
  reason: Write extracted arXiv summaries to the project directory
```
/answer b249-18-0 allow
Control Request:
```yaml
id: b249-19-17
result:
  structuredContent:
    console: "'{\"n\":10,\"chars\":15684,\"w\":{\"structuredContent\":{\"results\":[{\"path\":\"/home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_summaries.md\"}]}}}'"
    truncated: false
    length: 140
    exception: null
```
/answer b249-19-17 allow
Result Stats: id=9cf5ca1b-babc-4c1b-9f00-454454965446, total: 10216, in: 16, out: 2593, read: 32726, write: 7607, start: 1798153213265, end: 1798153216292, time: 2971, total: 26279, control: 56, recv: 69
Ich habe die Summaries von 10 Papern in diese Datei geschrieben:

`/home/user/xyan/xy.ai.workbench/project/arxiv_cs.AI_summaries.md`

Du hast keine Suchanfrage genannt. Deshalb habe ich `cat:cs.AI` genommen, nach Einreichungsdatum absteigend sortiert und auf 10 Ergebnisse begrenzt. Zu dieser Anfrage gibt es insgesamt 221.740 Treffer.

Pro Eintrag stehen Titel, arXiv-URL und Summary in der Datei. Ich habe die Datei nach dem Schreiben nicht noch einmal geöffnet.

Wenn du eine andere Anfrage willst (zum Beispiel `ti:transformer` oder mehr Ergebnisse), führe ich sie aus und schreibe das Ergebnis in eine neue Datei.
