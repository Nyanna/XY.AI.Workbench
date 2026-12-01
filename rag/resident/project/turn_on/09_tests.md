# 09 – Integrationstests von außen (`./tests`)

**Ziel:** Funktionstests ausschließlich über die öffentliche Fassade. Belege kommen aus Rückgabewerten und
`DeviceStats`, nicht aus Logs.

**Voraussetzungen:** 01–08.

**Gemeinsame Testhilfe:** `tests/turn_on_support/` (Modul über `#[path]` in den Testdateien eingebunden; kein
`mod.rs`): Temp-Baum-Builder unter `std::env::temp_dir()` mit eindeutigem Namen und Aufräumen per Drop,
`model_dir()` = `CARGO_MANIFEST_DIR/model/multilingual-e5-small`, Watchdog (Test scheitert nach fester Zeit statt
zu hängen).

**Korpus (deutsch/englisch gemischt, multilingual-e5):** 6–8 kleine Dateien mit klar getrennten Themen, z. B.
`garten/tomaten.md` (Tomaten pflanzen, gießen), `kueche/brot.md` (Sauerteig backen), `code/http_server.rs`
(TCP-Listener, Request-Parsing), `notes/gpu.txt` (CUDA, Streams, Kernel), `de/steuer.md` (Umsatzsteuer,
Voranmeldung), dazu Rauschen: `.git/config`, `bin/blob.dat` (Binär), `big.log` (> max_file_bytes).

---

## Stufe 9a – `tests/turn_on_cpu.rs`

```text
1. Resident::open(CpuOnly) → index_tree("docs", tmp) → Report: files_indexed == 5 (Textdateien), skipped ≥ 3.
2. search("Wie backe ich Sauerteigbrot?", 3) → Rang 1 = kueche/brot.md, Score > Rang 2.
3. search("how to parse an HTTP request", 3) → Rang 1 = code/http_server.rs (sprachübergreifend).
4. SearchHit.line_range/snippet enthalten die erwartete Textstelle.
5. save("docs") → shutdown → open neu → ohne index_tree: gleiche Rang-1-Treffer, Scores gleich (±1e-5).
6. stats(): alle Ops auf Cpu, keine auf Gpu.
```

## Stufe 9b – `tests/turn_on_gpu.rs` (Smoke auf echter GPU)

```text
Wie 9a mit DeviceSelection::GpuOnly. Zusätzlich:
- stats(): Embedding, Pooling, L2Normalization, Similarity (gemäß Entscheidung 05b) auf Gpu(0) > 0;
  Embedding auf Cpu == 0; Tokenization auf Cpu > 0.
- Rang-1-Treffer identisch zum CPU-Lauf (gleicher Korpus); Score-Abweichung innerhalb der Toleranz aus 05c.
Fehlt die GPU: Test scheitert mit klarer Meldung (Entscheidung 1).
```

## Stufe 9c – `tests/turn_on_dual.rs`

```text
DeviceSelection::Dual, größerer generierter Korpus (z. B. 200 Dateien aus Vorlagen, damit beide Subengines Arbeit
bekommen). Prüfen: Report vollständig; Stichproben-Suchen liefern die erwarteten Dateien; Summe der Embedding-Zeilen
über CPU+GPU == chunks + Anzahl Queries. Verteilung nur ausgeben über das Testergebnis (assert-Nachricht bei
Fehlschlag), nicht hart prüfen.
```

## Stufe 9d – Fehlerfälle `tests/turn_on_errors.rs`

```text
Fehlendes Modell, nicht existierende Wurzel, unbekannter Index, leere Query, top_k = 0, Suche nach shutdown →
jeweils definierter ResidentError; keine Panics.
```

**Abnahme:** Alle vier Testdateien grün mit `CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3`; Gesamtzahl
grüner Tests ≥ 2723 + neue; Hygiene-Tests grün.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)