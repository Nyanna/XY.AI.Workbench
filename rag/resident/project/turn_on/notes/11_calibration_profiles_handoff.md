# Handoff: apply calibrated profiles in Resident

## Goal

Connect the existing calibration and profile machinery to the production `Resident` path. A future invocation must be able to request a precision level, load a valid calibration for the actual device and model, and execute the selected configuration. The profile must affect what runs, not merely appear in a report. A valid cached calibration must not trigger a new measurement on every open. This task implements that connection; it is not a request for another manual benchmark or for changes to retrieval relevance.

## Starting point

- The turn-on run in [`10_results.md`](10_results.md) used fixed defaults: CPU FP32 encoding, GPU FP16 encoding on the GTX 1660 SUPER, FP16 document storage, and FP32 score accumulation. The example requested `Precision::MOST_PRECISE`, but no calibrated profile was applied.
- Reuse `run_calibration`, `CalibrationBackend`/`MeasureBackend`, `CalibrationStore`, `Fingerprint`, `CalibrationRecord`, `PrecisionProfile`, and `ProfileSelector`. Inspect `CalibrationStore::resolve` and its missing/stale behavior before wiring it in. The CPU subengine calibration entry point returns a report but does not apply it. GPU capability detection is not calibration.
- Trace `Resident::open` → CPU/GPU setup → factory → runner. Currently `resident_gpu_setup` supplies empty `encoder_dtypes` and `profiles`; the GPU scorer falls back to the index storage dtype. Its current profile lookup cannot change the actual scorer if all compatible profiles resolve to the same kernel. The CPU `IndexStore` candidate path ignores the precision request. Fix execution dispatch, not just profile loading.

## Implement

1. **Resolve once per device/model at open.** Use the existing fingerprint and store to load records for the actual subengines. Verify that a record still matches the measured device, model, execution path, and any index-format or workload assumptions that affect validity. Extend the existing fingerprint only where the current fields cannot distinguish incompatible configurations. Apply the existing missing/stale policy explicitly: permit a bounded, explicitly requested calibration path that saves a reusable record; otherwise use a supported, clearly reported uncalibrated fallback or the policy's actionable error. Never apply incompatible stale profiles or silently start an expensive calibration during a timed run. Do not start a persistent service.
2. **Select by wish from executable measured profiles.** Keep `Precision::FASTEST` → `Precision::MOST_PRECISE` as the existing ordinal wish, not a byte format or a numeric error bound. Filter by operation, device capabilities, index compatibility and any calibration tolerance **before** selection. Use the existing closest-position rule (ties prefer the more precise position). Where a hard error limit applies, do not exceed it to satisfy a wish. A capability flag alone is not evidence that a variant has been measured or is executable. Do not fabricate extra profiles for a device that has only one eligible configuration.
3. **Apply the result end to end.** Carry the search wish into the scorer that actually runs the task, including in dual mode. Bind the selected configuration to concrete production kernel/runner settings; do not silently substitute a different kernel and still report a calibrated hit. For any encoder or batching profile applied at startup/ingest, map its measured dtype and limits to the actual encoder registration and batch configuration; do not repurpose the per-search scoring wish as an ingest or storage setting. If a separate ingest/encoder wish is needed, keep it separate and agree on its public contract before changing the API. State which stages are wired and which remain fixed. Keep document dtype and model/index compatibility unchanged unless an explicit new index is requested. Read-time conversion cannot recover bits already lost in FP16 storage.
4. **Make the choice observable.** Future runs must be able to show the requested level, effective profile (or explicit fallback reason), device, stage, and the settings actually used. Support exercising different wishes through the public façade and the existing example (for example, an optional `--precision <0..255>` for `search`, with the current default preserved). Do not use logging as proof of execution: tests must observe dispatch or structured execution data. For an explicit calibration entry point, reuse the existing machinery rather than creating a second calibration or persistence system.

## Acceptance

- Deterministic tests with two distinguishable executable profiles prove that `FASTEST` and `MOST_PRECISE` select and **execute** different configurations when both are eligible. Cover endpoints, a tie, and filtering of a profile that violates compatibility or a hard tolerance. If a real device has only one viable configuration, verify that it is reported honestly rather than forcing a second path.
- A valid stored record is reused without invoking the calibration backend; missing, stale, and unsupported records follow the stated policy and are not reported as calibrated execution. An explicitly requested calibration saves a record that is loaded on the next open.
- CPU-only, GPU-only and dual search use the profile or reported fallback of the device that executed the operation. In GPU-only, CPU tokenization is allowed but CPU scoring is not an implicit fallback. Keep `DeviceStats` as device-execution evidence. For score validation, use the same query vector and snapshot so that encoder and storage changes cannot explain the difference. For an applied encoder profile, separately verify the actual dtype and batch settings without changing the index format.
- Run the existing tests from `/home/user/xyan/xy.ai.workbench/rag/resident` with `CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3`. Use the checked-in local model path `./model/multilingual-e5-small` and verify on `sm_75` if the GPU is available. Report what actually ran and any unavailable path rather than inventing measurements.

## Constraints

Keep project text and new code in English. No new crates or features without asking. Respect module layout, dependency direction, API hygiene and existing execution contracts. Keep `lib.rs` limited to declarations and re-exports; do not expose device internals. If an existing public or internal contract must change, state the open question before implementing that change. Do not mix this task with chunking, ranking, multi-vector retrieval, or a new server. Numerical calibration governs the speed/accuracy trade-off of an operation; it is not a measure of relevance or agent navigability.


