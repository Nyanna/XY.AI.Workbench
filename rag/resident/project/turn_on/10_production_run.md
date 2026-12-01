# 10 – Produktivlauf: echter Baum, echte Anfrage

**Ziel:** Erster produktiver Lauf auf einem realen Verzeichnisbaum mit Messwerten als Grundlage für die
nächsten Schritte (Chunk-Größe, Batchgröße, Precision-Profile).

**Voraussetzungen:** 01–09 grün.

---

## Stufe 10a – Example

```text
Lege examples/turn_on.rs an (nur öffentliche Fassade):
  cargo run --release --example turn_on -- index <index_dir> <name> <root> [--devices cpu|gpu|dual]
  cargo run --release --example turn_on -- search <index_dir> <name> "<query>" [--top-k N] [--devices …]
Argumente mit std::env::args (keine neuen Crates). Ausgabe: IndexReport bzw. Trefferliste (Rang, Score, Pfad:Zeilen,
Snippet) und DeviceStats als Tabelle auf stdout.
```

## Stufe 10b – Lauf und Messung

```text
Ausführen mit CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3:
1. Index über /home/user/xyan/xy.ai.workbench/rag/resident/src (Rust-Quellen) im Modus dual.
2. Drei Anfragen, z. B. "where is the GPU lane resource built", "Index speichern als Parquet",
   "how are prefixes applied to passages" – erwartete Fundstellen vorab notieren.
3. Wiederholung im Modus cpu und gpu.
Protokolliere in project/turn_on/notes/10_results.md: Dateien/Chunks, Ingest-Dauer, Chunks/s je Modus,
Suchlatenz (kalt/warm), DeviceStats, Rang der erwarteten Fundstelle, VRAM-Spitze (nvidia-smi), Auffälligkeiten.
```

**Abnahme:** Ergebnisse dokumentiert. Alle drei Anfragen liefern die erwartete Fundstelle in den Top 5, sonst wird die
Ursache (Chunking, Präfix, Precision) als Folgeaufgabe notiert. GPU-Modus ist beim Ingest messbar schneller als der
CPU-Modus, oder die Abweichung ist begründet.

## Folgeaufgaben (nicht Teil von turn_on)

Inkrementelles Re-Indexing (falls 07d ausgelassen), Precision-Kalibrierung im Ingest, Server-/CLI-Modus,
automatisches Speichern nach Timeout, Entladen nach Idle-Timeout verifizieren.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)