```yaml
tool: rag
arguments:
  # Independent RAG searches to run.
  items:
    - root: "/home/user/xyan/XY.Docs"
      semantic_query: "wie implementiert man einen onlineshop für baugerüste?"
      include: ["**/*.md"]
      max_results: 3
```
/call
Performance Messung was dauer 2,2 sekudnen bei laufendem Server mit warmen index?