Lies `/home/user/xyan/xy.ai.workbench/rag/resident/docs/abstract.md` und ersetze den Prompt mit einer korrekten Version.
Result Stats: id=79162442, total: 4322, in: 4256, out: 66, total: 0
Tool:
```yaml
id: call_b29ab277ff6f4e5aa6f16f9da6cfe73b
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/docs/abstract.md
  reason: "Ich lese das Abstract, um den Handoff fachlich zu korrigieren, statt ihn zu implementieren."
```
/call call_b29ab277ff6f4e5aa6f16f9da6cfe73b
ToolResult:
```yaml
id: call_b29ab277ff6f4e5aa6f16f9da6cfe73b
result:
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/docs/abstract.md
      nodes:
      - id: NnvA
        excert: "# Resident"
        children:
        - id: NnvA.SAgt
          excert: "## Zweck und Rahmen"
          children:
          - id: NnvA.SAgt.4t3O|9UT4
            code: |
              - Resident ist eine dauerhaft lauffähige Engine für Embedding und Similarity gegen einen Index.
                - Perspektivisch kann sie um Inferenz ergänzt werden.
              - Eine RAG-Anwendung startet sie. Nutzbar ist sie als Server, Library, Dienst oder über die CLI.
              - Es gibt zwei Subengines (CPU, GPU). Beide ziehen ihre Arbeit selbstorganisiert aus Queues.
              - Speichereffizient: Nach der Initialisierung ist die Engine bereit, Ressourcen werden erst bei Bedarf geladen.
          - id: NnvA.SAgt.Z2b9
            code: |
              ### Initiale Zielumgebung

              - GTX 1660 SUPER, SM 7.5 (Turing), Treiber 610.57.04, CUDA 13.3.73 (Build 382441710).
              - Kernel werden zur Laufzeit (JIT) für die vorhandene Architektur übersetzt.
              - Turing reicht für die Acquire-Loads, die ab SM 7.0 verfügbar sind.
          - id: NnvA.SAgt.5wYk
            code: |
              ### Initiale Modelle, Formate, Abhängigkeiten

              - Erstes Modell multilingual-e5-small. Perspektivisch multiple simultan.
              - Der Modellsatz ist fest und wird vor der Initialisierung konfiguriert.
              - Modelle und Tokenizer liegen in kompatiblen Formaten vor, die Gewichte als safetensors.
        - id: NnvA.JP5l
          code: |
            ## Leitprinzipien

            - **Selbstorganisation:** Lanes ziehen ihre Arbeit selbst. Schnellere Lanes holen mehr Tasks.
            - **Entkopplung:** Subengines, Kernel, Modelle und Indizes sind nicht gekoppelt.
            - **Variablen statt Garantien:**
              - Ergebnisse sind nicht garantiert.
              - Varianz und Indeterminismus (Fusion, Atomics, hardwareabhängige Rundung) sind zugunsten der Leistung erlaubt.
              - Veraltete Ergebnisse sind kein Fehler.
            - **Keine Qualitätszusage:**
              - Die Engine rechnet auf der übergebenen Kandidatenmenge, ohne Zusage zu Vollständigkeit, Größe oder Qualität.
              - Genauigkeitsverluste gehören den äußeren Schichten: Chunking, Anfrage, Indexstruktur, Reranking, Kandidatenzahl und Randtreffer, die approximative Vorfilter (Zentroid, FFT, Kompression) verlieren.
            - **Nichts blockiert:**
              - Die Queue kennt kein HOL-Blocking, keine Reservierung und keine Vorab-Übernahme.
            - **Besitz:** Speicher, Streams und Kernel gehören der Subengine. Jede externe Bibliothek ist an genau einer Stelle als Adapter angebunden.
        - id: NnvA.cwKh
          code: |
            ## Komponentenstruktur

            - Engine (Fassade)
              - Processor: Worker, Queues, Notify, Backpressure
              - Planner: ordnet Operationen den Queues zu
                - Expander: Task → Operationskette
                - Operation: Embedding, Similarity
              - Subengine: Ressourcen und Speicher je Hardware
                - CPU: Gerät (Kerne, Lanes); Speicher: Kernel, Index (Eintrag, Parquet-Datei, Manager), Tokenizer, Normalizer
                - GPU: Gerät (SMs, Lanes); Speicher: Kernel, Index (Tabelle, Segment)
                - Gemeinsam: Modell
              - Task: Embedding, Similarity
            - Gemeinsam: Queue

            Normalizer meint einmal den Modell Tokenizers als auch eine externe, vorgeschaltete Chunk-Normalisierung.
        - id: NnvA.vVFz
          code: |
            ## Typischer Ablauf

            1. Die App startet. Die Engine wird instanziiert und konfiguriert. Indizes sind konfigurierbar, werden aber noch nicht geladen.
            2. Bei der Initialisierung startet der Executor die Mindestzahl von Workern.
            3. Die Engine ist bereit, ohne Ressourcen zu verbrauchen.
            4. Tasks werden eingereiht.
            5. Der Expander erzeugt Operationsketten. Der Planner startet die konfigurierten Subengines.
            6. Bei Ressourcenbedarf registrieren die Subengines kompatible Fähigkeiten in ihren eigenen und den gemeinsamen Queues.
            7. Eine freie, aktive Lane zieht eine Operation und initialisiert lazy:
               - Tokenizer und Normalisierung
               - Kernel (kompilieren, laden)
               - Indizes und Modelle (laden)
               - gegebenenfalls Batch aus Operationen mit gleichem Index oder Modell
            8. Ergebnisse sind abholbar (Event/Notify).
            9. Unbenutzte Ressourcen werden nach Frist entladen, nicht deaktiviert. Im VRAM sind die Fristen wesentlich länger.
        - id: NnvA.l763
          code: |
            ## Engine

            - Nach der Instanziierung konfigurierbar, danach initialisiert.
            - Reiht Embedding- und Similarity-Tasks ein.
            - Konfiguriert den Planner (Subengines, Indizes).
        - id: NnvA.LPZH
          excert: "## Task"
          children:
          - id: NnvA.LPZH.rAsT|MbYL
            code: |
              - Kapselt Daten, Parameter, Ergebnis, Zustand und Operationen (mit Rückverweis auf den Task).
              - Das Parameterobjekt ist erweiterbar.
              - Priorität, kompatible Ressource, Modell und Modus sind Metadaten. Die Queue kennt sie nicht.
              - Der Expander zerlegt den Task in eine Operationskette.
          - id: NnvA.LPZH.hfbm
            code: |
              ### Task Issuer

              - Blockiert auf das Ergebnissignal und wacht zusätzlich periodisch auf, um den Zustand zu prüfen.
              - Reihenfolge: Notify anmelden → Zustand lesen → warten. So geht kein Notify verloren.
              - Timeout ist die eigene Deadline. „Abgebrochen“ wird lokal abgeleitet.
          - id: NnvA.LPZH.gxTb
            code: |
              ### Embedding-Task

              - Ein: Text. Parameter: Zielmodell, Präzision, weitere. Aus: Eintragsreferenzen oder Index-IDs.
              - Optional schreibt er Embedding und Metadaten direkt in den Index.
          - id: NnvA.LPZH.6iBv
            code: |
              ### Similarity-Task

              - Ein: Text. Parameter: Index, daraus abgeleitetes Modell, Präzision.
              - Aus: Referenzen oder IDs (Chunk, Zeile, Bereich, Datei, Index) mit Score.
        - id: NnvA.NMhN
          excert: "## Planner, Expander, Operation"
          children:
          - id: NnvA.NMhN.tpFv
            code: |
              ### Planner

              - Nimmt Tasks an, lässt sie expandieren und reiht die Operationen ein. Ohne passende Queue gibt es einen Fehler.
              - Queues: GPU, CPU, gemeinsam. Zuordnung nach Fähigkeiten, die gemeinsame wird bevorzugt.
              - Beim Erzeugen einer Operation:
                - Er aktiviert die Subengines blockierend.
                - Diese aktivieren Ressourcen und Lanes, ebenfalls blockierend (nur Aktivierung, kein Laden).
                - Die Lanes registrieren sich in den Queues.
              - Schwere Ressourcen (Modelle, Indizes, Kernel) lädt nur die Iteration der Subengine, lazy.
          - id: NnvA.NMhN.MQKi
            code: |
              ### Expander

              - Erzeugt aus einem Task (Daten, Parameter) eine Folge von Operationen.
              - Übersetzt die Parameter in Index, Tokenizer, Modell, Scorer, Pooling und Präfix.
              - Nutzt nur Konfigurationsregeln und die Fähigkeiten der Subengines.
              - Eingaben: der Task sowie die Pipeline-Konfiguration je Modell (Präfixe, Pooling, Normalisierung, max. Sequenzlänge, Datentyp).
          - id: NnvA.NMhN.wxp7
            code: |
              ### Operation

              - Die Parameter sind unveränderlich und dienen zum Filtern vor der Übernahme. Sie liefern die Anforderung: Ressourcenart, Modell, Index, erlaubte Subengine.
              - Priorität und Task-ID sind Metadaten.
              - Flag „Materialisieren“: Das Ergebnis wird bei Abschluss in den RAM geholt oder bleibt als VRAM-Verweis.
              - Ein- und Ausgabe sind ein RAM-Wert oder ein Geräteverweis.
              - Jede Operation gehört zu genau einem Task. Der Graph ergibt sich implizit aus der Reihenfolge.
              - Jede Berechnung ist eine Operation mit expliziten Ein- und Ausgaberegionen.
              - Embedding-Op: Text → Vektoren. Parameter: Zielmodell, Präzision, weitere.
              - Similarity-Op: Vektoren → Scores plus Anzahl, Lücken, Streuung, Entropie, Knickpunkt. Parameter: Index, abgeleitetes Modell, Präzision.
          - id: NnvA.NMhN.XfjM
            code: |
              ### Expansionsregeln (Beispiele)

              - Embedding: Tokenisierung (CPU) → Embedding (CPU/GPU) → Pooling + L2 → optional Schreiben in den Index.
              - Anfrage-Similarity: Tokenisierung → Embedding → Similarity über den Scope → Top-k.
              - Cross-Encoder: Paare (Anfrage, Payload-Text) → Inferenz → Scores. Der Scope stammt aus einem früheren Ergebnis.
          - id: NnvA.NMhN.7RAw
            code: |
              ### Materialisieren

              - Wahr bei CPU-Nachfolger, Task-Ende oder nötiger Spiegelung in den Index.
              - Falsch bei GPU-Nachfolger: Das Ergebnis bleibt im VRAM.
        - id: NnvA.QvIE
          excert: "## Processor"
          children:
          - id: NnvA.QvIE.lByy
            code: |
              ### Struktur

              - Besitzt die Task-Queue, drei Op-Queues (CPU, GPU, gemeinsam), den Worker-Parkplatz.
              - Ruft den Planner zur Expansion auf.
              - Eine Subengine bevorzugt erst die eigene Queue, dann die gemeinsame.
          - id: NnvA.QvIE.Bh0U
            code: |
              ### Worker

              - Anzahl für die ganze Engine: CPU-Kerne − 1. Das ist eine Obergrenze für Kontextwechsel, kein Pinning.
              - Worker parken im Processor und wachen bei jeder Zustandsänderung auf.
              - CPU: Der Worker führt synchron aus und kehrt mit dem Ergebnis zurück.
              - GPU: Der Worker startet den Kernel und kehrt zurück. Nach dem Abschluss-Notify verarbeitet ein freier Worker das Ergebnis.
              - Blockiert ein Worker (Bibliothek oder deren Thread-Pool), ist das natürliches Backpressure ohne Sonderbehandlung.
          - id: NnvA.QvIE.noPJ
            code: |
              ### Worker-Schleife (Prioritätsreihenfolge, nach jeder Operation neu geprüft)

              1. GPU-Ergebnisse verarbeiten, Index zurückspiegeln.
              2. GPU füttern: Index in den VRAM synchronisieren, bei freier Lane starten.
              3. CPU füttern, ausführen, Ergebnis zurückgeben (auch Indizes).
              4. Neue Tasks expandieren.
          - id: NnvA.QvIE.TgAr
            code: |
              ### GPU-Abschluss

              - Der Stream-Callback legt nur einen Abschlusseintrag ab und löst Notify aus. Im Callback gibt es keine CUDA-Aufrufe.
        - id: NnvA.KyO5
          excert: "## Queue"
          children:
          - id: NnvA.KyO5.lByy
            code: |
              ### Struktur

              - Genau eine einfach verkettete Liste, keine getrennten Listen je Priorität oder Ressource.
              - Nur Anhängen (CAS auf `next` des letzten Knotens) und Entlinken (CAS).
              - Altersreihenfolge. Keine Version, kein Snapshot, keine Sperre.
              - Die Queue kennt die Task-Parameter nicht.
          - id: NnvA.KyO5.8eGx
            code: |
              ### Knoten

              - Unveränderliche Parameter (Filter vor der Übernahme).
              - Geteiltes Zustandsobjekt des Tasks, zugleich Handle des Aufrufers: atomarer Zustand, einmal setzbares Ergebnis, Notify.
              - Geschütztes, optionales Payload-Fach, das bei der Übernahme geleert wird.
              - Atomar tauschbarer `next`-Verweis.
          - id: NnvA.KyO5.GuH5
            code: |
              ### Zustandsübergänge

              - **Übernahme:** CAS eingereiht → übernommen. Einzige Stelle, an der Abbruch zählt. Scheitert bei „abgebrochen“.
              - **Fertigstellung:** CAS übernommen → erledigt, Ergebnis setzen, Notify. Bei „abgebrochen“ wird das Ergebnis verworfen.
              - **Abbruch:** CAS eingereiht → abgebrochen, dann Notify. Nach der Übernahme wirkungslos.
        - id: NnvA.fFs8
          excert: "## Pull-Ausführung der Subengines"
          children:
          - id: NnvA.fFs8.3tcB
            code: |
              ### Schleife und Iteration

              - Die Iteration läuft in Altersreihenfolge Knoten für Knoten:
                - Sind alle Ressourcen ausgelastet, endet sie.
                - Lehnt der Filter ab, wird übersprungen. Prioritätspräferenz entsteht über Filter und Reihenfolge, also aus Metadaten.
                - Die Ressource wird über die Anforderung der Operation bestimmt.
                - Nicht initialisiert: Lazy-Init anstoßen (CAS → „lädt“). Der Task bleibt in der Queue.
                - Bereit, freie Kapazität und Übernahme gelungen: ausführen.
                - Sonst (lädt, belegt, Backoff): überspringen.
              - Am Ende jeder Iteration werden ungenutzte Ressourcen verdrängt.
          - id: NnvA.fFs8.ozNG
            code: |
              ### Lanes, Batches, Ressourcen

              - Lanes ziehen Operationen. Die CPU-Lane ist ein Processor-Thread, der sich selbst bedient.
              - Batching: Ab der Ausgangsoperation geht die Ressource vorwärts durch die Liste, übernimmt alles, was der Filter akzeptiert und in den Batch passt, und startet dann.
              - Packen, Längen-Bucketing und Streams sind reine Ressourcenlogik.
              - Ein Ergebnis löst das Notify der Subengine aus.
              - Ressourcenzustände: nicht initialisiert, lädt, bereit, Backoff nach Fehler.
          - id: NnvA.fFs8.I9BW
            code: |
              ### Notify-Topologie

              - Anhängen an eine Queue → Notify an jede Subengine.
              - Ergebnis, abgeschlossene Initialisierung, Verdrängungstimer → eigenes Notify der Subengine.
              - Iteration mit Fortschritt → eigenes Notify (die Schleife weckt sich selbst).
          - id: NnvA.fFs8.m6rT
            code: |
              ### Regeln

              - Verdrängen nur ohne laufende Operation und nach abgelaufener TTL (im VRAM deutlich länger).
        - id: NnvA.mQzo
          excert: "## Subengines"
          children:
          - id: NnvA.mQzo.4iQW
            code: |
              ### Gemeinsam

              - Jede Subengine liefert eine Fähigkeitenmenge und registriert Ressourcen und Lanes in den eigenen und gemeinsamen Queues.
              - Sie kalibriert ihre Hardware per Benchmark und leitet daraus Präzisionsprofile ab.
              - Sie implementiert ihre Rechenpfade hardwareoptimal und entscheidet selbst.
          - id: NnvA.mQzo.CMLT
            code: |
              ### Invarianten

              - In öffentlichen Signaturen kein Tensor und kein Rohzeiger, nur Region und Layout.
              - GPU-Arbeit läuft nur über einen Ausführungskontext, nie auf dem Default-Stream.
              - Kernel nur über das Kernel-Register. Bibliothekskernel sind dort nur eine weitere Implementierung.
              - Planung und Zuteilung kennen weder die NN-Bibliothek noch CUDA-Graphs.
          - id: NnvA.mQzo.2Ek9
            code: |
              ### CPU

              - Gerät: CPU(s). Ressourcen: Kerne mit Lanes.
              - RAM-Verwaltung: lädt oder streamt Modelle und Indizes, kennt den freien RAM und lagert Modelle, Kernel und Ressourcen nach Bedarf aus und ein.
              - Kernel: eigenes Register.
              - Index: lazy beim ersten Zugriff (Eintrag, Datei, Manager).
              - Tokenizer und Normalizer sind CPU-Ressourcen.
              - Besonderheiten:
                - mehr Speicher
                - eigener Scorer mit SIMD
                - Encoder über das CPU-Backend der Bibliothek
                - Index per mmap lesbar
                - keine Streams, kein Staging
                - Standarddatentyp f32
          - id: NnvA.mQzo.MiBv
            code: |
              ### GPU

              - Gerät: GPU(s). Ressourcen: SMs mit Lanes.
              - VRAM-Manager:
                - lädt oder streamt Modelle und Indizes
                - kennt den freien VRAM und tauscht Modelle, Kernel und Ressourcen aus und ein
                - ist die Brücke zwischen RAM-Index und VRAM-Darstellung und synchronisiert so effektiv
                - lädt Kernel, I/O-Arenen und Speicherbereiche
              - Kernel mit Register. Adressierung im VRAM über Slots.
              - Index: Segmenttabelle und Segmente.
              - Besonderheiten:
                - VRAM begrenzt
                - Streams, Staging, Transfers
                - Batching nötig, um Segmente und Kernel effizient zu streamen und zu tauschen
                - Standarddatentyp f16
          - id: NnvA.mQzo.wR2r
            code: |
              ### Gemeinsame Ressourcen (CPU-seitig, von beiden genutzt)

              - **Modell:**
                - Die Beschreibung stammt aus der Konfiguration (Architektur-ID, Mehrvektor-Konfiguration, Pfade). Sie beschreibt eine Pipeline und besitzt nichts.
                - Register: Architektur-ID → Encoder (z. B. BERT), Scoring-Art → Scorer (z. B. MaxSim). Neues Modell = neuer Eintrag.
                - Mehrvektor-Parameter stammen aus der Checkpoint-Konfiguration, nicht aus Code: max. Anfrage- und Dokumentlänge, Marker-Token, Dimension, Skiplist.
              - **Normalizer:** Teil des Tokenizers (Unicode-Normalisierung, Kleinschreibung u. a.). Nur CPU, über Parameter konfiguriert.
              - **Tokenizer:**
                - Nur CPU, modellspezifisch oder geteilt.
                - Kodierung Anfrage/Passage, Modi Präfix/Mehrvektor, max. Länge, Maske.
                - Mehrvektor-Anfrage: Marker plus Padding mit Maskentoken auf feste Länge.
                - Mehrvektor-Dokument: Marker, Kürzen auf max. Länge, Padding wird verworfen.
                - Ausgabe sind 32-Bit-Token-IDs. Das genügt der GPU, also kein CPU-Gather und kein Mapping.
              - **Gewichte:** safetensors per mmap, zero-copy auf Rohbytes. Kopie in die Arena der jeweiligen Subengine.
        - id: NnvA.rlYc
          excert: "## Geräte, Lanes, Speicher"
          children:
          - id: NnvA.rlYc.aR3n
            code: |
              ### Geräte und Kontexte

              - Gerätehandle: Ordinal bzw. CPU.
              - GPU: ein Prozess, ein Primärkontext, mehrere Streams.
              - Lane (Ausführungskontext): Stream, Priorität, Events, eigener Parameterblock, Workspace.
              - Übergaben zwischen Lanes nur über die Queue.
          - id: NnvA.rlYc.UVna
            code: |
              ### Speicher

              - Der Allokator reserviert (Gerät, Bytes, Ausrichtung) als Region und gibt sie frei. Auflösen nur intern.
              - Region = Handle aus Arena, Offset, Länge und Generation, kein Zeiger. Die Generation entwertet Handles nach Verdrängen und Neuladen.
              - Layout: Form, Strides, Datentyp (eigene Enum).
              - Arenen nach Lebensdauer:
                - Gewichte: langlebig, frei nur beim Entladen.
                - Segmente: gestreamt, verdrängbar.
                - Workspace je Lane: kurzlebig.
                - Pinned-Staging für Kopien in beide Richtungen (entfällt auf der CPU).
                - Parameterblock je Lane: klein, fest, für dynamische Kernelparameter.
              - Das VRAM-Budget wird zur Laufzeit abgefragt.
              - Die Arena wird lazy beim ersten Laden nach Budget angelegt. Vergabe über Freiliste, Adressen sind 64-Bit-Offsets.
              - Das Budget plant den kurzen CoW-Doppelbedarf ein.
              - Kein Allokieren oder Freigeben von VRAM im Betrieb, weil es das Gerät implizit synchronisiert.
              - Stream-geordnete Wiederverwendung: Eine Region wird erst frei oder überschrieben, wenn alle nutzenden Streams ihr Event erreicht haben.
              - Datentyp gilt je Gerät und ist je Index fest.
              - Kopien laufen über einen eigenen Copy-Stream mit Pinned-Staging, getrennt vom Compute-Stream.
              - Laufzustand: ein Event je Batch, im persistenten Modus ein Fortschrittszähler in mapped RAM.
        - id: NnvA.nMt9
          excert: "## Index, Manager, Synchronisation"
          children:
          - id: NnvA.nMt9.9Sce
            code: |
              ### Index

              - Kann eine Struktur kapseln, eine mmap-Datei sein oder intern Bytepuffer bzw. Spaltenformate nutzen.
              - Hat ein eigenes Modell (Dateien, Gleitfenster, AST-Knoten, Chunks, Kaskaden, Fraktale). Der Kern kennt es nicht.
              - Eigenes Objekt: RAM- und persistente Darstellung sind dieselbe Instanz, der VRAM hält nur einen Spiegel. Die Richtungen sind agnostisch.
              - Kennt weder Subengine noch Profil noch Kernel und ist eigenständig nutzbar. Liefert nur Änderungsmeldungen, Struktur und Stempel.
              - Einzige Modellkompatibilität: Modell-ID und Dimension im Kopf. Vektoren verschiedener Modelle sind nicht vergleichbar. „Erzeugendes Profil“ ist höchstens optionale Diagnose.
              - Wird lazy beim ersten Zugriff geladen.
              - Eintrag: ID, Stempel, Payload. Datei-Payload: Dateiname, Start- und Längen-Offset.
              - Dateien im Parquet-Format mit Arrow-Schema.
              - Perspektivisch: Zugriffsmethoden Zentroid, Präfix, Teilbaum, Bereich.
          - id: NnvA.nMt9.wetR
            code: |
              ### Drei Schichten

              - **Index:** Einträge, Vektoren, eigene Traversalstruktur.
              - **Manager:** Zuordnung Eintrag → Segment/Slot, Residenz, Update-Queue. Zuständig für Upload, Verdrängen, Update und die Rückabbildung Adresse → Eintrag.
              - **Kernel:** nur Segmente, Adressen und Offsets. Keine Eintragsidentität, keine Traversierung.
              - Der Manager gehört zur Subengine, nicht zur Fassade oder zum Index. Er wird mit Subengine und lazy aktiviertem Index konstruiert.
              - Der CPU-Manager liest den Index direkt (der RAM ist die Primärinstanz) und hat fast nichts zu tun.
                - Ausnahmen: Residenz bei mmap-Indizes, die größer als der RAM sind, und Entladen nach Leerlauf.
                - Dafür gibt es Prefetch mit Hinweis an das Betriebssystem.
          - id: NnvA.nMt9.vRR0
            code: |
              ### Kernel-Schnittstelle und Layouts

              - Der Kernel liefert nur Adresse/Offset und Score. Die Form ist ein Implementierungsdetail. Während der Berechnung gibt es keine Kommunikation.
              - Festes Layout (Stride): Eintragsgrenzen per Arithmetik.
              - Variables Layout: Offset-Tabelle aus Präfixsummen, vom Manager gebaut.
              - Der Kernel traversiert nie. MaxSim aggregiert je Eintrag über Stride oder Tabelle, ohne Identität.
              - Eine Kandidatenmenge ist ein variables Layout, egal ob die Tabelle auf kompakte Kopien oder bestehende Segmente zeigt.
              - Rückabbildung durch den Manager: bei festem Layout per Arithmetik, bei variablem per Binärsuche oder Intervall-Map auf Arena-Offsets.
          - id: NnvA.nMt9.E4L5
            code: |
              ### Segmente und Slots

              - Segmentsicht: Basis (Region), Slot-Anzahl, Stride, Datentyp, Generation.
              - Slot fester Größe: max. Tokens × Dimension × Datentypgröße. Bei variabler Länge gibt es Slot-Klassen je Segment (z. B. 32/64/128), damit der Kernel ohne Lookup auskommt.
              - Je Slot: gültige Tokenzahl und Gültigkeitsbit (gelöscht, unbefüllt). Padding wird mit −∞ maskiert, nicht mit 0.
              - Segment-Basisadressen gehen als kleine Tabelle über Segmente (nicht Einträge) an den Kernel.
              - Schreiben: Der Manager vergibt den Slot vorab, der Encoder schreibt direkt hinein, das Gültigkeitsbit wird erst nach dem Event gesetzt.
              - Insert/Update: neuer Slot, danach das Bit des alten löschen.
          - id: NnvA.nMt9.oRUi
            code: |
              ### Manager-Disziplin (nie den Kernel blockieren)

              - Der Manager kennt den Laufzustand des Kernels und ändert nur in Lücken (Batch-Ende, Kommunikationsslot), nie unter dem Kernel.
              - Atomar getauscht wird nur ein 8-Byte-Zeiger:
                - Größere Strukturen werden per CoW neu angelegt, dann wird der Zeiger getauscht.
                - Hierarchie: Wurzelzeiger → Segmenttabelle → Segment (Basis, Layout, Offset-Zeiger).
                - Gilt für Lookup-Tabellen und ganze Segmente. Getauscht wird, sobald die Subengine dort nicht mehr liest.
              - Ein In-place-Update in einer Lücke ist trivial. Im persistenten Modus kann der Kernel einen halb aktualisierten Vektor lesen (gemischt, aber gültig). Das ist bewusst akzeptiert und dokumentiert.
              - Lesezeitpunkt des Zeigers:
                - Normaler Start: Der Zeiger ist Kernelargument, ein Tausch wirkt ab dem nächsten Start.
                - Persistenter Ringpuffer: Lesen einmal je Arbeitseinheit mit Acquire. Der neue Tabelleninhalt muss vorher sichtbar sein (Event oder Fence).
              - Blockierende Index-Reads (Page Faults, I/O) laufen im Blocking-Pool, nicht im Async-Runtime-Thread. Prefetch überlappt I/O und Kernel.
          - id: NnvA.nMt9.vjG3
            code: |
              ### Kommunikationsslot (feste Reihenfolge)

              1. Kernel-Ausgaben lesen: Bereiche den Einträgen zuordnen, Commit am Index, eigene Stempel eintragen.
              2. Ergebnisse auflösen: Adresse → Eintrag.
              3. Update-Queue anwenden. Das ändert die Abbildung und kommt daher zuletzt.

              - Jedes Ergebnis sieht den Abbildungsstand seines Batches. Der Manager repräsentiert den VRAM, also ist eine gemeldete Adresse aktuell. Keine Epoche und keine Sequenznummer im Kernelprotokoll.
              - Status beim Auflösen:
                - Im Manager vorhanden, im Index entfernt → verworfen.
                - Update in der Queue → „veraltet“ (Diagnose, kein Fehler).
                - Sonst normal.
              - Änderungen bleiben in der Update-Queue, bis sie ausgeführt sind.
          - id: NnvA.nMt9.Mz5R
            code: |
              ### Indexaufbau durch Kernel

              - Der Manager vergibt vorab einen Arena-Bereich. Der Kernel schreibt per Cursor hinein und allokiert nie.
              - Am Batch-Ende meldet der Kernel die belegten Bereiche. Reicht der Platz nicht, liefert er ein Teilergebnis und erhält den nächsten Bereich.
              - Im nächsten Kommunikationsslot: Zuordnung und Commit am Index.
              - Embedding-Ringe liefern Segmente, MaxSim-Ringe Treffer. Indexieren während der Suche geht, weil Schritt 1 vor Schritt 2 liegt.
          - id: NnvA.nMt9.BRJO
            code: |
              ### Synchronisation und Echo-Vermeidung

              - Zustandsbasiert: Das Signal weckt nur, der Manager vergleicht Stempel.
              - Verglichen werden nur residente Einträge. Nicht geladene brauchen nichts, weil das Laden ohnehin den aktuellen Stand liest. Der Managerzustand skaliert mit dem geladenen Teil.
              - Das Signal wird vor dem Scan quittiert, sonst geht eine Änderung während des Scans verloren.
              - Ladereihenfolge: Stempel → Daten → bei mmap Stempel erneut prüfen, bei Abweichung wiederholen.
                - Umgekehrt würde ein neuerer Stempel zu veralteten Daten eingetragen. Das ist die einzige unsichere Richtung.
                - Ein überzähliger Reload ist harmlos.
              - Echo-Unterdrückung:
                - Der Stempel des eigenen Schreibens kommt aus dem Commit-Rückgabewert (Gleichheitsvergleich), nicht aus späterem Lesen.
                - Ohne Rückgabewert entsteht höchstens ein redundanter Upload (sichere Richtung).
              - Zwei Subengines, gleicher Eintrag: Der andere Manager sieht einen abweichenden Stempel und lädt nach. Beide konvergieren.
              - Entfernen und Neuanlage: Abgleich mit der Stempel-Gesamtliste oder per Einzelabfrage (leer bei entfernten Einträgen).
              - Mehrere Abonnenten (GPU-Manager, Persistenz-Timer, CPU-Manager) haben je eigenen Zustand.
          - id: NnvA.nMt9.kdRx
            code: |
              ### Residenz und Laden

              - Lazy und scope-getrieben: nur das, was ein Task braucht.
              - Granularität:
                - dicht → ganze Segmente
                - dünn → Gather in einen temporären, kompakten Puffer im Pinned-Staging, dann eine einzige Kopie
                - sehr klein → zero-copy aus mapped RAM
                - Die Dichteschwelle legt die Managerimplementierung fest.
              - Staffelung:
                - Zusammenfassungen (Zentroide, Präfixtabellen): klein, zuerst geladen, am längsten gehalten.
                - Vektorsegmente: warm, verdrängbar.
                - Rest: nicht geladen, kostet nichts.
              - Aggregation: Tasks auf demselben Index werden über die Vereinigung ihrer Scopes gebündelt und einmal geladen.
              - Single-Flight: Gleichzeitige Loads desselben Bereichs laufen als ein Load mit mehreren Wartenden (wie die Lazy-Init von Modellen).
              - Die Segmentgröße legt der Manager nach VRAM-Budget fest. Sie ist keine Eigenschaft des Index.
              - Überlappende Einträge: geteilt (spart VRAM, komplexer) oder dupliziert (einfach, teuer). Design-Entscheidung des Managers, kein Vertrag.
        - id: NnvA.bYPH
          excert: "## Encoder, Kernel, Scoring"
          children:
          - id: NnvA.bYPH.opHW
            code: |
              ### Encoder

              - Ein geladener Encoder ist Architektur (Code) plus Gewichte (Daten) auf einem Gerät, als Objekt entladbar.
              - Phase 1 nutzt Bibliotheks-Rümpfe (BERT, ModernBERT u. a.) über den Adapter. Für ColBERT-artige Modelle gibt es dort kein Modul, daher Rumpf plus eigener Projektionskopf.
              - Projektionskopf: lineare Schicht (z. B. 768 → 128), Gewichte aus dem Checkpoint. Wo das Modul liegt, ist je Checkpoint zu prüfen.
              - L2-Normierung ist ein eigener Kernel am Encoder-Ende. Sie läuft einmal beim Schreiben, nicht im Scorer, und gleich für Anfrage und Dokument.
              - Ausgabe: Token-Region → Ausgaberegion.
                - In Phase 1 rechnet die Bibliothek. Ein dünner Schreibkernel liest den Gerätezeiger des Ergebnistensors und schreibt normiert und konvertiert in den Slot.
                - Der Tensor lebt bis zum Schreib-Event.
              - Batching: Token-Budget statt Task-Anzahl, Längen-Bucketing, Padding auf gemeinsame Länge.
              - Batchgröße aus Token-Budget, Längen-Bucket und Deadline je Klasse. Die max. Batchdauer begrenzt die Anfragelatenz.
              - Ergebnis über einen einmaligen Kanal je Task plus Event/Notify. Der Batch merkt sich die Zeilen-Offsets je Task.
          - id: NnvA.bYPH.zj9O
            code: |
              ### Kernel

              - Register: (Name, Datentyp, Architektur) → geladene Funktion. Quellen:
                - JIT für die Zielarchitektur
                - vorkompilierter Binär-Fallback bei zu altem Treiber
                - Bibliothekskernel
              - Zur Übersetzungszeit fest: Datentyp, Dimension, Kachelgröße (Varianten als eigene Funktionen).
              - Dynamisch über den Parameterblock: Slot-Indizes, Zähler, Segmenttabelle, Anfragelänge, Kopf und Ende.
          - id: NnvA.bYPH.u70v
            code: |
              ### MaxSim und Top-k

              - Die Op erhält einen Slot-Bereich (Segment, von, bis) und einen Anfrage-Batch und liefert Scores je Slot.
              - Phase 1: Kachelkette aus Bibliotheksoperationen (MatMul, Maske, Max, laufendes Max über Token-Kacheln, Summe über Anfragetokens). Die Zwischenmatrix ist durch die Kachelgröße begrenzt.
              - Später ein fusionierter Kernel ohne Zwischenmatrix im VRAM, hinter derselben Op.
              - CPU: Schleife je Slot mit laufendem Max je Anfragetoken, SIMD, keine Matrix über Slots.
              - Die Dokumentseite ist maskiert, die Maskentokens der Anfrage zählen mit.
              - Top-k wird je Abschnitt lokal reduziert, das Zusammenführen läuft auf der CPU.
          - id: NnvA.bYPH.bRrc
            code: |
              ### Arbeitsabschnitte und Anfrage-Batching

              - Ein Abschnitt ist die Planungseinheit mit Zeitbudget. Seine Größe richtet sich adaptiv nach dem gemessenen Durchsatz.
              - Unterbrechung nur an Abschnittsgrenzen. Anfragen überholen Indexier-Abschnitte.
              - Eine Kachel wird gegen alle wartenden Anfragen bewertet, um die Lesekosten zu amortisieren.
        - id: NnvA.Fugy
          excert: "## Präzision, Kalibrierung, Profile"
          children:
          - id: NnvA.Fugy.kKSp
            code: |
              ### Abstrakt

              Jede Subengine zeigt, welche Rechenvarianten ihre Hardware bietet (Fähigkeitenmenge). Die Kalibrierung misst je Modell die daraus gebildeten Kombinationen nach Laufzeit und Abweichung von einer f32-Referenz. Aus der Pareto-Front entstehen Profile: unbenannte Rechenkonfigurationen mit einer Position zwischen 0 (schnellste) und 1 (präziseste). Ein Task gibt die Präzision als Wunsch auf derselben Skala an, und die ausführende Subengine wählt das nächstliegende ihrer eigenen Profile. Das Ergebnis wird je Maschine gespeichert, gemessen wird also nur einmal.
          - id: NnvA.Fugy.mt5H
            code: |
              ### Begriffe

              - **Achse:** einstellbarer Parameter eines Rechenpfads (z. B. Operanden-Datentyp, Kachelgröße).
              - **Kombination:** je Achse ein Wert, also ein konkreter Rechenpfad.
              - **Abweichung:** Distanz der Ausgabe einer Kombination zur f32-Referenz.
              - **Pareto-Front:** Kombinationen, die von keiner anderen zugleich in Zeit und Abweichung übertroffen werden.
              - **Profil:** aktivierte Kombination der Front mit Position 0–1, gültig je (Modell, Subengine).
              - **Wunsch:** Präzisionsparameter des Tasks, Float 0–1.
          - id: NnvA.Fugy.CMLT
            code: |
              ### Invarianten

              - Zwischen CPU und GPU gibt es keinen Rundungs- oder Datentypvertrag. Bitgleiche Reproduzierbarkeit ist kein Ziel: Tests prüfen Schranken, nicht Gleichheit.
              - Präzision ist ein Wunsch, keine Zusicherung. Bei aktivem Profil ist der Wunsch immer erfüllbar, ohne Fehler und ohne Warten. Der einzige Fehler ist NaN.
              - Die Skala ist relativ je (Modell, Subengine). Derselbe Wert bedeutet auf CPU und GPU nicht dasselbe Genauigkeitsniveau.
              - Profile entstehen nur aus Messungen. Es gibt keine Profilnamen, keine Profil-Enum und keine künstlichen Profile.
              - Außerhalb der Subengine kennt niemand Profile, nur den Wunsch als Task-Parameter:
                - Fassade, Task-API, Planner und Queue: kein Profil-Prädikat beim Claim, keine Konsistenzbedingung zwischen Tasks.
                - Die Lastverteilung folgt allein dem realen Fortschritt der Lanes, nie den Durchsatzwerten aus der Kalibrierung.
                - Index: Die einzige harte Bindung sind Modell-ID und Dimension. Ein „erzeugendes Profil“ ist höchstens Diagnose.
              - Rechenpfade werden nur über den Abgleich gewählt. Es gibt keine stille Ersetzung durch andere Rechenpfade und keine Laufzeitprüfung je Batch, denn ein Batch ändert weder Kernel noch Index noch Gewichte.
          - id: NnvA.Fugy.G3AF
            code: |
              ### Fähigkeitenmenge

              - Je Achse die verfügbaren Werte. Achsen und Werte sind je Hardware erweiterbar, ohne Änderung an Fassade oder Task-API.
              - GPU (Beispiele):
                - Operanden f32/f16
                - Akkumulator f32/f16
                - Scoring f32/f16/int8 (dp4a)
                - Fusion an/aus
                - Batch- und Kachelgröße
              - CPU (Beispiele):
                - Operanden f32, f16 mit Umrechnung auf f32
                - Scoring f32/int8
                - Threads, Kachelgröße
              - Zahlenachsen (Batch, Kachel, Dichte) haben einen gemessenen Wert statt einer statischen Werteliste.
                - Dichte: Anteil (Promille) der angefragten Bytes eines Segments, ab dem der Manager das ganze Segment lädt, statt einzelne Einträge einzusammeln. Enthält ein Profil diese Achse, überschreibt es den Standardwert des Managers.
          - id: NnvA.Fugy.NiQV
            code: |
              ### Kalibrierung

              - Eine eigene Komponente (Calibrator) übernimmt Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung und Persistenz.
              - Ablauf:
                1. Kombinationen aus der Fähigkeitenmenge aufzählen (kartesisch, mit Pruning).
                2. Jede Kombination als Mini-Benchmark messen und dabei Zeit und Abweichung erfassen.
                3. Ungültige Kombinationen verwerfen: NaN/Inf, degenerierte Ausgabe (konstante Vektoren, Norm außerhalb des plausiblen Bereichs) und Abweichung über der konfigurierbaren Maximalabweichung. Verworfen heißt nur nicht aktiviert, es ist kein Fehler.
                4. Die Pareto-Front aus Zeit und Abweichung bilden.
                5. Profile ableiten und das Ergebnis speichern.
              - Messmethodik:
                - Es zählen nur Relationen zwischen Kombinationen, keine Absolutwerte. Auch die Stabilität wird an Verhältnissen geprüft.
                - Mindestens 3 Wiederholungen je Kombination, verschränkt gemessen (nicht A komplett, dann B), damit Lastschwankungen alle gleich treffen.
                - Median oder Minimum statt Mittelwert, denn Last verzerrt nur nach oben.
                - Adaptiv nach Streuung (Variationskoeffizient oder relative Spannweite):
                  - Streuung klein: stabil, fertig.
                  - Samples intern verrauscht: mehr Samples je Wiederholung.
                  - Wiederholungen driften auseinander, Samples stabil: ganzen Durchlauf wiederholen.
                - Abbruch bei Stabilität, nicht nach fester Zeit. Harte Obergrenze (Wiederholungen oder Zeitbudget): Beim Erreichen gilt der beste Zwischenstand, als instabil markiert, ohne zu blockieren oder abzubrechen. Instabile Ergebnisse werden bei einer manuell gestarteten Kalibrierung nachgemessen.
                - Niedrige Priorität. Die GPU kennt keine Preemption, daher bleiben Testset und Einzelläufe kurz, damit wartende Tasks nicht verzögert werden.
                - Das Testset enthält Längenvarianz bis zur maximalen Sequenzlänge. Es prüft die Verarbeitbarkeit (Speicher, Überlauf), nicht die Retrieval-Qualität.
              - Pruning: Gebraucht wird nur die Front.
                - Achsen mit unabhängigem Effekt getrennt messen (z. B. Batch und Kachel getrennt vom Datentyp), dann nur die Gewinner kombinieren.
                - Dominierte Kombinationen früh abbrechen.
              - Die Messfunktion ist austauschbar: eine Attrappe für Tests, die realen Kernel im Betrieb.
          - id: NnvA.Fugy.uJHw
            code: |
              ### Profilbildung

              - Profile ergeben sich allein aus der Streuung der Pareto-Front, Anzahl 1 bis n.
              - Zu nahe Punkte werden zusammengefasst.
              - Die Streuungsschwelle ist die einzige Konfiguration für die Profilanzahl. Sie gilt auf der normierten Skala und ist damit modell- und hardwareunabhängig.
              - Redundante Punkte (praktisch gleiche Zeit und gleiches Ergebnis, z. B. gleicher Emulationspfad) werden nicht aktiviert.
              - Position:
                - Zeit (z. B. logarithmisch) und Abweichung auf 0–1 normieren.
                - Die Bogenlänge entlang der Front berechnen.
                - Schnellstes Profil = 0, genauestes = 1, die übrigen proportional zur kumulierten Distanz (nicht nach Rang, das verzerrt die Abstände).
                - Bei genau einem Profil gilt 0,5.
              - Die Ordnung kommt aus der Messung. Reduzierte Genauigkeit, die durch Emulation langsamer ist, wird herabgestuft oder nicht aktiviert.
          - id: NnvA.Fugy.v7I5
            code: |
              ### Wunsch und Abgleich

              - Werte außerhalb von 0–1 werden geklemmt, NaN ist ein Fehler.
              - Es gewinnt das Profil mit dem kleinsten Abstand |Wunsch − Position|, bei Gleichstand deterministisch das genauere.
              - Jede Subengine gleicht nur gegen ihre eigenen Profile ab.
          - id: NnvA.Fugy.Rwg3
            code: |
              ### Laufzeit und Fehler

              - Ein inkompatibles oder gesperrtes Modell fällt erst beim ersten Task auf (lazy). Der Fehler geht an den wartenden Task zurück. Die Subengine merkt sich die Sperre für dieses Modell, Folgetasks prüfen nicht erneut.
              - Fehlerarten: inkompatibel, Kalibrierung instabil, kein aktives Profil, ungültige Präzision (NaN).
              - Protokoll: Ergebnis je Kombination, verworfene Kombinationen mit Grund, abgeleitete Profile (Anzahl, Positionen), gewähltes Profil je Task auf Debug-Ebene.
          - id: NnvA.Fugy.tdDL
            code: |
              ### Persistenz

              - Die Kalibrierung läuft einmal initial und wird je Maschine in einer Datei gespeichert. Die Erstkalibrierung darf deshalb lang sein.
              - Sie gilt je (Modell, Subengine), weil das Verhalten von Dimension und Sequenzlänge abhängt.
              - Fingerprint als Schlüssel: GPU-Modell, Treiber- und Plattformversion, CPU-Modell, Modell-ID, Engine-Version.
              - Zustände:
                - **kalibriert:** laden und verwenden.
                - **veraltet** (Fingerprint weicht ab): mit dem alten Ergebnis starten.
                - **fehlend:** konservativer Standard mit Warnung oder expliziter Kalibrierbefehl. Der Standard ist die genaueste gültige Kombination und gilt als einziges aktives Profil.
              - Zusätzlich gespeichert, für Diagnose und Nachmessung: Instabil-Markierungen, Verwerfungen wegen überschrittener Maximalabweichung, Pruning-Ergebnisse.
```
Result Stats: id=800208881, total: 14311, in: 9831, out: 227, reason: 78, read: 4253, total: 0
Thinking:
**Checking existing contracts**
Thinking Meta: {"type":"reasoning","id":"rs_07977dde3e04c674016b206330fda887d29f8441d6e90df2c0","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"}],"content":[],"encrypted_content":"gAAAAABrIGM2G_HbWQGKDRGADGucJ_CLeyLvIKhwLktWn7TMl9oV1CLBTQRJN6pZFMRN3bw2fa2rPXfDc6iHSeQUBVOFz8qOv_ULoRzgbtxLUX4LOJ7gsaSBzv0LwjEU6UsYmjXKBuWa8I-a6wQm3Ly7ssmzEoN_Iots9CdNfLiHfZ-nrCJ8KzvlxuzXp7OrCIUE251HCLu-11LBR5FvTJQ27lTu_nsFNB6sDHjW2mzLNGAZFHdKK8-ex0zqBL-DfjTI9tRSrr8vmjqck7rnYiBPF19pQIhRf9iP1B9-slUEPL4tRIlfYSWBsFFV-cUUaTIVYXTDOhAJQY_XyqFS4-bEt7_4FczAtpfaXDurGP03EtOitAFguiY366OjVIi-_65ZyteHXuQeRub5UqjaQm3xG_XIfSOWFoCz_dewdTIRQ9hQTZ8k1nTWsXlUJkbZlFZIuRzU1nEUvlTIGOSRneYEmIJ8jFSNjV78Vhi490qfljIaGlVFQgNe7OcQFd2KJyfQGhAxC4aLzxjj64MZj4ADVIkty0C3DKWGCxl0d76ZJrs1s2WebMzkHsiIFa8CBRQRwOY1rv-VWbnL7suw4f2Eu_4mLGhzlUw-AIIwsoCjqILgb4qWYHR0gtEWWyD9zxuerp-_FzNIPJnq9kRwNU87h8cR4yTcqnqs1O9SoO2ER8XqfaitubOd-kbzXJXU7eSYJaJNyvNl0L4DZ0HM9DuxOskglixd_5LGXVxPPVyu4Tv4W_EkPEaKXWdRs_AtjTjCYbwwCnBKvye_m3hCSV6zucnfvZnprbtUcz3GYn8J1xT_LIOOu5TO648IT21HC8aLFIpvPO_3fvgWePqLx0AIUtaXjV-2BuVjZ--VwUJVqdaNyqyG9o-P3LC8v_YI-XGpEphLjWoGaS5cLgDGyKrUyD2mxEReIc7HNjnRxdKV-LGMKixVD3U5rlGUiCqypZvV0-_3PEQXsLj91hzNuEj1CJyhGaHGb6cTTDGK_hMWm5EoFGxzcQX54rFSIBPGW-lsYHJcGA31cDDlLKdZJ59xNkOIk0hn_t5rRdCkx18rT-JQulniWFTgSeCcKHx9tHngk1zl5n1Ra8EXb_1RZcJJmKY3E5a_ZrlBX9qWOYQNyER6Zhvm-6HBEdrfrFuVfzFpTKfffAzQbZ5d0xRQ4osEUdvqetpvvfIAnUc6u6PYiM7mIOVPp-6-zF1BoLOdevr2W_mA-N-Azcvjgg5bciS5pqTLJCMVCbxYnNEBIHUVdaYU4n1WpFCEYZagsPcJy6n0500MxfCtS2xPCZZJvNV0s7kMG2Rmmm_m0PhY9aQo1oiO7fbgWLXt21vuoDJsjj3PKJjM0-eOmr4sXoXlcK8tncmC0VBP68k6hUFhycTYL9nHR6rVDwtJJgAL5qKnlYOzqh07HPhp1fZWq2ujuTAEz4qlaR1ajNE-9n0r-MZXn0E5ZXm-9zzi6XqADL0RdYNIrJTQ7DtlTbzvIkcTVpOoWGXgDo3cIcjNjSk6X9oEH77RAnbTNNaxc5kmduAyb893soF7E2CYBbpNJDxrel5YQmqPZ5IyoY1UmIQZwrWT0MzWJcRSVb5ctXNR9tMg2e-fIu1bmQSwuw0fdssLJn1L1xRJqHIu64gmVassUKMS5_4zDHBhEHimQWnUrW63tMWu8kfBvjMq-GA5Cyd1GBgc9mD77t7r_t4s7d2-UBHTK_-5d0qvCUiRMOeIpVoUXW2UrqOUCwa6NqB0Wm--CQHsRcrYs1Fcqt0qZVi9MUcyh929LiUD-B3Au8Qh51uBZPZVLqJeYdWNWWpzk7U1zY554Ds2Jefa-dt1HwkmM0gtcaXD5jGDfxaWWYd3GXZH8CsCtOyW-bEEwAZiwX3u-VTFeXPhx0U4276U_mRRkGNVrBeS5I4txW--Bp8biXnpfQtg6mBjpzXZv2Ljku2HLTAqSvR_Skqi6sy7aCqV60SJpR81q4IVZDPUXcxqImBkMtkLSDAQXzUjMOOvVi-lAn0XDI2k-aADcwE4Jc0Gy5ismYAyK5kBtNVCiWoG5VB2aVpGbK2ZG7_XqVjogptG8GEbM33IIucrfhpnu1khqR8MbxFk_NiACDpvkuFpsVxk3WUnX-mUlxmBlutBM3xRSij9Vbg1J0Lo8KbDHvgIpqcL0TUJ_TwFJhykBKRqu3yJ_lPdfbefWPNjWGlq3jQwjWkGe_SveguT7onptmgFYWDucygODWTYeuQw-63gU1bEexzpKdXWm5flQqlvMPbGZfK3FNZibuamIiEpgC2BxlLEbcIstK9ij2EMn064bNDiNCJ_nP8ZTWMbvz7jB--TZXFwUqojJC-naUNYu08WiWluzWHVeXDGOS56MJeVBCnBBA9UtOyejEH3OMXd9vjj1bAfVYWTvtqQ6IwQhpbXzNkhOz_V11ZhWDRIlfxq89weDZ3y_ivef8GP7z1lWmwbm65aIiDztpZvFnCs5ZtEEx70rRKm4LWp7wB8qf6kzPZ3uvRbei4Hk3I85hjKqJGp9NZ-Qyw6z177aCpZuBAWrG3autfQIUhW8aZlcvpH9TSGYK4TNDcMvjoZOBOgg9GJ5psVXmg1x7ZmVvQ1MtpmSloaj-zmRbWDZaLg5ywoeHGTEal3oA3zPidvxQwMdsx2R-eiqvmnNiLI3uUSnwKjgllXhBUcK86Oks9XLTjEVegy354x66ZYwiCxDV6sT5om9m1IGnh-qd0XVKIL9tPUC59fgxN1NQYWemBNYKbRor5xJ7QN2mJYhswAMKRlzdHbZngt3BOUwDa2DtmpRUPVF67tj-LvPuLZicoNxEp_jiZj0Vh2__uwy-KG2WPuuvUwDafHVt8tCPprMUAdJX7l0uJveRq7zJ6xUcqh-3xI0yXvf2rjyMm4CWOlWXzY5E5dmAElSvQHNpYZe4tRuL9hy3faNj_GZ_Bom6t6CY-FAKcs83Z8tjlDn5irZsB0KrnA6u8SzajjwvEW1n3t8v9PIrG8bm7byHKpNLxuCv7YZ7hmNqKoUpaQX3orlDgo38lO9kf9N3eg55nZim7ajAAIOkX-1robheFUnO4JWkzCpFW80P9yYzAJVOEyp99AS_TtMicXinM4swu6dyZVpuj9oLlqdLAEbAskfV_VLll5sd_Zz0uPT-a9p8POjUuoriQqWA7sTvtb53DC9OGNpHtU4x34X1GZvey51opiuaSTFW60ONfVNb5RRudK6RcUZf93gfKn7ENV_nlVh5tnAeTHEbXE79U1agiytgnqlGpNq6VQ5Ole1sn3wMD2EgPqEn4JZIjPp69oU_Gibcxd7UYqz2utP61wcmObTxn5oKR271yxoQNzG9ftUYPBTwDIYDk04vmcsT4422My4E-0CrUoyGJmojbr15fGkynyzHTlcPPI2J2YTMmkq5hDZk_JYr5LANlhHQjfOXFaOXf5LyRYi09DWHUqua2EPlnsCj45ZEwEVAGGSQoyXRBW1t3V2ye6pmdcb-PZM3Edk-_L1gTLhZ6OiQ1pZ6WeTU8Mz5YKmqN3OuI-yIPkKSIprU70ciqHhvfxtQH9R84YtYy8sxLm25k7R_Xu9gwSku0m5u6KX5_f25-T_2vsuaEO0hbqLPAN3DL1osVvwugjhbIZUViht0ixOaG-c89ueLpA_6rgvVd_LXCBdL09KS-l8_ZrjIwg5IZOZy31vgRIILvy5i70CZP1LOQ2xe4NYc3UVPv0mMqiIgm6bTtV2dqY6lHSyC-pV16_MUflBXTno2Xi_bA3Bzqolc8o-6kJJhIewUafknA1Z5G0LnUqN3x16MfsacVce489dO8sSnCz8xFeu98GM3xa2hQ23L_doBu8_9eet2DvWsWlCe3J0FeuWiEKrtKCN0gbLm4icBAs3jcG7AjbsoKGpf6HS3Ia4I22EDuDF-wnrOHzeCNpJl4ChdqT9ixRXY_hViNH0B6TYNv5Z6r1MW85tq6hE3YIn-M="}
Tool:
```yaml
id: call_6591e2bbf75c465ead847234fa406448
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src
    pattern: struct Precision|struct CalibrationStore|enum StalePolicy|struct Fingerprint|struct ProfileSelector|fn resident_gpu_setup|pub (async )?fn open\(
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - .bin
    - model
    limit: 24
  reason: "Ich gleiche die Vorgaben des Abstracts mit den vorhandenen Präzisions-, Cache- und Open-Verträgen ab, damit der neue Prompt Abweichungen ausdrücklich behandelt."
```
/call call_6591e2bbf75c465ead847234fa406448
ToolResult:
```yaml
id: call_6591e2bbf75c465ead847234fa406448
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/resident/src
      matches:
      - path: a/fingerprint.rs
        matches:
        - "pub(crate) struct Fingerprint {"
      - path: a/precision.rs
        matches:
        - pub struct Precision(pub(crate) u8);
      - path: a/precision_error.rs
        matches:
        - pub(crate) struct PrecisionError(pub(crate) &'static str);
      - path: a/profile_selector.rs
        matches:
        - "pub(crate) struct ProfileSelector {"
      - path: c/precision_profile.rs
        matches:
        - "pub(crate) struct PrecisionProfile {"
      - path: e/calibration_store.rs
        matches:
        - "pub(crate) struct CalibrationStore {"
      - path: s/impl_resident_open/impl_resident_open.rs
        matches:
        - "pub fn open(config: ResidentConfig) -> Result<Resident, ResidentError> {"
      - path: s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
        matches:
        - pub(crate) fn resident_gpu_setup(
```
Result Stats: id=1246931659, total: 14694, in: 464, out: 149, read: 14081, total: 0
Tool:
```yaml
id: call_400dbd74c7f7444c8ff4adb3a4fdcabd
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/e/calibration_store.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/a/fingerprint.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/a/precision.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/a/profile_selector.rs
  reason: "Ich prüfe insbesondere die tatsächlichen Cache-Zustände und den öffentlichen Präzisionstyp, damit der Ersatzprompt keine unbeabsichtigte API- oder Policy-Änderung verlangt."
```
/call call_400dbd74c7f7444c8ff4adb3a4fdcabd
ToolResult:
```yaml
id: call_400dbd74c7f7444c8ff4adb3a4fdcabd
result:
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/e/calibration_store.rs
      nodes:
      - id: BQZiPz|XczhXg
        code: |
          use crate::d::background_pool::BackgroundPool;
          use crate::a::in_flight_key::InFlightKey;
          use std::collections::HashSet;
          use std::path::PathBuf;
          use std::sync::Arc;
          use std::sync::Mutex;
      - id: CalibrationStore
        code: |
          /// Send + Sync; shareable via `Arc`.
          pub(crate) struct CalibrationStore {
              pub(crate) dir: PathBuf,
              pub(crate) pool: Arc<BackgroundPool>,
              pub(crate) in_flight: Arc<Mutex<HashSet<InFlightKey>>>,
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/a/fingerprint.rs
      nodes:
      - id: 0QZSms|7TEX1Q
        code: |
          use std::clone::Clone;
          use std::cmp::Eq;
          use std::cmp::PartialEq;
          use std::default::Default;
          use std::string::String;
      - id: Fingerprint
        code: |
          #[derive(Clone, Debug, Default, PartialEq, Eq)]
          pub(crate) struct Fingerprint {
              pub(crate) schema_version: u32,
              pub(crate) subengine: String,
              pub(crate) gpu_name: String,
              pub(crate) compute_capability: String,
              pub(crate) driver_version: String,
              pub(crate) cpu_features: String,
              pub(crate) model_id: String,
              pub(crate) engine_version: String,
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/a/precision.rs
      nodes:
      - id: 7hOnIB|Wd6ogd
        code: |
          use std::clone::Clone;
          use std::cmp::Eq;
          use std::cmp::Ord;
          use std::cmp::PartialEq;
          use std::cmp::PartialOrd;
          use std::marker::Copy;
      - id: Precision
        code: |
          /// Precision from 0 (fastest) to `u8::MAX` (most precise): the wish of a task and the position of
          /// a calibrated profile.
          #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
          pub struct Precision(pub(crate) u8);
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/a/profile_selector.rs
      nodes:
      - id: AeMEZn|EyyEmV
        code: |
          use std::default::Default;
          use std::sync::atomic::AtomicBool;
      - id: ProfileSelector
        code: |
          /// Per-subengine selector with a model-lock latch.
          #[derive(Debug, Default)]
          pub(crate) struct ProfileSelector {
              pub(crate) locked: AtomicBool,
          }
```
Result Stats: id=744602602, total: 15500, in: 829, out: 129, read: 14542, total: 0
Tool:
```yaml
id: call_1607d2be023f40089e4a8c570fcbb30b
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src
    pattern: "fn resolve\\(|impl ProfileSelector|Stale|fn from_wish|impl Precision \\{"
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - .bin
    - model
    limit: 40
  reason: "Ich ermittle, wie `resolve` fehlende und veraltete Records tatsächlich behandelt und wie der bestehende Selektor den Wunsch abgleicht."
```
/call call_1607d2be023f40089e4a8c570fcbb30b
ToolResult:
```yaml
id: call_1607d2be023f40089e4a8c570fcbb30b
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/resident/src
      matches:
      - path: a/completion_error.rs
        matches:
        - "StaleMapping,"
      - path: a/test/completion_error/error_display_communication.rs
        matches:
        - "assert_eq!(CompletionError::StaleMapping.to_string(), \"stale mapping\");"
      - path: b/allocator_error.rs
        matches:
        - "StaleRegion,"
      - path: b/backend_error_memory.rs
        matches:
        - "StaleRegion,"
      - path: b/hit_resolve_error.rs
        matches:
        - "StaleGeneration,"
      - path: b/impl_fmt_display_for_completion_error.rs
        matches:
        - "CompletionError::StaleMapping => f.write_str(\"stale mapping\"),"
      - path: b/impl_precision_fastest.rs
        matches:
        - "impl Precision {"
      - path: b/impl_precision_new.rs
        matches:
        - "impl Precision {"
      - path: b/impl_profile_selector_is_locked.rs
        matches:
        - "impl ProfileSelector {"
      - path: b/impl_profile_selector_new.rs
        matches:
        - "impl ProfileSelector {"
      - path: b/impl_profile_selector_unlock.rs
        matches:
        - "impl ProfileSelector {"
      - path: b/manifest_error.rs
        matches:
        - "StaleGeneration { current: ManifestGeneration, got: ManifestGeneration },"
      - path: b/map_error.rs
        matches:
        - "StaleMapping { base: Epoch, published: Epoch },"
      - path: b/impl_default_for_precision/a/impl_precision_most_precise.rs
        matches:
        - "impl Precision {"
      - path: b/test/allocator_error/display_texts_allocator.rs
        matches:
        - "assert_eq!(AllocatorError::StaleRegion.to_string(), \"stale Region\");"
      - path: b/test/backend_error_memory/allocator_errors_map_one_to_one.rs
        matches:
        - "BackendErrorMemory::from(AllocatorError::StaleRegion), BackendErrorMemory::StaleRegion"
      - path: b/test/backend_error_memory/display_texts_memory.rs
        matches:
        - "assert_eq!(BackendErrorMemory::StaleRegion.to_string(), \"stale Region\");"
      - path: b/test/backend_error_memory/error_display_texts_gpu.rs
        matches:
        - "assert_eq!(BackendErrorMemory::StaleRegion.to_string(), \"stale Region\");"
      - path: b/test/hit_resolve_error/error_display_hit.rs
        matches:
        - "assert_eq!(HitResolveError::StaleGeneration.to_string(), \"stale generation\");"
      - path: b/test/manifest_error/display_texts_manifest.rs
        matches:
        - "let e = ManifestError::StaleGeneration {"
      - path: c/impl_fmt_display_for_allocator_error.rs
        matches:
        - "AllocatorError::StaleRegion => f.write_str(\"stale Region\"),"
      - path: c/impl_fmt_display_for_backend_error_memory.rs
        matches:
        - "BackendErrorMemory::StaleRegion => f.write_str(\"stale Region\"),"
      - path: c/impl_fmt_display_for_hit_resolve_error.rs
        matches:
        - "HitResolveError::StaleGeneration => write!(f, \"stale generation\"),"
      - path: c/impl_fmt_display_for_manifest_error.rs
        matches:
        - "ManifestError::StaleGeneration { .. } => write!(f, \"stale Generation\"),"
      - path: c/impl_fmt_display_for_map_error.rs
        matches:
        - "MapError::StaleMapping { .. } => write!(f, \"stale Mapping\"),"
      - path: c/impl_from_allocator_error_for_backend_error_memory.rs
        matches:
        - "AllocatorError::StaleRegion => BackendErrorMemory::StaleRegion,"
      - path: c/table_swap_error.rs
        matches:
        - "StaleMapping { expected: Epoch, got: Epoch },"
      - path: c/verdict.rs
        matches:
        - "Stale { winner: EntryIdentity },"
      - path: c/test/table_swap_error/stale_mapping_display.rs
        matches:
        - "let e = TableSwapError::StaleMapping {"
      - path: d/impl_fmt_display_for_table_swap_error.rs
        matches:
        - "TableSwapError::StaleMapping { .. } => write!(f, \"stale Mapping\"),"
      - path: d/impl_profile_selector_is_satisfiable.rs
        matches:
        - "impl ProfileSelector {"
      - path: d/judge_consistency.rs
        matches:
        - "Verdict::Stale { winner }"
      - path: d/segment_arena_error.rs
        matches:
        - "StaleRegion,"
      - path: d/test/segment_arena_error/error_display_segment.rs
        matches:
        - "assert_eq!(SegmentArenaError::StaleRegion.to_string(), \"stale Region\");"
      - path: e/impl_fmt_display_for_segment_arena_error.rs
        matches:
        - "SegmentArenaError::StaleRegion => write!(f, \"stale Region\"),"
      - path: e/map_allocator_error.rs
        matches:
        - "AllocatorError::StaleRegion => SegmentArenaError::StaleRegion,"
      - path: e/memory_backend.rs
        matches:
        - "/// `StaleRegion` for foreign, not live, already pending or already freed regions."
      - path: e/test/device_transfer_error/error_display_texts_device.rs
        notice: 1 additional matches hidden
        matches:
        - "DeviceTransferError::Backend(BackendErrorMemory::StaleRegion).to_string(),"
      - path: e/test/gpu_manager_error/other_errors_become_transfer_with_the_cause_text.rs
        matches:
        - let e = GpuManagerError::Arena(SegmentArenaError::StaleRegion);
      - path: f/impl_resource_loader_for_normalizer_loader/a/impl_text_preprocessor_resolve.rs
        matches:
        - "pub(crate) fn resolve(&self, params: &NormalizationParams) -> ResolvedNormalization {"
      warnings:
      - "Limit of 40 matches reached (total 177); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
      - 97 files are hidden.
```
Result Stats: id=1738770237, total: 16814, in: 1359, out: 87, read: 15368, total: 0
Tool:
```yaml
id: call_3e907258e7214627af4e7d0a36e4a574
tool: list
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident/src
    pattern: (calibration_store|profile_selector|resident_example|impl_precision_new|missing_record|resolve_policy)
  reason: Ich lokalisiere die aufgesplitteten Implementierungsdateien für Cache-Auflösung und Profilauswahl.
```
/call call_3e907258e7214627af4e7d0a36e4a574
ToolResult:
```yaml
id: call_3e907258e7214627af4e7d0a36e4a574
result:
  results:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident/src
    entries:
    - "./a:"
    - profile_selector.rs
    - "./b:"
    - impl_precision_new.rs
    - impl_profile_selector_is_locked.rs
    - impl_profile_selector_new.rs
    - impl_profile_selector_unlock.rs
    - "./d:"
    - impl_profile_selector_is_satisfiable.rs
    - "./e:"
    - calibration_store.rs
    - "./f:"
    - impl_calibration_store_dir.rs
    - impl_calibration_store_new.rs
    - "./g:"
    - impl_calibration_store_save.rs
    - "./h/impl_calibration_store_resolve:"
    - impl_calibration_store_resolve.rs
    - "./h/impl_calibration_store_resolve/c/impl_calibration_store_load:"
    - impl_calibration_store_load.rs
    - "./h/impl_calibration_store_resolve/c/impl_calibration_store_load/a:"
    - impl_calibration_store_path_for.rs
    - "./h/impl_calibration_store_resolve/c/impl_calibration_store_request_calibration:"
    - impl_calibration_store_request_calibration.rs
    - "./h/impl_calibration_store_resolve/test:"
    - impl_calibration_store_resolve.rs
    - "./h/impl_calibration_store_resolve/test/impl_calibration_store_resolve:"
    - caps_calibration_store.rs
    - "./q/impl_batch_runner_for_gpu_score_runner/a/scoring_dtype/a/impl_profile_selector_select:"
    - impl_profile_selector_select.rs
    - "./q/impl_batch_runner_for_gpu_score_runner/a/scoring_dtype/a/impl_profile_selector_select/test:"
    - impl_profile_selector_select.rs
```
Result Stats: id=975383338, total: 17335, in: 417, out: 194, read: 16724, total: 0
Tool:
```yaml
id: call_f2ee4f7e31894595a3548d52980de5db
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/h/impl_calibration_store_resolve/impl_calibration_store_resolve.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/h/impl_calibration_store_resolve/c/impl_calibration_store_request_calibration/impl_calibration_store_request_calibration.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/a/scoring_dtype/a/impl_profile_selector_select/impl_profile_selector_select.rs
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/b/impl_precision_new.rs
  reason: "Ich lese die konkrete Resolve-Policy und Tie-Break-Regel, um sie im Handoff korrekt von neuen Anforderungen abzugrenzen."
```
/call call_f2ee4f7e31894595a3548d52980de5db
ToolResult:
```yaml
id: call_f2ee4f7e31894595a3548d52980de5db
result:
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/h/impl_calibration_store_resolve/impl_calibration_store_resolve.rs
      nodes:
      - id: rUGytv|DsVF2b
        code: |
          use crate::e::calibration_record::CalibrationRecord;
          use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
          use crate::e::calibration_store::CalibrationStore;
          use crate::c::capability_set::CapabilitySet;
          use crate::c::combination::Combination;
          use crate::a::fingerprint::Fingerprint;
          use crate::d::job_future::JobFuture;
          use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
          use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
          use crate::b::persist_error::PersistError;
          use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
          use crate::h::impl_calibration_store_resolve::b::most_precise_combination::most_precise_combination;
          use log::warn;
          use std::clone::Clone;
          use std::cmp::PartialEq;
          use std::option::Option::None;
          use std::result::Result::Err;
          use std::result::Result::Ok;
      - id: impl_CalibrationStore
        excert: "impl CalibrationStore {"
        children:
        - id: impl_CalibrationStore.resolve
          code: |2
                pub(crate) fn resolve(
                    &self,
                    req: &CalibrationRequest,
                    policy: MissingPolicy,
                ) -> ResolutionCalibration {
                    let fp = &req.fingerprint;
                    match self.load(&fp.subengine, &fp.model_id) {
                        Ok(record) if record.fingerprint == *fp => ResolutionCalibration::Calibrated { record },
                        Ok(record) => {
                            let recalibration = match self.request_calibration(req.clone()) {
                                Ok(future) => future,
                                Err(e) => {
                                    log::warn!(
                                        "recalibration not started subengine={} model_id={}: {e}", fp
                                        .subengine, fp.model_id
                                    );
                                    None
                                }
                            };
                            ResolutionCalibration::Stale {
                                record,
                                recalibration,
                            }
                        }
                        Err(e) => {
                            if let PersistError::Unreadable(m) = &e {
                                log::warn!(
                                    "calibration file unreadable subengine={} model_id={}: {m}", fp
                                    .subengine, fp.model_id
                                );
                            }
                            match policy {
                                MissingPolicy::ExplicitCalibrate => {
                                    ResolutionCalibration::Missing(MissingResolution::CalibrateCommand)
                                }
                                MissingPolicy::MostPreciseValid => {
                                    log::warn!(
                                        "no calibration subengine={} model_id={}; using most precise combination",
                                        fp.subengine, fp.model_id
                                    );
                                    ResolutionCalibration::Missing(
                                        MissingResolution::Fallback(
                                            most_precise_combination(&req.capabilities),
                                        ),
                                    )
                                }
                            }
                        }
                    }
                }
      - id: 0QcupJ|eY9P8e
        code: |
          #[cfg(test)]
          #[path = "test/impl_calibration_store_resolve.rs"]
          mod tests;
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/h/impl_calibration_store_resolve/c/impl_calibration_store_request_calibration/impl_calibration_store_request_calibration.rs
      nodes:
      - id: 18HJqs|fEQor5
        code: |
          use crate::d::background_pool::BackgroundPool;
          use crate::e::calibration_record::CalibrationRecord;
          use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
          use crate::e::calibration_store::CalibrationStore;
          use crate::a::fingerprint::Fingerprint;
          use crate::b::in_flight_guard::InFlightGuard;
          use crate::d::job_future::JobFuture;
          use crate::b::persist_error::PersistError;
          use crate::a::pool_error::PoolError;
          use crate::c::precision_profile::PrecisionProfile;
          use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
          use crate::h::impl_calibration_store_resolve::b::load_file::load_file::load_file;
          use crate::a::lock::lock;
          use crate::a::record_path::record_path;
          use crate::f::save_record::save_record::save_record;
          use log::info;
          use log::warn;
          use std::clone::Clone;
          use std::option::Option::None;
          use std::option::Option::Some;
          use std::option::Option;
          use std::path::Path;
          use std::result::Result::Err;
          use std::result::Result::Ok;
          use std::result::Result;
          use std::string::ToString;
          use std::sync::Arc;
      - id: impl_CalibrationStore
        excert: "impl CalibrationStore {"
        children:
        - id: impl_CalibrationStore.request_calibration
          code: |2
                pub(crate) fn request_calibration(
                    &self,
                    req: CalibrationRequest,
                ) -> Result<
                    Option<JobFuture<Result<CalibrationRecord, PersistError>>>,
                    PersistError,
                > {
                    let key = (req.fingerprint.subengine.clone(), req.fingerprint.model_id.clone());
                    if !lock(&self.in_flight).insert(key.clone()) {
                        return Ok(None);
                    }
                    let guard = InFlightGuard {
                        set: Arc::clone(&self.in_flight),
                        key,
                    };
                    let dir = self.dir.clone();
                    let submitted = self
                        .pool
                        .submit(move || {
                            let _guard = guard;
                            run_jobCalibration(&dir, &req)
                        });
                    match submitted {
                        Ok(future) => Ok(Some(future)),
                        Err(e) => Err(PersistError::Pool(e.to_string())),
                    }
                }
      - id: run_jobCalibration
        code: |
          pub(crate) fn run_jobCalibration(
              dir: &Path,
              req: &CalibrationRequest,
          ) -> Result<CalibrationRecord, PersistError> {
              let fp = &req.fingerprint;
              let outcome = calibrate_record(req)
                  .and_then(|record| {
                      let old = load_file(&record_path(dir, &fp.subengine, &fp.model_id))
                          .ok()
                          .map(|r| r.fingerprint);
                      save_record(dir, &record)?;
                      Ok((record, old))
                  });
              match outcome {
                  Ok((record, old)) => {
                      log::info!(
                          "calibration replaced subengine={} model_id={} profiles={} new={:?} old={:?}",
                          fp.subengine, fp.model_id, record.profiles.len(), record.fingerprint, old
                      );
                      Ok(record)
                  }
                  Err(e) => {
                      log::warn!(
                          "recalibration failed subengine={} model_id={}: {e}", fp.subengine, fp
                          .model_id
                      );
                      Err(e)
                  }
              }
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/a/scoring_dtype/a/impl_profile_selector_select/impl_profile_selector_select.rs
      nodes:
      - id: yOoHgl|lAO6U5
        code: |
          use crate::a::precision::Precision;
          use crate::c::precision_profile::PrecisionProfile;
          use crate::a::profile_selector::ProfileSelector;
          use crate::a::selection_error::SelectionError;
          use log::warn;
          use std::cmp::PartialOrd;
          use std::ops::Fn;
          use std::option::Option::Some;
          use std::result::Result::Err;
          use std::result::Result::Ok;
          use std::result::Result;
          use std::sync::atomic::Ordering;
      - id: impl_ProfileSelector
        excert: "impl ProfileSelector {"
        children:
        - id: impl_ProfileSelector.select
          code: |2
                /// The profile closest to `wish`; on a tie the more precise one, on equal positions the first.
                pub(crate) fn select<'a>(
                    &self,
                    wish: Precision,
                    profiles: &'a [PrecisionProfile],
                ) -> Result<&'a PrecisionProfile, SelectionError> {
                    if self.locked.load(Ordering::SeqCst) {
                        return Err(SelectionError::NoActiveProfile);
                    }
                    let Some((first, rest)) = profiles.split_first() else {
                        if !self.locked.swap(true, Ordering::SeqCst) {
                            log::warn!(
                                "no active profile available; model locked for this subengine"
                            );
                        }
                        return Err(SelectionError::NoActiveProfile);
                    };
                    let distance = |p: &PrecisionProfile| p.position.level().abs_diff(wish.level());
                    let mut best = first;
                    let mut best_dist = distance(best);
                    for p in rest {
                        let d = distance(p);
                        if d < best_dist || (d == best_dist && p.position > best.position) {
                            best = p;
                            best_dist = d;
                        }
                    }
                    Ok(best)
                }
      - id: ygCPd6|XyTNm2
        code: |
          #[cfg(test)]
          #[path = "test/impl_profile_selector_select.rs"]
          mod tests;
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/b/impl_precision_new.rs
      nodes:
      - id: L3RndM|MM75dS
        code: |
          use crate::a::precision::Precision;
      - id: impl_Precision
        excert: "impl Precision {"
        children:
        - id: impl_Precision.new
          code: |2
                pub const fn new(level: u8) -> Precision {
                    Precision(level)
                }
```
Result Stats: id=1662754006, total: 19928, in: 2557, out: 233, reason: 103, read: 17138, total: 0
Thinking:
**Checking stale-result docs**
Thinking Meta: {"type":"reasoning","id":"rs_07977dde3e04c674016b206355721887d2b7c529bd2fec4213","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"}],"content":[],"encrypted_content":"gAAAAABrIGNaJgNlc1uPEGDwJ2Q5gT17aiS6sJ5QCHZkDOXoj0FxLZt_9jNZ6nYv8NnMAJGscXPdrFAXmCIr_uaVIoeFYVcLq3w_h0VQBVbvBxGEyvMFm9IHb1I-s9ouNcyHX0OCk08caY80BsxJtwytMx9s7SUTUOv6hNnLS7RauqDzchPxswl64xAXMWGeZgoDy8aUJWFmPx4v4Eqv2ICvn3t4eZNefC8r2lI9cIYdzxHtOS15TOVnpBab8SVfG6h3LXfqeFi6Bq2Qh4O9GBrD1nlYZMczHQKHZAJcMT8cKQlosqHAvO5zRm3LyOEi1l9YqXvwiy8J-gUPTOVIb5cDvXnbzf-7ijWI8wCzWOquIx--0uQZovSrb2CvoMoHdyAfyoJ0zZWi7gqtRIqjSjJYK_Za5F07xjt1W6oSuOlBt9V6SLtK8994u_P8Su0cR_JRWRlv1tEI-E4wN2fVucf-VPw8VhlaXEAl8HEDNNc4XzhKg0ZxwohiAtL8B5dY7SonwtNx8uyCXC_NcCVbmxLPa5pROI6VbVbES2ZMIO4t1-padhViN2z3Ai9hQq2lDDorgLLUVYGM_qjutfAZrKt4DVamuoim8yEKQKpKhht4dS8DZv_fgFHZgXvSCjbh_CdsLLE6BpFUopWuTv34GEjSMh40B6hkr9w0PoWQW90XxOP2hY8lIKzbSLztm3eIV9Li3eLWSeGkkxgwZ4AixJQq-hrFzibuwYm94aX_oHcVH5pz5FbKYqDigMIfWjcEdcpzVNhH6CO4Kzv7vfP5HFZQaPRnfDrE8a24NijSZH1cC8u58qeGJTXrf6P2zqLcfkxbg1xgUp8nYeTSEyqzfblC39CCzglp5ZUzxuOU8ALLMP36SZDkDZHoKq2E2iLQn-yad-GdJkiw7FWkDnt12PByf-lwxN1vSziRxaQ__RfyXz3KwDr9PrVjWVv75hX6NSKiD17y-e9H2s3jSdjeOyyNJJdGfW3R8dZ6ZqWR7962aRjnBCzoiKGP27uLFJrjNX03S6oQ-AbxJrysqaGNbEEw3yYQkU-lLu2HSuM3YmGxnQTeQ7holwvXgocPbvQtdLYJIcWXA0zMNhkCtqp1uDRke3iGpVSfbAF2hHwA2fHpdnQyPsCx0kwFB87oeJUntXGdjv7_RrADKHa3srk3xHF5A13Ksy-SM2PtPUttcTV0rVZu3MALZ-F12u_7uc-V2tN0lKuqQZuE9jsMCISunVfR7XlH1gFNjvxI0PN64pSSOXYp7T0TV3EwbdTkZo4L1HtgQq30aCmjV-d7DbObHrVMB5SlWYV8b2N7aXRgMShnh4qBJ1TWNKDZeNGPsZgj0UvEn_pjblKhOKbuBCnNvZBjYWbBJfPp9wY3Jk-wLgCE4Yf0U-EI9pTpUK1KzFQWL39k8Z4BiXksU4lKvnGlgwwP0X0-CWpaaBCIK2bGwFSFb6V8_Fch2Mqsyn2mKVeduIbWXtS0-HfC6nGMUVqlfwBLLtqoqsL1HRc5QRLTCDS8paapuDxEN7KtNCgWHk0OPhYAuPTGaDCK3RLUjfXVak2Nuf2_9EOnSUit7-VQWWd7w7yNdw0Be0pg3q8KfX9Fcc9dLO7GmSw88qxAK6kwmPThnvrwMI5FvICvmNeYnsotAyfiCW9Xrm5cvmCGRVAvwav2UyI_LeX909aQWnu2lYCBbhHNqJKiUfXEiBMHGfePNEHvjerf1OulNu5Kh7H8HRFIA0FCvo3c9hyFSAW7BF5AxQQ2we8PQtWtkWA8jHedzfnU_OqT8mAGIXpc3tJbn-CLRzhm7WsZWbORQVj0Yq5bMNf3AdagIpkep0-yfTfIoUJfghhJvkWmTOkqzLDjT6Vir6adXB_-zmo8GBuJkbVUaXGCe-Um_4KMSyg4OsabhlJwlt7XYQLNgOJqQvu7zUo5KO-6qRRTQpTNtLPC8LK6AZEa9h45wBVpQXBjzWeEP7NkiX54S_FMAXvqHLQJepD-StcfmEH3HB_r7Tp6TDva0z2ycVJVINr6DFNtSP3wn6AeAxJbJ9k6QhptdHp8V3_L_pAaGbb9n1CuWrMUc-8B2S-EtXWu5xZXz60RfTT5e2XrTl9MompNXq3oIhVljhZ2YqMkZxM4A496Jx88we2yE-eUpj1aQc9mXyd0EkCV_LXVd1exyGPEGDvLOU2mQqT0v4VIyRl37URbmj4oy4KYjCoiAV6ZyiDU46Y1Y831GtVKpJVsLcbTjJ66fG1k3cMdt0GBS_xjg4wmRmMJD9UKpgqpeS49KwFsA9YngsLcCR9J2u8H-PaYfAnZJjKZBvtkGTTADtgfXJi2oCX4WbyvQIvcA3XfIe5jEgvCGwbMqMXOo-osmZdZGjv7oD4EfQkmB2KjB2aYoBAyhwk2xo22oCVkAcXUStqbnhUMK6X9G5pBSrF8xqz8QQfgB85jMy7nItq67K8PHV7w0xme7lAqNF1fVv6DbxUB0JWkLfveWVBmlEyONwhUR-LLj03c0yjKso-5LKV8oDA-Z73QngfkRFUnT37-Wj5EJYxkaXpCDhd6Ed6l_-DtdQSN69RjltfYQjTuAQEpvUEmUVVLWgwNXKzPTJ9pg5OzItRwetKNaLRLIyqua8jWWqx_YfcsBsoqD-5dQlYHY7lh52zPdTocF7SotRaD1PExXqbMXZCzOVvpZREzoznCJm75vZ51do54U1sPsR3jxuqjJJqQyF7dlh-Eswr2JQvscxM5oyxkf4HG7c-dJRfQiq1K26jt39sm1sxivYN2ba2NI7YpPkDpWJsHkWqnbgA9NNsaho4aXqNH1eLzWQv1mS6LBi7iGzsQY9DcMXsQE_Ip00JnfUYMX8zq7NbpYkPFX_7GrpkbXXkXMpzVBStnu_2sZbM_WR7H62DKyx2mo7JfndaT-GmUHRp9yTMrhCyRFRwsYlUnatlmn8088GPN4yg1vGsglcXU-XNb6UZsL8PFMjzEI_j6aQpdnk2JX2P3UfI7xLD6xr8vQ18fZYtkGlyRa31hTF6wV9boylgvdLoDCdfIM_VPByMcj3rbUO0IHBjqim9hTv6xHN2tTiQrkj19ZPurnShJ1WjsVou4Q0vNEGDkHMEHAprVcm8esRID8o7Lj7q8rZ2JHa-pFDvtGe-UARXM-aCeoZ_KzXbd3gFxG4RWTUGYkLJoujgZ12Q5YXzy0abTBFcg8FuZQF_1tkppwR3JCyM_-LV03b64my1bJVIjEnEqFunBHdHLP8SetS2cLmsm3VTSG1nPysdP1KL0BieTiwHGvPTj7ibIBbRXGG3DeWu1dJL_yVASnqwCkfEY5ZTX_OqDIy7jt-JDoBHIVASCz-Zf7RdKjMmVIfp91ev1iDBXEcj-ps3mgM642jWJUVd2zpLYDjZXzgPz5DRv-dSx9sFUkVY7euN418_Nndjki8KrTOs6tonwd0ZiZHbM3GIlPEMl4X6eL29JDQvyEI-WA8EX3fzESwgdheUPkSXnziP2PKqHWnO188GMEfGvM3QihCHToGKdArzv5A-8i-pi8-flLLYGZTMTYCD4JJ_Y6qJLQjvf2NmOUgdzfBtQR48IosQ4GurLRv8LOl2QRdleY1LXJM76l4_jub51tjHoUTdRMYE30kGvQ5O0_-CERd08TbM5XunlHtRPfAW9HgPee1OTI0FFqV_EeeLgk1BAfPDVcvB-pxz-q-Umh9OAhV4jMaA6V1_J1SazoiwejMlAr8BKCmcV_xRRtbI39iKRx_5eEBr-XL_C-tqwmSt-2GYDLuLFDsR0FPq2Qb7uU83Y-twFef9KDNqR8EHSNYDRzDKzNs9xttsjr5Q_XcjvqUKKZTXB0yer9zfkpcBt9CbjO-T95ZrNhNNLk8xSfSVlh3OJloFUrc2p-UhUfBarWFKoVo-VI0zncORshqQeRGQ9XjYjwUc1btG1RByF6HIQeujG9LJINKnl2rcHRZa6gtXe2CYeJLraWM4TaBtP9sSP-FfaX1SU6XfalcFUe-x0yQPYd-6D9hbGvbRLqftFe2PriR4aBbX79cx_vgKz3dUYQ5S29LQVLjpz91fOF6WOXALG7lYWQ8hDryEtpBbMI1_bcf8AD6kg7PHTdiwMDgvwJSe5AHCWK7Gz3jSm_FhlEVsoH0EWXApBjTot8kEOeP07KeBG2ugRjtFdTpTTHI-LX_3E39ziGjjllEx3Ux52AMMqg_zajp2Np0Xs8d-ML1ITmXYMsAUdU0ievI2wXQ4OABChlRHj6TFwgwoyyi0UbcL3uVHErYwgt88FPO5d_KWAYHpEUG9Gy-M4V_7PvzhnjQ1asD--zpW_VT4_r-2FoZ0sovwUJzkLDEQA2dLqEY8K2G0cnmApK1GnUqLEeCjr-GxBr_47FqK-oMmpri2MjqJpKt0Sro2sihASlHzmcn-qgrH5TXxqSayjI4F_uupa49me2NFs_-JlGaqqcpEy3GSeLGnfIdSEaJ1yQZcEFr3MLvU_H-Q-CJdn5FH1FA7Ll4nEMpQn8UiCLZINRL9pxphTVuJRCfgFb0lvdWy0286xL5_NPU60FqQCk4njTtI2luCn7_dDmhR2Y0UMMNiD1Sy9Ve1jHKsybsHy7p5nMb_TEruQkBumPhGwbvonP_YVe2IadHkb6ZuOx7tykA-fBEY-mbdo2uqFXmPQ2Z-d6pRixlBW4Qj_PMQFmMBG9pKrscDBhMBKBWEUPadaSwzNlTvJo4y8YYYkL-BvFTXFIvZcaoq4jFoBal9i2yLzJSfZAV9AGRDmfI2lsCtE-H3JqXuVeZ9XRN8b_epapIu9DYatpv2T1-xWj965ZEEzOSRM5xfuy9hhva_B4aGoCpTAUFusVcrh1qLHeBnaZNfNouwO75kS-ljSXCwgZliXT_YkY8ZoyBpPgxvD9LaeBrXrhZ0fFszOM8ReSWpbLGBpjSos0x1xFp4Oc7UFbyxYyK1x_x3wIucZ6WhfildU_LD4X8KGRj88_uOBTDo42jeAyfg1wSGrajUSc2y-NvbFxApuq3PhMDAZ3JWJsAMA4pgAad_SDWm6oqUbdLkd87NA96946zFf4_gyjn5EwrOuB46qw8BIw_TfYn1U"}
Tool:
```yaml
id: call_2e959fa6d28546d48e79f852c9ff39db
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/s
    pattern: precision|profiles:|encoder_dtypes:|fn ingest|fn search
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - .bin
    - model
    limit: 25
  reason: "Ich prüfe, welche Wünsche die Fassade heute annimmt und wo die Startkonfiguration gesetzt wird, damit der Prompt keine vorhandene API neu erfindet."
```
/call call_2e959fa6d28546d48e79f852c9ff39db
ToolResult:
```yaml
id: call_2e959fa6d28546d48e79f852c9ff39db
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/resident/src/s
      matches:
      - path: impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
        notice: 3 additional matches hidden
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resident_open/a/impl_resident_core_open/a/gpu_setup.rs
        notice: 2 additional matches hidden
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/a/test/to_lib_dtype.rs
        notice: 1 additional matches hidden
        matches:
        - "#[path = \"to_lib_dtype/fused_unavailable_precisions.rs\"]"
      - path: impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/a/test/to_lib_dtype/construction_rules.rs
        matches:
        - "assert_eq!(op.precision(), DType::F32);"
      - path: impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/a/test/to_lib_dtype/fused_unavailable_precisions.rs
        matches:
        - "fn fused_unavailable_precisions() {"
      - path: impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/test/impl_transformer_model_load.rs
        notice: 1 additional matches hidden
        matches:
        - "#[path = \"impl_transformer_model_load/reduced_precision_returns_f32_vectors.rs\"]"
      - path: impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/test/impl_transformer_model_load/reduced_precision_returns_f32_vectors.rs
        matches:
        - "fn reduced_precision_returns_f32_vectors() {"
      - path: impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/impl_cpu_subengine_new/impl_cpu_subengine_new.rs
        notice: 1 additional matches hidden
        matches:
        - use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
      - path: impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/test/impl_cpu_subengine_config_new/extra_and_shared_capabilities_are_merged_into_the_core.rs
        notice: 2 additional matches hidden
        matches:
        - use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
      - path: impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/test/impl_cpu_subengine_config_new/new_builds_a_cpu_core_and_loads_nothing.rs
        notice: 1 additional matches hidden
        matches:
        - use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
      - path: impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/gpu_handle_factory.rs
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_score_runner_for/gpu_score_runner_for.rs
        notice: 1 additional matches hidden
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new.rs
        notice: 3 additional matches hidden
        matches:
        - "#[path = \"impl_kernel_register_new/precision_resolution.rs\"]"
      - path: impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/precision_resolution.rs
        matches:
        - "fn precision_resolution() {"
      - path: impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/precision_selects_the_document_dtype.rs
        matches:
        - "fn precision_selects_the_document_dtype() {"
      - path: impl_resident_open/test/impl_resident_open/ingests_multiple_batches_with_exact_meta_and_replaces_the_same_ids.rs
        matches:
        - "fn ingests_multiple_batches_with_exact_meta_and_replaces_the_same_ids() {"
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/embed_and_search_run_on_the_gpu.rs
        notice: 1 additional matches hidden
        matches:
        - use crate::a::precision::Precision;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/embedded_passages_are_found_by_similarity.rs
        matches:
        - use crate::a::precision::Precision;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/embeds_a_unit_query_vector_and_returns_ranked_hits_up_to_the_limit.rs
        matches:
        - use crate::a::precision::Precision;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/f16_gpu_vectors_stay_close_to_the_cpu_reference.rs
        matches:
        - /// A half precision encoder rounds every activation to an 11 bit mantissa (relative error up
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/gpu_engine.rs
        notice: 2 additional matches hidden
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/gpu_only_keeps_encoder_and_scorer_off_the_cpu.rs
        matches:
        - use crate::a::precision::Precision;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/score_rig_fn.rs
        matches:
        - use crate::c::precision_profile::PrecisionProfile;
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/search_chain_starts_with_the_query.rs
        matches:
        - "fn search_chain_starts_with_the_query() {"
      - path: impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/search_maps_params_and_vector_scorer.rs
        notice: 2 additional matches hidden
        matches:
        - use crate::a::precision::Precision;
      warnings:
      - "Limit of 25 matches reached (total 63); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
      - 8 files are hidden.
```
Result Stats: id=904755603, total: 21600, in: 1633, out: 275, reason: 171, read: 19692, total: 0
Thinking:
**Clarifying profile-batching scope**
Thinking:
**Checking local docs path**
Thinking Meta: {"type":"reasoning","id":"rs_07977dde3e04c674016b20635ea32c87d287e2c01810096edd","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"},{"type":"summary_text","text":"{{reasoning-text-1}}"}],"content":[],"encrypted_content":"gAAAAABrIGNth6lJzhrtDXYrvajHAlRaIMdytYYt_Y2l1IV0s0CRK7WzRi9A0elxRvscoXEBp3rnzf19HCoY9u-Ge7xTVKJDQ_ErzXzGOAdMqIteWonXIMUZ3plqBkr5p1oymURgVCx0oQOivAir83YtdFw0xOp1CsZDEqOg_nuscfsJuTF-Udxq_zW9DmuclH3uRHo1wnz1715YDLqnE1I3IRxaNHR-2svS0v21lGIVPNRRPytHd4Qs69RPmVRlvz66bDA3frmm_HODauwazPyOVWc9nYGW3Vpholg5UOnCIP0yCliSkGiOzF9cfURGeaauUkMyk9RRanF2ReO7VrdWkuvl6lnYRUOHs2Cjn8BOQFJTN_M_TfrJ45XFNVgYGooY8doFjVbqIb2H5ocRIRe3g8N12cDqBcO1HEMjDXjOM28DFT93XRgl8wrM_5jksusKA9k0VHdyYNDm2yXy8eFmajx3NTR9cGv_H6YdxAfW7-ESR6Dh1LIa_KSMqu13eMg64-eq3Gv1v-Hp53EMi0K9bLWl8Xta_2bXj3jQcjvXT5_zLed_TyHD5WCfj26CZ8cr7pVb9Y4jmVwwbLDgXK_gAkYivcieDk5f6xPk45Rg1Sn97_KajHzLM1ihvnsIKURkdtgvBtVCPouPrvl0jHkxTLXpQP_mBjqHZD-ag1HGJv6lI2C50UHdn9pqvKRnUe5Ymk3K9Te1oBqMigb6DJdbTXu10TnJj_14QbprTF5rqYDxQEWo9DUT9yE67ZCVPcKU3edWfJE7o8iENFVvXrIjEpqhyO17j7T5n1hdNAKeK0bad3cGqDumRQzSU-jmbpDBujbJjU7ub3tP7tCnZ4_FNYH5a2kb_nmunjMip_paAX06jmkZTb0JCt4eFjJxoirpT0j6uKxNuuEmzg0kinkFzrQTKn-qtSFheYui3UjK6krGSMV6SRVgDkMacvroxzoAoTGOJgUhd147g0MBfiKo_DQ8FZ6HkNRnmXDlXr1YRdTyBEJsAXHaUV1uS3wgmX7SiE588Su3PjBcS9GqXLctv7e7NLtoMgTe8nCi6Lz9MsBYha0ge_ZODbrhqjMCOieYvtbHa70sMXEqabMPZ0NQ1ejmeelg0YuVMCw9U4EGN7snXeT3tZZFAsFtBI0SGE74NEwXITQsLdRnDcUMFVrHszB7cfiwBfFELq3WX8Kz24P0xX0pSEgZ1QsuhQy_J7X-30OiYo6yYEaiHB_WrqRCm-O8_aSYN9sb-H56Zwx2xCYv6-C0RSBDmsQN8PrNt6vqXDferdkmNAck262h7Rt7ZuDCzhmvKOGz2D8a2cZdGQnZFA1T4u_XFzg54FQJ91pBVSew4ie3hzn0kf4kqLESOOPmBZ8rtxscCyziPywITQmEln8W2_tqU8hH7FMnCvKXtRSg_IZS43AJ_bqm7-8sNl-UQr8AYNOyy-KSdzT1EfYu7hyPtqLqG5LHVOtCuTD37FvRIRLJySYXoP4gcCzEjEX0XoA7EhQGQWCQ-reQljHjhgkV4qdojbr2jcmC8lxntRGHrjYadz4Ez-V-ze7xqBUmENF6c62qKZpSvhhA4LrZuSQeKOkE9Wwdw2CdNr30XHGjDwePmDHfbhP1xPmX0Y3rli_OpaWqVJvgzpPy7Gs_rA2iu1L2zxDzrml9pzk-Mbq0cou54rKQuPxbXRCVeV3aUlmxj10O4IrXQ9NgFAin_rAjEeU_WEbf2tBOdnz0OPosh_NKWT342tYoUEcOtphGY7-Zc2ZzdIoajTY7Ipzy03yaLSrdd0efQVb2tq0F7S1q4GEl0xnfAlqLpThh1nooe_f9I0-LZoU0hTRV8EgQycn-7Ra9wPU7JOjEg25tQbjOcdgmSriN4d_cxp0odmJX7vR3MK91BkL7tW1nRj4Dc2TZmxkaCnAHe36AMZ0eECiDTt06UHx7HnZp_vIkgcblGZWaSrJhOCUWQg7ZDgPZaLOIGwDZnCQzmjmz8yS7gB-wPR9NAB4RDuGs-TsYP4ePZruIONcNbbn_ahSwpUBclS0vLc9V_r-SaK7xeyc-JEzBe1rB-uZSxIeM1nRsQZFPn0jE3RNCmN7D7guJ7nEUryWl0MVCu1huUmo-c5M2ldBloPfzSRd_hMP39653ZKh3f6XoKov_mDoS2imaifo7cHWNrhwOs2QH1v9_gU8Eo3HQIvTFwGlaya5IGLNLC2_3S9iH1oA2aCkzb-k0aBg16fqkAPOaP7ZK4Fd311_IXqNpG7jmD4W5NwLNniROnWKN1mklJC1JF87wjxQjzbc7h3qyx3_rduMH7mijX4Qb9GBWoj8NrBz3LEQe2qhFYC7pujL8SJMqNRCr9IK9NeL4my4HzCeinfvyA2EVwzlzNEkLgH0bvK-4y-Guf0KbaBPRuQIcfbuGzR1Mit5v5AQ_Mk6ntZdjppotPJmRAqH5kIWtep3mnfvIFGuzjq5lqO1GAFcXTfdW3Wpt23plyGQlH8J9ncQAMRDNHrz0jqkp8EnV9qiphmCNV8Lk6mavACs0UkprB7YN7fQheDnslXagFknwQd2RyCYsbioUuVjp-kkTz9-1r089IeXS34fEe5CkGLuCzmOXP3RzEpMuip9_5bocX8Sk6Jt82uE-7Z8GR9JO9VSaz9Ut9NtiiTINNnNC0n3gmwFNsHEyy3qos4zbNdShSIeddR2BQGkij7pP1T9EdaG92RXFu577Pvdmq9uAQdUWvevxt4HGpOjDggBf8Mmzbwk65gwejQDhIi87gMagxo5RBOBlkX4g3XGYYYrz3XiW9U0IaU23W324s59AHiJjR4b8VAyiIx0wRejsIcBBsS3lZ6F9nZeK_6yTp6x4U_nvNu_dVt3MRAfFwp6znmVpfgFjlgHlW4wFFkokLLWUtf-gqiEPQZ1NJgpGzrCwhqNp6u_IoT4Hd5IC0tsrmM0iQRB7UeOUyFq33A6PG1JD6ChUtDZAVX6uIbZjMUgDnDMlwXdsv78jdCIH3zymVdmFNvacuIL2oVj0DJe85u9OeshodXCq5XtaSf66Up9vUTJxsVs00RgsLXx_gsUi8swyhdWEC-rdaFy53DCsHJ7wAUqbV25ecfCtn8vBVG1ojSrqM6r2O11qy2v8Gq1vyddKORQNMwOgJXcxRndBWqa0c8SqMHazs3JT6-sh19AyXW9VhBCK2MGzjmCKFXufCqqVundxT722RRhDsJn-XE54mqpxnc-l_4ZWPuTY01b4bLC4mvN3LHahqpCeFTGD4kLll6mr7fxrJonnpFuEGEIjEiGs8mFd0kEiitnY_iktunxpE6WiziLaI777xCi5dNfBRPi7DNSlAWJU8W98hwbJUxTu82i9Ad4AguWRyPNHnJOY0PvaDuNM1MIzdfE9iuYgl33QnMCwrAn5jq_bghlJlmmUCyUBoPX0cl-EdTqvJFEmODJ7UEG9sv-SEc3mZdGHF7LerF6pODCttdaR9K1b2b2Akm_aplhPTiz8sThh3t2Is3GaDUGDK8HHU-K_XhBwtQpnB7W158hn4aaxTpgFJr-EMV2paE8vBZ7WwhqwrJ0W0OB_iAhSJuFovWm2gsqw-LccbJErsZnVJEdo8_YAnABHrRESyEwkrthKhp2Y_s6qlkdfTgJGJ2akQqW7N8QNcwboca7-dGHZOtJ8TYovgk0-YLi5fWcXImXxmc98fzWjIfvQWqU7B5i-rCvgpRBjnEIZSp8M_xSS6pHrq6091APzyYylpkeB4Wm1OmPkUOSWHlISTJpSKx0M9Wv7V_Lq0FFcUoho1g5bm34a07avQEHKL-Ca1srWrRUO2yCQaj78yMMbZpFi_NVqcr3gY7cDzuAKD2P3fC69-5HktW69bIIT8-5Ea1FmEeVOBmo0apHVx_CjAowRK-avRaj8c87C1M2JDDJWjBFSysmAkKliViE9dZ9-38N7Go_nkLXPrAlm-tsnhrzmTTCHIIP7fGH0CsKMLI4vASbcsvb-dZa5rwbihM4qkCcpXI37V6vgsg779SpOOehxG9HSHtrs0BSIzJfkvukSXIjQxmw9OGz8Y5O-cOM6xw_Y3Mpp002ne_eFnunv-9vOfebdRcQWkWJNE-8O-D8zeLSA5tRZISf5rEYWaBKAQKJws8_VDlsIQzfAbmUw824M_c9ChOyr_y9u4FjSfje1F6GSiDlDgGKDF6lz2Uhn5d-szzJj111u3WiqWzqz8HwlkPRJzg-Ky3hswF_PLgQNyCcyQ9xWmw-x2QF4CD84HE5hmiNBKTPdulwWuTmiv7sH2_hthb_4B-BkWwtV0LZpdNPjZSzrnzLoS1SUcn-XrWf45O6vZ5MeFflTU-RUITr1wbee3XMjPTLhBq4XBnW8wclLysiaWpSw48s6W1XtJAN1W0UquuTgSy4E3OB1bf9S-If3UHbkycbwW4L-tR_FMC-dmeCwucrAwQg8God9zPQK_QPAGA6G5yAMIptBAgNpDvf4EFXzUyR4VFfQi4UUgaWDoigGPRhGNFU_JkP3_az5eXF7vcCy_cFMCCId9XK1Tqiu2IESQAIeyl0jV3UsJGY87gQ2ePpXyd1W5_yoxNpGLoxHvQ-sk5NlyNLvH4H_buZzu_Ae1XzAM0vR-Of8Ba2E7PegdEz9Ii08uztFi0h4qQ9XqIG1r9lhX1M99FSri9pkKsCZplEpfR003JF4EJVgyDkZLIZ4T0n7UaKLOKF-odyFZIFDwha2IwuCoO_MJPIDe8Px0QVniRZQZgAXSR0U_5z6FRbTXoNTFI1B4qTwG-5yEykt--bgtRGkixqswpp9FF20JZYF3GwJ__ptJ1HKIW3Km9iErdocn-B9SDp7DQgrOp_i-VCKZ69lY5kWFnhqs-AoWQ71q4T5er_nydyaccTkl9dQJ_DisUfOe6_l-1LYh7NabLeBQ40xUCW_vkrhixeAyV9SN7wl7lJjY_LC071QhUqzVwQO2TrYBh7KIcXfae_s9YwYBRuVCv8Ujwe75GdDH863cvLbW9CpsV44i-rg5KU_X83eEnZ6Z6xxK2tLW2C0U4rGwTMHCGFOtQPlzT9F-cqJEJCv3aY6HkWKkBsipKWg-Jsd3E8x0Wx-fjiDC-u9AorZN5l-vZQ2gyfTpTj9uzVdWwlLCeplYgF2sdb7dkVApBKN_WeDcrT9s3AKP2JQxhfZVoPo4buvU3PsyL8zu8UFDPu1E3itSE4ynCfo7oJH_-Q4wOFPA-fCwIk7EfFKArUXrGlc4vrJ409IGG6KKOf5fzrl-EMQqVtokzfAqc3VP-bDxmWGYy-04sRt3ym63paRdq52t1CxqhJ2r3plJdr0E13rnVYd_KJ_YY8MvQZiLwnkRIPLdHJpwHcH5Kp0BimESKC8afH5li48o15FJI1I_aHl9plWRYRRo2xCLGjOHQPWKEAh_nHRWFRTYAkhhp5ld5J8OLsbfd7u05i2GWQqa4zTcip5CCoSgVjcz8_olhYEiEz6Greol5CEDzigE7eXE6CdsErNLSHvtRNza2pb0ModP-wA_fIm-yY51n5te68F7pAtLe-He7Hj8YRnG6ukhcL0i4YhWQI7LiW11hom7w2AOE_Z0fop1eMwIKB7-I9tT7fkZi9JUSfelLMO_4zF-F9c0-5snYr2D_CCBHx3OU5I_IUegEYUI1iKySXhzcrfZ_0GeIW0nPgX2qPIstLAgooyVeh_oB-QtloutF-f6rIrili8HFrHJ2c0G2R3NIPxlhruub0SjS_qeTFrGDASreb_1eWYMEikFnPTYyLjMGPaM2mCBY5BRc6grmonMRV1p-HUDxZqdzr5pTfNpNDClbHCpfYDcVwXIezt7_dBZgSmlbq6dZsHI987NACUlL2KOKxfs65XZ6vSNQ8SEmFs9KAr26_uhy8p9uIopVNEOwdosSMym6xppc7KvVsLKvYpK1glpSJfTdos1o1sg9yUXd1BAR5MB_h-m6zukzigb8WdIkWd3O6M4BseB139g6kM"}
Tool:
```yaml
id: call_8504cbdf776c4e9ba8b67c146646440b
tool: list
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident
    pattern: "(^|/)(10_results\\.md|Cargo\\.toml|resident\\.rs)$|^examples/[^/]+\\.rs$"
    style: flat
  reason: "Ich prüfe die Dateinamen für den Ergebnisbericht und das Beispiel, damit der neue Prompt auf die richtigen Projektartefakte verweist."
```
/call call_8504cbdf776c4e9ba8b67c146646440b
ToolResult:
```yaml
id: call_8504cbdf776c4e9ba8b67c146646440b
result:
  results:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident
    entries:
    - "./src/q:"
    - resident.rs
    - "./src/q/test:"
    - resident.rs
    - "./third_party/candle-kernels:"
    - Cargo.toml
    - "./third_party/candle-transformers:"
    - Cargo.toml
```
Result Stats: id=1224883843, total: 21784, in: 358, out: 104, read: 21322, total: 0
Tool:
```yaml
id: call_e5e42ad32d9c4b5ba5644e0f9078e978
tool: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/rag/resident
    script:
    - ls -a; find . -maxdepth 4 \( -name '10_results.md' -o -path './examples/*' \) | head -50
  reason: "Ich prüfe die Repository-Pfade für das bestehende Beispiel und den Turn-on-Bericht, ohne Builds oder Benchmarks zu starten."
```
/call call_e5e42ad32d9c4b5ba5644e0f9078e978 deny nein
ToolResult:
```yaml
id: call_e5e42ad32d9c4b5ba5644e0f9078e978
result: nein
```
Result Stats: id=946013952, total: 23478, in: 121, out: 1680, reason: 177, read: 21677, total: 0
Thinking:
**Clarifying scoring-only scope**
Thinking Meta: {"type":"reasoning","id":"rs_07977dde3e04c674016b206393870c87d2a34ab111af712f03","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"}],"content":[],"encrypted_content":"gAAAAABrIGOc-MVYPH8mVrKGicGre6EpYEhut06ZCYChydlsEwA-AwGbjI5Os7c2-UD6jJtlLhdfwiBygc83-InZ4T4X17MHmOlQNHChjy1UqsT9XdAQEGnFjtjN9axsrFAqh5QMFBec0--KU0s9Sq26VhVJL77YFiSnsfirVQH4mUPxEu72wyMI5jTA1_SlkP4aUxCCJyuQbw5kyfH_T0vbib860fmN4HQjnFIR1EKhZIIyIaPES70OMFNzALWIqWVrJ8BWQEDq1uuN5YWjv1spz0OQUxg4FGTSTYDS6PQulUYEA_8uU-o4IacNa4aPLGhA4RlezSZzxDkO4ir6Wl-zko4uSBTNN2CaEJZ-d938lTEpFLs33kXwJjw3R-H4-1fE_CdQWsxiPdIOC3vnqlvYyJbg1BtqE459fGPj6C_7fniW-EVcr_Upq4hEP8HopMdrw1SKnd5RQHtA0bTmZ1VtYr4mBa2-E-l-_uPrhNhmdCGQsQlotoF0QpQ6BzKzl0ZdVDvr0vPf6TxXwsnPDn5yV5fEjBdf26UNJ8iZp0bgcshNVJYYQTly147rCuydTbjrwniho99Seh5oNPj-RQ-AupxY2KRBbn_YHqVZSDe8YyQHUoQ39pHIpAorQZi3ocwvNYYNZgZ_epKbnPKX8_-Q3hd8kYZ_eNWnPAM1CdcAqeY75ifCYoU4q_3a5UfLW9F-aqRawUU5_fPeoIZxmaA-9i0zp2e5ABmlIyIDyCAMxl90NsjgLGESkp_MvGEt4lwrYbGXAlioLfRZ4ZsGyYllMZ1nGjrPDpvHFoCd3NlpzAAZIGwUBw6id9Jj5_YPVl1RL4syRPzAjhValHMbkEcgTty4NTCAbWHf92loSFCMg0OsZsrMlrUJPwxpkXK-NdKHUMLtRrOh8AUbrcs9TNODJbbjbomDyIN8cP0TCiqEU1ZJ4KazTjsc_ajSsHDSown4EH4xxbTBO9n0EJaLmvvNRHv8LWg7WazL0sUR5F-8YZ_40Mop1CU3xFjKpZzD8rnXRW-en3tXmNPZT-Ky2SJbl46j72PfnRJYrJIrLjiW0N_uTL8W3UV5KIvBr-C8GDNh3bRBwdvuUu3VsmZweWL2Y2MXLkbHfCeIDQ6-zEoZEFhsQ9oU0IC6FTCVozPIb5dsKaT6QPq82EbdI_0hWa_vMCYDKZXvjbYWfEl96FFv6GZNgiLzZUlrTntAIqmLOGUsZzUukTJJmvPukupgelmSMnNgcWRQgbgxuQYtmEp29X7YPwBHeQ2j6rbvYPMRAQe5g52ASxs3nNblgcFmIWB9j7nq8NkrfVjqRkJ-KX1IIS5wdZSGekCVXcymtH2moK3b5vyZpWx3uaymMWacWlmNPqb86eKeZmimcZq3lJMsePEW23wdoMAVjmGJEfw5NfDnFZRbCDbnyXRE3nI0EgYQc-ZZWBsPVDXQkjIDZqZP1gBtYzt7-80EItAr9Sz9gDOLm-6bKn2DOd50WXHd9YJ3B4zhfW3QYnBsY1Fgi05tBUp19ej9Ah0pN_IUN6n_aV5fP3dov7ZiWeAIe8h3xaQosotWRDHdGhB057VStSJ7uaz4kx-zkxlkeKQBZYN6Juu0s5dwgdZVZBF9kE3wqTQBNRWEofhG52CiygRMdOVtE_Ow3Mej18EdOmJigJqR63NMgygE-fb2_fRHjIa9C7Xw-yB47lXLfczGaT-gI8dob2FMYmVmRBiaADprPGsbuVWa0hJGuXdVP6sbRhORqyAyhQ3l_PQsvEyYJ7rAXTlaU44Uc90sDp4p-NNEfkhliUNNA83HJ4eoUi9HiJ_p_hRLtjZxKoSL3l0vUTHDvUWvAHOWC4BQEgu4n8lyTQFwlPhQCdZ4ztcfVoYkQVhPjPe7PCgoKip_ggknZbiymgPGsXsZ6lN_34nyf3RRhuWPLMDXyMQg0RFhKTdzNiBzSUkF2iOLfZTyjyxM4598clt4XqPR0kt3zEzC0EY5Ufj4Bd5UVEG7ZomhWRTELRrQga2Voh5v5WL6j_gtFL3G8BznsJWdxlL-KOUoB2jaXVFmtJBWkn_l_xMEuwPR3PenUUSkf1NHNOPcBfcI6wEcQ819LAZrTMddLjV11s6utbZI9Q_pFvcnZ4WbGGXQkBZbRtDiGNTYkAttqcAf5Y0YRdT_O0KUujq8e3Ub9bq_UWlUCc-riJrMv_ntk81I2u6sE0TpStVEtrOoXftqrATtnhwSJjG7JoA-ICx7caBuEH38_UdC7vUdTL-t6ZvI8lg9ZdNvansx-g7sHIeo7fv_haxRkOWLLkhMS9F4--_iOllpaXcAA0kUF1k5Yj_3AbMoYzExuBKQy1hJlTvP2ioLbZ4ZbkMT4j1qLCxdY1nyaf1maER_UoAbjCqIlpQ3wG1E8bIyjLtLiZAXkiufwT6krEDVNdxPlECzlO9uDlvxZRg_3hI0qWQV-6XEzOWYj78yFfF6MUr2IvQBKx_IDHvBDDrUGEzOChcLgKqIBsD2u3fT3zVusHc3TlFWNLcOpQ1bD6_52_xMIEF-Jp75fiAgyhJp-7rNzY7btMM6Sc3Z_jV9C0_wGxNsvdmn7GnDozS0WVz4XAzhGIVr6oRS5re_dJwSpoZZnJHnX8Nc_RRPaoNwmiESiHNVCOP0d8Ol5AAtsXXkPtgVE9bT6Bc_f-4iLTDdZU35avjG0sn4Ce6dhaVFPCD-Vb1NtehN9g5-JKwEvyavqyZXWXjVaDF-a6ILfLXXXGlvqVpUDWENPi8-CbpQtZkGvKu2ur9Ug5RXs5DiOnuhch8pWgexQjwcq1lZjBxiNYUmGFxpMBwxfbPWF7TgMJSG8Qn_D_2gTE79ChVcThcf7OZs5lYaVd9j_qzCMvHHUGwdZK6XHSIUx2rl9P54BEeEWTir4klzcXRq_27WRWnPJAA4r1eWmmXiKJBc-VZ3cuujBhVTZVcS37kuasYVkw13Y038T-VFPGcP5nbNe6IOQgZQH4-pR3O5HyoRF7O2hVXZBnSpWkz4u8EXd2X8-WJXqb3ZrSBXCQVTljX-15Fomzk5koNH3RUhND4cV54OmsadUHMOJwWLkbL1t4B4qGCRS0JMyNfVrs44dgvohbcbJlOj9OE97CzjAncsdYwZQ8HFugtrT49Gl2uBVIBg9Aj4xzi9jpKJG_pJpGC_YmMB_dcs1x6UYUt0noVwlLsnM8zqDHcdjhZEnCtFwhAukGBJ4QdxbZHTRAS4zDotI9OJ7ndxxqZgwskPcf4zkoMPHldn-Z9OEOq6gd1fATT3zweEMItriMcpOxMrU8oQZBZCgfPSXcL9FTkBxKSwZBgn--5xMotWx6Krk7jhSns4NQaPXAjlgcfE4nEqhh7x_xorVGNuAWl0lXlsW4K7UIHmYftcmOvpMDK1e5-428TI5IRC5Hd8txUhrNglMDyyedHGCdvmJPmSg1Xc-76ad5KKTT-uEzfsJ8dmE5MM_Aq-Cjmw0Gg_VsaZHJX7pbS0r6wxyZJWSMJayvrxXIB8kxwD8oc6b9yvxtrRuxs9GUsENWYvAEsFQF8QUBcYjLxIpLrg_-EH5VsgYvMZk7zjC6HHOXH91UIEVYNOp9cpe6LZ31AN9tBXCov68KZSk7id6ENPZWvxbDkxiPbilxegHa5rIXkCKN2qLo9qi7OVs2_C3iyusNhwgmGK99IEloiEGngooFxWiRi1u1adw7AMVa6lQ5ee5WMigmo31fANkaY0dWZzFOdgEvv2KyU_8B_wjf8Sa4-YQVgvy_tOa4N0JB9O84Jw5W9pzaKgI9TY-zWmANoiAG2WgFKUVxB8peAkDF47J66i6kFkMBYiJfo56e1iZY8NnIMLeP0Rj9IoaX0AFSwZ9WRt_eW6aZRmZkS-Jkr06nJ42KpBNgyXDqR2wFcNGLEMpQfNxqghZkaNBYfV3MivcSRcbpxsGpyxUW5rodWVC6Qe-NnMZxi0ybd6yE-UBHxFOfRaI8YgUTrdiOI1tVdO_7iafuZB__ZpKjZtPqpybRqnih0NeC6Nr5A3g6Rq_1FQitZBuGJX6ccp9fviMftuyhoggZLAh0kDU54eGWnDRCli4JHQguK1Z2h9fKGiXDj6ImklfZ5igQ7mNSmjUh38cGq0HzyXL89AbjqRJHPXcM2NmDzTQF76iAVz9oa-SNXzw0f5ylPjvZ6fV3elWDWmZCFOcoWGO7IiChCgrZuOQAkU5ZFQwg5wOo2_aZyN3TJID5SMujYm3oC_B40xqPrV-1hlYw73xG7LqlVvOGUiC4pJLPsPM-cc0FJPftMJi0F-nMNFWgzWYHyUZ6htIPfj_LcybE1d-qUQClchN72uN08jNwN1wMEohiiJU9NUTx_-mHfAT8GNbO6abUY_xsTDCpsHOjg7XZwqh4oHu3804XEec8KcRO-a-tdR0LXAnbLK1v3GWPiTp_n4z-4IbmV7aJ4hgJnoylp_rJqyxrhHdqeBueQzlVUwmvNK8Ol-50jGVmW083GsTC5gbpfw31OzmrQC3ttGTCc124CuPTZl0u9pghdm-hWATmUkTWP0qz1HTv7nBWCUehA4hbHfAK_9QloI9NyT0TGVcDWfVyowcr4XCm0_WvX0x7wntjyMKy2tMiAxg04om4r55ZyWs5QnSpYne3-97SklI56lHsBP4Z-97T1WKELUkufgRQRIlwOJpbV26gt7a9lP3jCemd5ZVA2XVHktozlfwbcnl32Th-VFxJrdvbz5XT8wvwMdBcdymKlKn6jIRR8CpqVEuCT7r5SPok-dvAFe-YiKrrqqZWx50owAKj5b5i2YfycsUNTurE3S2Sm4nQBavJiauGHraIsNKJWfqUNtgZ753PHw-0v9SceJBGLJ3K5R94OsPw_ms3ynXpZpqK6kCb_OPtrWffljHDCeY5v2g87IwdPMdb_-UC1PC9xMRGkhceoMzaPHAOkPcWuwQ1Cd8inVfw0B45BrKC1gSQEZe2adTYUqXdFzekJrJCh-PilBD_LrHcnCRF-ZU8je3N9xlazlnr8lICcmsZMK6KP933UqDuMA5GfOpsvE3vTRd86Eh6kmRDOTibYhdck8RElPzUrlmGoFz2E546dlOTqgm623QVwarGo9GaYay1t-OioV1wv9b6W4isCslPDMsqYfYDcXkOzaobN8K_lXlz8-zEawnUnu0fv3KktPDf5GLgC5VzSbsApZi175JjM8D5SSSmYtKvfbCScFyiWC4lzeIqCOZr2YkxWPqOIPCJKip1E2ofrnEEc4k1hVi7pxhg0GkqTNKQHOjQrcqhIuLDBJKBcI9AvEKZUAxAeTJ92ci92VQlxpTp_VBCv89bANSD5KWhIyoLgELSCoSOuEeOe7csH5Ce3R4vBNPAcUWsBLYPavCLQFNiTCi8N2v1EHdvySNyXu0wU4t1wlnukEX4_4HfPa_kLMqkFMZ2aNJOk542u6PaeABlRABKFTScEjK2Q12oPV43fXMtQdYlcniqvKxS7LFYN9IRVgYvMZKZlOA0s9IIYG0Mso8ssxaI7T0741PG4-AcOqNh0JosAjAcP05_IW6nKkw-wgK5WeWhaU-hztAjEmxG55GEUeyel2a8ATHhqlNHqQlmXKzS9IVIV0Sl9B-hWxJ4GhPoDGmozVlDhGx6Y8SkgPFu5rqJmnZwPHKOuiqLKKHAZBFqoWkM3cOLy3q5F0gWslX_b6svFkKsMD-JeOjpVl8P6wPWIAWhEF_66MsJx7xT3vEhhOuxP9BMTUyTfi720jgQUvTMbDL7iVoJHMvep66Jg1nMxcotmS0RM0E7ViPVPnYcB00AmIGSEOsOYsiFI8eRLOtzKAa5McDZsRa_RAnQHNDMAxSqu6FsqCLcG6h0u52Y-9n7f-wAQBJ4vGuBY1Xltck-_ONcGCpf_HBgSjyHzBQkXLhgE_dh8yx8Pr8iSHNz5_M1VBp8VjK3rL6Jqoea6u2O2PzSh-7IFvfma8pRygi8rFuWRbFHQqFsXZIgz7UvAUtaNe2OaBvx3ab14sePXjkdcuVLnRrZCyiA-WhB0A2MaqBg2ds6zYWEYiVD8brYjTa-MbeauUy2j8oWzOBPpBXx_i_Li4ygRyQBuo6Q48if4E4p3lA8ajQkbw8gpgOg6tQlaSwWIDd7Yeso27nkoDDSTB13_hdEP3qXXp0aaB10-s6DqJqaxlND6MCuks6VxkbUg24swUejAP1Nxb46QvezlMJsrZKxXtvaTkukYL7sQwhdm46XD7MU5sIA9YNSTYyNRbcvU8T0LTxgt0HgxbhA=="}
# Handoff: apply calibrated similarity profiles in Resident

