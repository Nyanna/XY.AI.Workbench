Ich benötige eine neues Tool `rag` in `/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/rag` das ähnlich wie `/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/search/__init__.py` semantische und lexikalische Suchmöglichkeiten für ein Projekt bereitstellt.

Das Tool soll ähnlich wie die RPC AST Engines einen RAG Serverprozess starten.
Der notwendige, via OpenAPI generierte Client, wurde in `/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/rag/openapi` (read-only) hinterlegt.
Das Tool soll ebenfalls Batchfähig sein.

RAG-Server Binary in: `/home/user/xyan/xy.ai.workbench/rag/base/.bin/release`
Starten via: `xyrag --server` startet den HTTP-Server auf Port **7143**. Mit `xyrag --server --port 8080` lässt sich der Port ändern.

Beispiele für RPC Server Startup bei AST: `/home/user/xyan/xy.ai.workbench/mcpc/src/xy/ai/mcpc/tools/ast/rpc/_process.py`