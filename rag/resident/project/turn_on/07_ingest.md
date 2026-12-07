# 07 – Ingest: Verzeichnisbaum → Chunks → Index

**Ziel:** `Resident::index_tree(index, root)` traversiert den Baum, filtert und liest Dateien, schneidet Text in
tokengenaue Chunks mit exakten Byte- und Zeilenbereichen und reicht Embedding-Tasks mit `target_index` und
Write-Plan ein. Rückgabe ist ein `IndexReport`.

**Voraussetzungen:** 03 (ChunkMeta, entry_id_for), 06 (ResidentCore::embed mit target).

**Wichtig (Befund B2):** Kein manuelles `passage: `. Die Tasks laufen mit `EmbeddingMode::Passage`; das Präfix
setzt der Expander. Das Chunk-Budget berücksichtigt die Präfix-Tokens.

---

## Stufe 7a – Traversierung und Filter

```text
Implementiere `walk_tree(root: &Path, filter: &TreeFilter) -> Result<Vec<SourceFile>, ResidentError>` mit std::fs
(keine neuen Crates):
- deterministische Reihenfolge (Einträge je Verzeichnis sortiert),
- skip_dirs und versteckte Verzeichnisse auslassen, Symlinks nur bei follow_symlinks (Zyklenschutz über
  kanonische Pfade),
- Endungsfilter, max_file_bytes, Binärerkennung (NUL-Byte in den ersten 8 KiB), ungültiges UTF-8 → überspringen
  und zählen (nicht lossy, damit Byte-Offsets stimmen),
- SourceFile { rel_path ('/'-getrennt), abs_path, len, mtime_secs }.
Lese-/Rechtefehler einzelner Dateien → files_skipped, kein Abbruch; Fehler an der Wurzel → ResidentError::Io.
Tests mit Temp-Baum: verschachtelte Ordner, .git, Binärdatei, große Datei, ungültiges UTF-8, Symlink-Zyklus.
```

## Stufe 7b – Chunking

```text
Implementiere `chunk_text(text: &str, tokenizer: &Tokenizer, cfg: &ChunkingConfig, prefix_tokens: usize)
-> Vec<Chunk>` mit Chunk { byte_range, line_range, index }:
- Tokenizer aus <model_dir>/tokenizer.json (Crate tokenizers, vorhanden), Offsets für exakte Byte-Grenzen.
- Budget = min(cfg.max_tokens, descriptor.max_seq_len) − prefix_tokens − special tokens (CLS/SEP).
- Schnitt bevorzugt an Zeilenenden innerhalb des Budgets, sonst an Token-Grenzen; overlap_tokens Überlappung.
- Leere/whitespace-only Chunks verwerfen.
- Default ChunkingConfig: max_tokens = 256, overlap_tokens = 32 (kurze Chunks verbessern die Trefferlokalisierung;
  im Produktivlauf 10 messen und ggf. anpassen).
Tests: Budget nie überschritten (Re-Tokenisierung mit Präfix), Bereiche lückenlos/überlappend wie konfiguriert,
Umlaute/Multibyte, sehr lange Zeile ohne Umbruch, Zeilenbereiche korrekt (1-basiert oder 0-basiert festlegen und
im SearchHit dokumentieren).
```

## Stufe 7c – Einreichen und Schreiben

```text
Implementiere den Ingest-Ablauf in ResidentCore/Resident::index_tree:
- Pro Batch (z. B. 32 Chunks, konfigurierbare Konstante) ResidentTask::Embed { texts, mode: Passage, model,
  target: Some(IndexWriteRequest { index, entries: [(entry_id_for(..), ChunkMeta{..}.encode())] }) }.
- Mehrere Batches gleichzeitig in Flug (begrenzt, z. B. 4), damit CPU und GPU parallel arbeiten (Dual-Modus).
- Kollisionsprüfung (03b) vor dem Einreichen.
- Ergebnisse (EntryRefs) zählen → entries_written; Fehler eines Batches → Abbruch mit ResidentError::Task
  (Teilergebnis bleibt im Overlay, wird erst mit save() persistiert – im Report vermerken).
- Index unbekannt → ResidentError::Config (siehe Entscheidung in 06a zu Index-Registrierung).
Tests: Temp-Baum mit 5 Dateien → IndexReport stimmt (files_seen/indexed/skipped, chunks == entries_written);
Index enthält je Chunk meta mit korrektem Pfad und Bereich; zweiter Lauf auf denselben Baum erzeugt keine
Duplikate (gleiche IDs → Überschreiben, Anzahl gleich).
```

## Stufe 7d (optional) – Inkrementelles Re-Indexing

```text
Vor dem Einreichen: vorhandene Einträge des Index lesen (stamps() + read().meta), nach Pfad gruppieren; Dateien mit
unverändertem (len, mtime) überspringen; Chunks verschwundener Dateien bzw. überzählige Chunk-Nummern löschen
(Index::delete). Report um files_unchanged/entries_deleted erweitern.
```

**Abnahme:** Tests grün; `index_tree` von außen nutzbar; kein manuelles Präfix im Code (Suche nach
`"passage: "` außerhalb des Descriptors ergibt nichts).

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)