## Goal

Connect Resident’s existing calibration machinery to production **similarity scoring**. A caller supplies a precision wish; the subengine that executes the scoring operation selects the closest eligible profile from its own measurements and runs the configuration that was measured. Reopening Resident with a valid record must not rerun calibration.

Follow the architecture in `docs/abstract.md`: lanes pull work from the existing queues, the executing subengine owns profile selection, and models, indexes, and kernels remain lazily loaded. Calibration must not influence queue eligibility, CPU/GPU load balancing, or retrieval relevance. This is an implementation task, not a request for another manual benchmark or a persistent service.

## Starting point

The turn-on run in `10_results.md` used CPU FP32 encoding, GPU FP16 encoding on the GTX 1660 SUPER, FP16 document storage, and FP32 score accumulation. The example requested `Precision::MOST_PRECISE`, but those settings were fixed; the run did not demonstrate calibrated dispatch.

Trace `Resident::open` through CPU/GPU setup, factories, and runners. `resident_gpu_setup` currently supplies empty `encoder_dtypes` and `profiles`. The GPU scorer can fall back to the index dtype, and selecting a profile does not change execution if all eligible profiles resolve to the same kernel and settings. The CPU `IndexStore` candidate path ignores the scoring wish. The CPU calibration entry point returns a report without applying it; GPU capability detection is not calibration.

