```yaml
tool: rag
arguments:
  # Independent RAG searches to run.
  items:
    - root: "/home/user/xyan/XY.Docs"
      semantic_query: "wetter heute"
      include: ["**/*.md"]
      max_results: 5
```
/call
- was ist mit den Results limit?