Reuse `run_calibration`, `CalibrationBackend`/`MeasureBackend`, `CalibrationStore`, `Fingerprint`, `CalibrationRecord`, `PrecisionProfile`, and `ProfileSelector`.

## Implement

1. **Resolve records without defeating lazy loading.** Resolve cached calibration once per enabled subengine/device and model, using metadata available at open. If applicability depends on metadata available only at lazy activation, finish validation there and cache the result for that execution context. Do not load models, indexes, or kernels just to check the cache, or resolve records again on each search. Verify the measured device, model, execution path, and any layout or workload assumptions that affect applicability. Extend the existing fingerprint only where incompatible configurations would otherwise be indistinguishable; keep calibration metadata out of the index contract.

2. **Make missing and stale behavior explicit.** Inspect `CalibrationStore::resolve` before wiring it in: a matching record is returned without measurement, the missing branch can return a conservative fallback or a calibration-command outcome, and the stale branch currently attempts to queue recalibration. The abstract permits starting with stale results; stale does not mean compatible. Reuse an older result only if its applicability can still be established, report it as stale, and never apply an incompatible record. For missing, unreadable, incompatible, or unusable records, use the policy’s most precise supported default, reported as **uncalibrated**, or return an actionable error. An ordinary open or timed search must not start a measurement job. Provide an explicit, bounded calibration path that measures the production configurations and saves through the existing store. If the no-measurement path requires changing the resolver’s contract, raise that question before changing it; do not silently alter the behavior of other callers.

3. **Select measured configurations inside the executing subengine.** Keep the existing public `Precision` type and its `0..255` representation of the abstract’s normalized scale. `FASTEST` through `MOST_PRECISE` expresses a relative wish, not a dtype, an error bound, or an accuracy level comparable across devices. Before calling `ProfileSelector`, filter to measured configurations that the actual device and runner can execute for this operation, index layout, and workload, and that meet any hard calibration tolerance. Select the nearest remaining position; ties prefer the more precise position. A wish never overrides a hard tolerance. If only one configuration is eligible, report it honestly and use it for all wishes. Do not turn capability flags, aliases of the same execution path, or defaults into additional measured profiles.

4. **Bind the selection to production scoring.** Carry the wish to the CPU candidate scorer and GPU runner, including when either subengine may claim the work in dual mode. Bind the selected configuration to the concrete registered kernel and runner settings that execute it. If that path cannot run, use a supported, explicitly reported fallback or return an error; do not execute a substitute and report a calibrated hit. Keep query and document encoding, ingest batching, document dtype, and model/index compatibility unchanged. Do not use the scoring wish to select ingest or storage settings. Reading FP16 documents into a wider type cannot recover bits lost at storage time. Any calibrated encoder or batching work is a separate follow-up; agree on its wish contract before changing the API.

5. **Expose the wish, not profile internals.** Let callers exercise different wishes through the existing façade and add an optional `--precision <0..255>` to the existing search example without changing its default. Diagnostics should identify the requested level, executing device, scoring stage, effective profile position or fallback reason, and the settings actually used. Keep profile types and selection inside the subengines. Tests must observe actual dispatch or structured execution data; logs alone do not prove execution.

## Acceptance

- Deterministic tests supply two distinguishable measured configurations to the production selection and dispatch path. Verify that `FASTEST` and `MOST_PRECISE` execute different configurations when both are eligible. Cover a tie, an incompatible configuration, and a configuration over a hard tolerance. Verify that a single eligible configuration is reported as one, with no manufactured alternative.
- A valid stored record is reused without calling the measurement backend. Missing, stale, and unsupported records follow the stated policy without starting measurement on ordinary open. Incompatible records never appear as calibrated execution; any allowed compatible stale use is distinguishable from a fresh hit. Explicit calibration saves a record that the next open reuses.
- Verify CPU-only, GPU-only, and dual search. Use `DeviceStats` as device-execution evidence and dispatch observations as configuration evidence. In dual mode, the reported selection belongs to the subengine that actually scored. GPU-only may tokenize on CPU but must not fall back implicitly to CPU scoring. Compare scorer variants using the same query vector and index snapshot, checking numerical bounds rather than bitwise agreement or relevance.
- Run the existing tests from `/home/user/xyan/xy.ai.workbench/rag/resident` with `CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3`. Use `./model/multilingual-e5-small` for local model verification and verify the `sm_75` path if the GTX 1660 SUPER is available. Report what ran, what passed, and which paths were unavailable. Do not invent measurements.

## Constraints

Keep project text and new code in English. No new crates or Cargo features without asking. Respect module layout, dependency direction, and existing execution contracts. Keep `lib.rs` limited to declarations and re-exports; do not expose device internals. Raise any necessary public or internal contract change before implementing it. Do not change chunking, ranking, candidate generation, multi-vector retrieval, or serving. Numerical calibration governs the speed–accuracy trade-off of an operation, not retrieval quality or agent navigability.