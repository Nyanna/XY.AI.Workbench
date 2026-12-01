Im Konzept in `/home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md` in dem Bereich Präzision, Kalibrierung und Profile etwas unklar. Vor allem fehlt hier Abstrakt und Invarianz.

Verbessere das unter Verwendung des frühen Originalentwurfs `/home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md`
SystemInit:  id=722d15ab-d086-47aa-b20e-6f22970be09b, cwd=/home/user/xyan/xy.ai.workbench/rag/resident, model=claude-opus-5-5
Text:
 Ich lese zuerst beide Dokumente.
ReasoningToken: 12
Control Request:
```yaml
id: 1851-1-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
  - /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
  reason: "Struktur des Konzepts und des Originalentwurfs erfassen, um den Bereich Präzision/Kalibrierung/Profile zu finden"
```
/answer 1851-1-0 allow
Control Request:
```yaml
id: 1851-2-1
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
        nodes:
        - id: NnvA
          excert: "# Resident"
          children:
          - id: NnvA.SAgt
            excert: "## Zweck und Rahmen"
            children:
            - id: NnvA.SAgt.4t3O|9UT4
              excert: '- Resident ist eine dauerhaft lauffähige Engine für Embedding und Similarity ge…'
            - id: NnvA.SAgt.Z2b9
              excert: "### Initiale Zielumgebung"
            - id: NnvA.SAgt.5wYk
              excert: "### Initiale Modelle, Formate, Abhängigkeiten"
          - id: NnvA.JP5l
            excert: "## Leitprinzipien"
          - id: NnvA.cwKh
            excert: "## Komponentenstruktur"
            docstring: "Normalizer meint einmal den Modell Tokenizers als auch eine externe, vorgeschal…"
          - id: NnvA.vVFz
            excert: "## Typischer Ablauf"
          - id: NnvA.l763
            excert: "## Engine"
          - id: NnvA.LPZH
            excert: "## Task"
            children:
            - id: NnvA.LPZH.rAsT|MbYL
              excert: "- Kapselt Daten, Parameter, Ergebnis, Zustand und Operationen (mit Rückverweis …"
            - id: NnvA.LPZH.hfbm
              excert: "### Task Issuer"
            - id: NnvA.LPZH.gxTb
              excert: "### Embedding-Task"
            - id: NnvA.LPZH.6iBv
              excert: "### Similarity-Task"
          - id: NnvA.NMhN
            excert: "## Planner, Expander, Operation"
            children:
            - id: NnvA.NMhN.tpFv
              excert: "### Planner"
            - id: NnvA.NMhN.MQKi
              excert: "### Expander"
            - id: NnvA.NMhN.wxp7
              excert: "### Operation"
            - id: NnvA.NMhN.XfjM
              excert: "### Expansionsregeln (Beispiele)"
            - id: NnvA.NMhN.7RAw
              excert: "### Materialisieren"
          - id: NnvA.QvIE
            excert: "## Processor"
            children:
            - id: NnvA.QvIE.lByy
              excert: "### Struktur"
            - id: NnvA.QvIE.Bh0U
              excert: "### Worker"
            - id: NnvA.QvIE.noPJ
              excert: "### Worker-Schleife (Prioritätsreihenfolge, nach jeder Operation neu geprüft)"
            - id: NnvA.QvIE.TgAr
              excert: "### GPU-Abschluss"
          - id: NnvA.KyO5
            excert: "## Queue"
            children:
            - id: NnvA.KyO5.lByy
              excert: "### Struktur"
            - id: NnvA.KyO5.8eGx
              excert: "### Knoten"
            - id: NnvA.KyO5.GuH5
              excert: "### Zustandsübergänge"
          - id: NnvA.fFs8
            excert: "## Pull-Ausführung der Subengines"
            children:
            - id: NnvA.fFs8.3tcB
              excert: "### Schleife und Iteration"
            - id: NnvA.fFs8.ozNG
              excert: "### Lanes, Batches, Ressourcen"
            - id: NnvA.fFs8.I9BW
              excert: "### Notify-Topologie"
            - id: NnvA.fFs8.m6rT
              excert: "### Regeln"
          - id: NnvA.mQzo
            excert: "## Subengines"
            children:
            - id: NnvA.mQzo.4iQW
              excert: "### Gemeinsam"
            - id: NnvA.mQzo.CMLT
              excert: "### Invarianten"
            - id: NnvA.mQzo.2Ek9
              excert: "### CPU"
            - id: NnvA.mQzo.MiBv
              excert: "### GPU"
            - id: NnvA.mQzo.wR2r
              excert: "### Gemeinsame Ressourcen (CPU-seitig, von beiden genutzt)"
          - id: NnvA.rlYc
            excert: "## Geräte, Lanes, Speicher"
            children:
            - id: NnvA.rlYc.aR3n
              excert: "### Geräte und Kontexte"
            - id: NnvA.rlYc.UVna
              excert: "### Speicher"
          - id: NnvA.nMt9
            excert: "## Index, Manager, Synchronisation"
            children:
            - id: NnvA.nMt9.9Sce
              excert: "### Index"
            - id: NnvA.nMt9.wetR
              excert: "### Drei Schichten"
            - id: NnvA.nMt9.vRR0
              excert: "### Kernel-Schnittstelle und Layouts"
            - id: NnvA.nMt9.E4L5
              excert: "### Segmente und Slots"
            - id: NnvA.nMt9.oRUi
              excert: "### Manager-Disziplin (nie den Kernel blockieren)"
            - id: NnvA.nMt9.vjG3
              excert: "### Kommunikationsslot (feste Reihenfolge)"
            - id: NnvA.nMt9.Mz5R
              excert: "### Indexaufbau durch Kernel"
            - id: NnvA.nMt9.BRJO
              excert: "### Synchronisation und Echo-Vermeidung"
            - id: NnvA.nMt9.kdRx
              excert: "### Residenz und Laden"
          - id: NnvA.bYPH
            excert: "## Encoder, Kernel, Scoring"
            children:
            - id: NnvA.bYPH.opHW
              excert: "### Encoder"
            - id: NnvA.bYPH.zj9O
              excert: "### Kernel"
            - id: NnvA.bYPH.u70v
              excert: "### MaxSim und Top-k"
            - id: NnvA.bYPH.bRrc
              excert: "### Arbeitsabschnitte und Anfrage-Batching"
          - id: NnvA.Fugy
            excert: "## Präzision, Kalibrierung, Profile"
            children:
            - id: NnvA.Fugy.SOkw
              excert: "### Prinzipien"
            - id: NnvA.Fugy.G3AF
              excert: "### Fähigkeitenmenge"
            - id: NnvA.Fugy.uJHw
              excert: "### Profilbildung"
            - id: NnvA.Fugy.v7I5
              excert: "### Wunsch und Abgleich"
            - id: NnvA.Fugy.tdDL
              excert: "### Persistenz"
      - path: /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
        nodes:
        - id: H7vE
          excert: "# Resident: Präzision, Kalibrierung und Profile (Ergänzung)"
          docstring: Ergänzung zum Konzept der "Resident"-Engine (resident.md). Wird separat umgeset…
          children:
          - id: H7vE.Gbc2|1b7R
            excert: Ergänzung zum Konzept der "Resident"-Engine (`resident.md`). Wird separat umges…
          - id: H7vE.JP5l
            excert: "## Leitprinzipien"
          - id: H7vE.UTGI
            excert: "## Index und Modell: einzige harte Bindung"
          - id: H7vE.7vEO
            excert: "## Capability-Listen statt Profile"
          - id: H7vE.Hq0j
            excert: "## Calibrator (eigene Komponente)"
            docstring: "Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persiste…"
            children:
            - id: H7vE.Hq0j.QJfH|cnbt
              excert: "Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persiste…"
            - id: H7vE.Hq0j.SMEu
              excert: "### Ablauf"
            - id: H7vE.Hq0j.3gsi
              excert: "### Messmethodik (jeder Check ist ein Mini-Benchmark)"
            - id: H7vE.Hq0j.iRuE
              excert: "### Kombinatorische Explosion begrenzen"
          - id: H7vE.uJHw
            excert: "## Profilbildung"
          - id: H7vE.bHTO
            excert: "## Task-Parameter und Matching"
          - id: H7vE.0xLu
            excert: "## Pull-Mechanismus"
          - id: H7vE.bY9Z
            excert: "## Persistenz (CalibrationStore)"
          - id: H7vE.D0hc
            excert: "## Laufzeit-Fehlerbehandlung"
          - id: H7vE.0EPx
            excert: "## Nicht Teil dieser Ergänzung"
          - id: H7vE.ZgWi
            excert: "## Umsetzungsvorgaben für den Agenten"
```
/answer 1851-2-1 allow
Control Request:
```yaml
id: 1851-3-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
  - path: /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
    ids:
    - NnvA.SAgt
    - NnvA.JP5l
    - NnvA.cwKh
    - NnvA.mQzo
    - NnvA.nMt9.9Sce
    - NnvA.nMt9.vRR0
    - NnvA.bYPH
    - NnvA.Fugy
    - NnvA.LPZH
  reason: "Vollständigen Inhalt des Präzisionsbereichs, des Originalentwurfs sowie relevanter Kontextabschnitte (Leitprinzipien, Invarianten, Index, Encoder) lesen"
```
/answer 1851-3-0 allow
Control Request:
```yaml
id: 1851-4-3
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
        nodes:
        - id: H7vE
          excert: "# Resident: Präzision, Kalibrierung und Profile (Ergänzung)"
          docstring: Ergänzung zum Konzept der "Resident"-Engine (resident.md). Wird separat umgeset…
          children:
          - id: H7vE.Gbc2|1b7R
            excert: Ergänzung zum Konzept der "Resident"-Engine (`resident.md`). Wird separat umges…
          - id: H7vE.JP5l
            excert: "## Leitprinzipien"
          - id: H7vE.UTGI
            excert: "## Index und Modell: einzige harte Bindung"
          - id: H7vE.7vEO
            excert: "## Capability-Listen statt Profile"
          - id: H7vE.Hq0j
            excert: "## Calibrator (eigene Komponente)"
            docstring: "Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persiste…"
            children:
            - id: H7vE.Hq0j.QJfH|cnbt
              excert: "Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persiste…"
            - id: H7vE.Hq0j.SMEu
              excert: "### Ablauf"
            - id: H7vE.Hq0j.3gsi
              excert: "### Messmethodik (jeder Check ist ein Mini-Benchmark)"
            - id: H7vE.Hq0j.iRuE
              excert: "### Kombinatorische Explosion begrenzen"
          - id: H7vE.uJHw
            excert: "## Profilbildung"
          - id: H7vE.bHTO
            excert: "## Task-Parameter und Matching"
          - id: H7vE.0xLu
            excert: "## Pull-Mechanismus"
          - id: H7vE.bY9Z
            excert: "## Persistenz (CalibrationStore)"
          - id: H7vE.D0hc
            excert: "## Laufzeit-Fehlerbehandlung"
          - id: H7vE.0EPx
            excert: "## Nicht Teil dieser Ergänzung"
          - id: H7vE.ZgWi
            excert: "## Umsetzungsvorgaben für den Agenten"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md instead."
      - path: /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
        nodes:
        - id: NnvA.SAgt
          type: Section
          excert: "## Zweck und Rahmen"
          children:
          - id: NnvA.SAgt.4t3O|9UT4
            type: BlockGroup
            code: "- Resident ist eine dauerhaft lauffähige Engine für Embedding und Similarity gegen einen Index.\n\t- Perspektivisch kann sie um Inferenz ergänzt werden.\n- Eine RAG-Anwendung startet sie. Nutzbar ist sie als Server, Library, Dienst oder über die CLI.\n- Es gibt zwei Subengines (CPU, GPU). Beide ziehen ihre Arbeit selbstorganisiert aus Queues.\n- Speichereffizient: Nach der Initialisierung ist die Engine bereit, Ressourcen werden erst bei Bedarf geladen.\n"
          - id: NnvA.SAgt.Z2b9
            type: Section
            code: |
              ### Initiale Zielumgebung
              - GTX 1660 SUPER, SM 7.5 (Turing), Treiber 610.57.04, CUDA 13.3.73 (Build 38244171_0).
              - Kernel werden zur Laufzeit (JIT) für die vorhandene Architektur übersetzt.
              - Turing reicht für die Acquire-Loads, die ab SM 7.0 verfügbar sind.
          - id: NnvA.SAgt.5wYk
            type: Section
            code: |
              ### Initiale Modelle, Formate, Abhängigkeiten
              - Erstes Modell multilingual-e5-small. Perspektivisch multiple simultan.
              - Der Modellsatz ist fest und wird vor der Initialisierung konfiguriert.
              - Modelle und Tokenizer liegen in kompatiblen Formaten vor, die Gewichte als safetensors.
        - id: NnvA.JP5l
          type: Section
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
          type: Section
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
        - id: NnvA.mQzo
          type: Section
          excert: "## Subengines"
          children:
          - id: NnvA.mQzo.4iQW
            type: Section
            code: |
              ### Gemeinsam
              - Jede Subengine liefert eine Fähigkeitenmenge und registriert Ressourcen und Lanes in den eigenen und gemeinsamen Queues.
              - Sie kalibriert ihre Hardware per Benchmark und leitet daraus Präzisionsprofile ab.
              - Sie implementiert ihre Rechenpfade hardwareoptimal und entscheidet selbst.
          - id: NnvA.mQzo.CMLT
            type: Section
            code: |
              ### Invarianten
              - In öffentlichen Signaturen kein Tensor und kein Rohzeiger, nur Region und Layout.
              - GPU-Arbeit läuft nur über einen Ausführungskontext, nie auf dem Default-Stream.
              - Kernel nur über das Kernel-Register. Bibliothekskernel sind dort nur eine weitere Implementierung.
              - Planung und Zuteilung kennen weder die NN-Bibliothek noch CUDA-Graphs.
          - id: NnvA.mQzo.2Ek9
            type: Section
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
            type: Section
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
            type: Section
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
        - id: NnvA.nMt9.9Sce
          type: Section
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
        - id: NnvA.nMt9.vRR0
          type: Section
          code: |
            ### Kernel-Schnittstelle und Layouts
            - Der Kernel liefert nur Adresse/Offset und Score. Die Form ist ein Implementierungsdetail. Während der Berechnung gibt es keine Kommunikation.
            - Festes Layout (Stride): Eintragsgrenzen per Arithmetik.
            - Variables Layout: Offset-Tabelle aus Präfixsummen, vom Manager gebaut.
            - Der Kernel traversiert nie. MaxSim aggregiert je Eintrag über Stride oder Tabelle, ohne Identität.
            - Eine Kandidatenmenge ist ein variables Layout, egal ob die Tabelle auf kompakte Kopien oder bestehende Segmente zeigt.
            - Rückabbildung durch den Manager: bei festem Layout per Arithmetik, bei variablem per Binärsuche oder Intervall-Map auf Arena-Offsets.
        - id: NnvA.bYPH
          type: Section
          excert: "## Encoder, Kernel, Scoring"
          children:
          - id: NnvA.bYPH.opHW
            type: Section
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
            type: Section
            code: |
              ### Kernel
              - Register: (Name, Datentyp, Architektur) → geladene Funktion. Quellen:
                - JIT für die Zielarchitektur
                - vorkompilierter Binär-Fallback bei zu altem Treiber
                - Bibliothekskernel
              - Zur Übersetzungszeit fest: Datentyp, Dimension, Kachelgröße (Varianten als eigene Funktionen).
              - Dynamisch über den Parameterblock: Slot-Indizes, Zähler, Segmenttabelle, Anfragelänge, Kopf und Ende.
          - id: NnvA.bYPH.u70v
            type: Section
            code: |
              ### MaxSim und Top-k
              - Die Op erhält einen Slot-Bereich (Segment, von, bis) und einen Anfrage-Batch und liefert Scores je Slot.
              - Phase 1: Kachelkette aus Bibliotheksoperationen (MatMul, Maske, Max, laufendes Max über Token-Kacheln, Summe über Anfragetokens). Die Zwischenmatrix ist durch die Kachelgröße begrenzt.
              - Später ein fusionierter Kernel ohne Zwischenmatrix im VRAM, hinter derselben Op.
              - CPU: Schleife je Slot mit laufendem Max je Anfragetoken, SIMD, keine Matrix über Slots.
              - Die Dokumentseite ist maskiert, die Maskentokens der Anfrage zählen mit.
              - Top-k wird je Abschnitt lokal reduziert, das Zusammenführen läuft auf der CPU.
          - id: NnvA.bYPH.bRrc
            type: Section
            code: |
              ### Arbeitsabschnitte und Anfrage-Batching
              - Ein Abschnitt ist die Planungseinheit mit Zeitbudget. Seine Größe richtet sich adaptiv nach dem gemessenen Durchsatz.
              - Unterbrechung nur an Abschnittsgrenzen. Anfragen überholen Indexier-Abschnitte.
              - Eine Kachel wird gegen alle wartenden Anfragen bewertet, um die Lesekosten zu amortisieren.
        - id: NnvA.Fugy
          type: Section
          excert: "## Präzision, Kalibrierung, Profile"
          children:
          - id: NnvA.Fugy.SOkw
            type: Section
            code: |
              ### Prinzipien
              - Zwischen CPU und GPU gibt es keinen Rundungs- oder Datentypvertrag.
              - Präzision ist ein Wunsch, keine Zusicherung (Float 0–1, 0 = schnellste, 1 = präziseste).
          - id: NnvA.Fugy.G3AF
            type: Section
            code: |
              ### Fähigkeitenmenge
              - Pro Parameterachse die verfügbaren Werte.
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
              - Keine vordefinierten Profilnamen und keine Profil-Enum. Achsen und Werte sind je Hardware erweiterbar, ohne Änderung an Fassade oder Task-API.
          - id: NnvA.Fugy.uJHw
            type: Section
            code: |
              ### Profilbildung
              - Profile ergeben sich allein aus der Streuung der Pareto-Front, Anzahl 1 bis n.
              - Zu nahe Punkte werden zusammengefasst, künstliche Profile gibt es nicht.
              - Die Streuungsschwelle ist die einzige Konfiguration für die Profilanzahl. Sie gilt auf der normierten Skala und ist damit modell- und hardwareunabhängig.
              - Redundante Profile (praktisch gleiche Zeit und gleiches Ergebnis, z. B. gleicher Emulationspfad) werden nicht aktiviert.
              - Profile sind unbenannte Indizes mit Position 0–1:
                - Zeit (z. B. logarithmisch) und Abweichung werden auf 0–1 normiert.
                - Die Bogenlänge entlang der Front wird berechnet.
                - Schnellstes Profil = 0, genauestes = 1, die übrigen proportional zur kumulierten Distanz (nicht nach Rang, das verzerrt).
                - Bei genau einem Profil gilt 0,5.
              - Die Ordnung kommt aus der Messung. Reduzierte Genauigkeit, die durch Emulation langsamer ist, wird herabgestuft oder nicht aktiviert.
              - Ohne aktives Profil für ein Modell ist die Subengine für dieses Modell gesperrt.
          - id: NnvA.Fugy.v7I5
            type: Section
            code: |
              ### Wunsch und Abgleich
              - Werte außerhalb von 0–1 werden geklemmt, NaN ist ein Fehler.
              - Es gewinnt das Profil mit dem kleinsten Abstand zum Wunsch, bei Gleichstand deterministisch das genauere.
              - Jede Subengine gleicht gegen ihre eigenen Profile ab. Die Skala ist relativ: 0,5 bedeutet auf CPU und GPU nicht dasselbe.
              - Bei aktivem Profil ist der Wunsch immer erfüllbar, ohne Fehler und ohne Warten.
          - id: NnvA.Fugy.tdDL
            type: Section
            code: |-
              ### Persistenz
              - Die Kalibrierung läuft einmal initial und wird je Maschine in einer Datei gespeichert.
              - Sie gilt je (Modell, Subengine), weil das Verhalten von Dimension und Sequenzlänge abhängt.
              - Fingerprint als Schlüssel: GPU-Modell, Treiber- und Plattformversion, CPU-Modell, Modell-ID, Engine-Version.
              - Zustände:
                - **kalibriert:** laden und verwenden
                - **veraltet** (Fingerprint weicht ab): mit dem alten Ergebnis starten
                - **fehlend:** konservativer Standard (genaueste gültige Kombination, mit Warnung) oder expliziter Kalibrierbefehl
              - Zusätzlich gespeichert, für Diagnose und Nachmessung: Instabil-Markierungen, Verwerfungen wegen überschrittener Max-Abweichung, Pruning-Ergebnisse.
        - id: NnvA.LPZH
          type: Section
          excert: "## Task"
          children:
          - id: NnvA.LPZH.rAsT|MbYL
            type: BlockGroup
            code: |
              - Kapselt Daten, Parameter, Ergebnis, Zustand und Operationen (mit Rückverweis auf den Task).
              - Das Parameterobjekt ist erweiterbar.
              - Priorität, kompatible Ressource, Modell und Modus sind Metadaten. Die Queue kennt sie nicht.
              - Der Expander zerlegt den Task in eine Operationskette.
          - id: NnvA.LPZH.hfbm
            type: Section
            code: |
              ### Task Issuer
              - Blockiert auf das Ergebnissignal und wacht zusätzlich periodisch auf, um den Zustand zu prüfen.
              - Reihenfolge: Notify anmelden → Zustand lesen → warten. So geht kein Notify verloren.
              - Timeout ist die eigene Deadline. „Abgebrochen“ wird lokal abgeleitet.
          - id: NnvA.LPZH.gxTb
            type: Section
            code: |
              ### Embedding-Task
              - Ein: Text. Parameter: Zielmodell, Präzision, weitere. Aus: Eintragsreferenzen oder Index-IDs.
              - Optional schreibt er Embedding und Metadaten direkt in den Index.
          - id: NnvA.LPZH.6iBv
            type: Section
            code: |
              ### Similarity-Task
              - Ein: Text. Parameter: Index, daraus abgeleitetes Modell, Präzision.
              - Aus: Referenzen oder IDs (Chunk, Zeile, Bereich, Datei, Index) mit Score.
```
/answer 1851-4-3 allow
Control Request:
```yaml
id: 1851-5-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
    ids:
    - H7vE.Gbc2|1b7R
    - H7vE.JP5l
    - H7vE.UTGI
    - H7vE.7vEO
    - H7vE.Hq0j
    - H7vE.uJHw
    - H7vE.bHTO
    - H7vE.0xLu
    - H7vE.bY9Z
    - H7vE.D0hc
    - H7vE.0EPx
    - H7vE.ZgWi
  reason: Inhalt aller Abschnitte des Originalentwurfs resident_precision.md lesen
```
/answer 1851-5-0 allow
Control Request:
```yaml
id: 1851-6-5
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/project/done/resident_01/resident_precision.md
        nodes:
        - id: H7vE.Gbc2|1b7R
          type: BlockGroup
          code: |
            Ergänzung zum Konzept der "Resident"-Engine (`resident.md`). Wird separat umgesetzt. Betrifft Rechenpräzision, Kalibrierung und Task-Matching der Subengines (CPU, GPU/CUDA). Stack unverändert (candle, cudarc, tokenizers, tokio).
        - id: H7vE.JP5l
          type: Section
          code: |
            ## Leitprinzipien

            - Subengines, Kernel, Modelle und Indizes sind **nicht gekoppelt**.
            - Varianz und Indeterminismus sind zugunsten von Auslastung und Performance erlaubt (Fusion, Atomics, unterschiedliche Rundung je Hardware).
            - Ergebnisse von Embedding und Vergleich sind **akzeptierte Variablen**, keine Garantien.
            - Jede Subengine implementiert Rechenpfade **hardwareoptimal und selbst entscheidend**. Es gibt keinen Rundungspunkt- oder dtype-Vertrag zwischen CPU und GPU.
            - Akkumulierende Genauigkeitsverluste sind ein Problem der äußeren Schichten (Chunking, Query, Indexstruktur, Reranking, Kandidaten-k), nicht der Engine. Die Engine verbürgt keine Qualität.
            - Der Task-Parameter für Präzision ist ein **Wunsch**, keine Zusicherung.
            - Die Kalibrierung darf den Nutzer nie unterbrechen oder blockieren.
        - id: H7vE.UTGI
          type: Section
          code: |
            ## Index und Modell: einzige harte Bindung

            - Der Index ist ein eigenes Objekt. Seine RAM- und Persistenzrepräsentation ist dieselbe Instanz, VRAM ist ein abgeleiteter Spiegel.
            - Der Index kennt weder Engine noch Profil.
            - Die einzige Kompatibilitätsbedingung ist **Modell-ID und Dimension** im Index-Header. Vektoren verschiedener Modelle sind nicht vergleichbar.
            - Ein Metadatum "erzeugendes Profil" ist höchstens optionale Diagnose, keine Pflicht.
        - id: H7vE.7vEO
          type: Section
          code: |
            ## Capability-Listen statt Profile

            - Jede Subengine liefert ein `CapabilitySet`: pro Parameterachse die verfügbaren Werte.
            - Beispiele GPU: Operanden `{fp32, fp16}`, Akkumulator `{fp32, fp16}`, Scoring `{fp32, fp16, int8-dp4a}`, Fusion `{an, aus}`, Batchgröße, Tile-Größe.
            - Beispiele CPU: Operanden `{fp32, fp16→fp32}`, Scoring `{fp32, int8}`, Threads, Tile-Größe.
            - Es gibt **keine** vordefinierten Profilnamen und kein fest codiertes Profil-Enum.
            - Achsen und Werte sind pro Hardware erweiterbar, ohne Änderung an Fassade oder Task-Schnittstelle.
            - The index manager's gather-versus-segment load decision contributes the numeric axis `density` (permille of a segment's bytes that must be requested for the whole segment to be loaded instead of gathered). Like `batch` and `tile` it carries a measured value and is not listed in the static capability sets; a profile configuration that contains it overrides the manager default.
        - id: H7vE.Hq0j
          type: Section
          excert: "## Calibrator (eigene Komponente)"
          docstring: "Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persiste…"
          children:
          - id: H7vE.Hq0j.QJfH|cnbt
            type: BlockGroup
            code: |
              Aufgaben: Aufzählung, Pruning, Messung, Pareto-Auswahl, Profilbildung, Persistenz.
          - id: H7vE.Hq0j.SMEu
            type: Section
            code: |
              ### Ablauf

              1. Kombinationen aus dem `CapabilitySet` aufzählen (kartesisch, mit Pruning).
              2. Jede Kombination als Mini-Benchmark messen, dabei gleichzeitig Abweichung gegen die fp32-Referenz erfassen.
              3. Ungültige Kombinationen verwerfen: NaN/Inf, degenerierte Ausgabe (konstante Vektoren, Norm außerhalb des plausiblen Bereichs), Abweichung über der konfigurierbaren **Maximalabweichung** (= inkompatibel, kein Fehler im Betrieb, nur nicht aktiviert).
              4. Pareto-Front aus Zeit und Abweichung bilden.
              5. Profile aus der Front ableiten (siehe unten).
              6. Ergebnis persistieren.
          - id: H7vE.Hq0j.3gsi
            type: Section
            code: |
              ### Messmethodik (jeder Check ist ein Mini-Benchmark)

              - Mindestens 3 Wiederholungen pro Kombination.
              - Kombinationen **interleaved** messen (nicht A komplett, dann B), damit Lastschwankungen alle gleich treffen.
              - Nur **Relationen** zählen, keine Absolutwerte. Stabilitätsprüfung auf dem Verhältnis zwischen Kombinationen, nicht auf Einzelzeiten.
              - Robuste Statistik: Median oder Minimum statt Mittelwert (Last verzerrt nur nach oben).
              - Adaptive Entscheidung nach Streuung (Variationskoeffizient oder relative Spannweite):
                - Streuung klein: stabil, fertig.
                - Samples intern verrauscht: mehr Samples pro Wiederholung.
                - Wiederholungen driften auseinander, Samples intern stabil: ganzen Durchlauf wiederholen.
              - Abbruch bei Stabilität, nicht nach fester Zeit.
              - Harte Obergrenze (maximale Wiederholungen oder Zeitbudget). Bei Erreichen: besten Zwischenstand verwenden, als `unstable` loggen und persistieren, nicht blockieren, nicht abbrechen.
              - `unstable`-Ergebnisse dürfen bei nächster Gelegenheit (manuell aktivierte Kalibirerung) nachgemessen werden.
              - Niedrige Thread-Priorität. Auf der GPU gibt es keine Preemption: Testset und Einzelläufe kurz halten, damit wartende Tasks nicht verzögert werden.
              - Das Testset enthält Längenvarianz bis zur konfigurierten Maximalsequenzlänge (Prüfung der Verarbeitbarkeit: Speicher, Overflow), nicht der Retrieval-Qualität.
          - id: H7vE.Hq0j.iRuE
            type: Section
            code: |
              ### Kombinatorische Explosion begrenzen

              - Achsen mit unabhängigem Effekt getrennt messen (z. B. Batch- und Tile-Größe separat von dtype), dann nur Gewinner kombinieren.
              - Dominierte Kombinationen früh abbrechen (bereits langsamer und ungenauer als eine bekannte).
              - Es wird nur die Pareto-Front benötigt, Pruning ist daher verlustfrei bezogen auf das Ergebnis.
        - id: H7vE.uJHw
          type: Section
          code: |
            ## Profilbildung

            - Profile werden **allein aus dem Spread** der Pareto-Front abgeleitet. Die Anzahl ist variabel (1 bis n), nicht auf drei festgelegt.
            - Liegen Punkte nicht ausreichend auseinander, werden sie zusammengefasst. Es werden keine künstlichen Profile erzeugt.
            - Der Spread-Schwellwert ist die **einzige** Konfiguration, die die Profilanzahl bestimmt. Er ist in der **normierten Skala** definiert (modell- und hardwareunabhängig).
            - Redundante Profile (praktisch identische Zeit und identisches Ergebnis, z. B. gleicher Emulationspfad) werden nicht aktiviert.
            - Profile sind **unbenannte Indizes** mit einer Position `p ∈ [0,1]`.
            - Positionsbestimmung:
              - Koordinaten normieren (Zeit und Abweichung jeweils auf 0..1, Zeit z. B. logarithmisch).
              - Bogenlänge entlang der Front berechnen.
              - Schnellstes Profil bei `p = 0`, genauestes bei `p = 1`, übrige proportional zur kumulierten Distanz (keine reine Rangnummer, da diese Abstände verzerrt).
              - Bei genau einem Profil gilt `p = 0.5` per Konvention.
            - Profil-Ordnung ergibt sich aus der Messung (auch der umgekehrte Fall: reduzierte Genauigkeit, die durch Emulation langsamer ist, wird erkannt und herabgestuft oder nicht aktiviert).
            - Eine Engine ohne aktives Profil für ein Modell ist für dieses Modell gesperrt.
        - id: H7vE.bHTO
          type: Section
          code: |
            ## Task-Parameter und Matching

            - `TaskParams.precision: f32`, Skala **0 = fast, 1 = precision**. Orientierung muss in Doku und Typ-Dokumentation ausdrücklich stehen.
            - Werte außerhalb `[0,1]` werden **geklemmt**, `NaN` ist ein Fehler.
            - Matching: Profil mit minimalem `|t − p|`. Bei Gleichstand gewinnt deterministisch das **genauere** Profil.
            - Jede Subengine matcht gegen ihre **eigenen** Profile. Die Skala ist relativ zur Engine: `t = 0.5` ist nicht auf CPU und GPU dasselbe Genauigkeitsniveau.
            - Ein Wunsch ist immer erfüllbar (es gibt immer ein nächstliegendes aktives Profil). Es gibt keinen Fehler und kein Warten wegen nicht verfügbarem Profil.
        - id: H7vE.0xLu
          type: Section
          code: |
            ## Pull-Mechanismus

            - Filterprädikate beim Claim: Priorität, Modell-/Index-Affinität, Verfügbarkeit (Modell nicht gesperrt).
            - Es gibt **kein** Profil-Prädikat und keine Konsistenzbedingung zwischen Tasks.
            - Lastverteilung bleibt rein selbstorganisiert über den realen Fortschritt der Subengines. Es werden **keine Durchsatzwerte aus der Kalibrierung** für die Verteilung verwendet.
        - id: H7vE.bY9Z
          type: Section
          code: |
            ## Persistenz (CalibrationStore)

            - Kalibrierung läuft **initial einmal** und wird auf derselben Maschine persistiert (Datei).
            - Dadurch darf die Erstkalibrierung lang sein.
            - Kalibrierung gilt pro **Modell × Subengine** (Verhalten hängt von Dimension und Sequenzlänge ab).
            - Schlüssel (Fingerprint): GPU-Modell, Treiber-/CUDA-Version, CPU-Modell, Modell-ID, Engine-Version.
            - Zustände: `Calibrated | Stale | Missing`.
              - `Calibrated`: laden und verwenden.
              - `Stale` (Fingerprint abweichend): mit altem Ergebnis starten
              - `Missing`: konservativer Default (genaueste gültige Kombination, Warnung) oder explizites `calibrate`-Kommando.
            - Persistiert werden auch `unstable`-Markierung, Maximalabweichungs-Verwerfungen und Pruning-Ergebnisse (für Diagnose und Nachmessung).
        - id: H7vE.D0hc
          type: Section
          code: |
            ## Laufzeit-Fehlerbehandlung

            - Typisierte Fehler (`thiserror`): `Incompatible`, `CalibrationUnstable`, `NoActiveProfile`, `InvalidPrecision` (NaN).
            - Logging über `tracing`: Kalibrierungsergebnis pro Kombination, verworfene Kombinationen mit Grund, abgeleitete Profile (Anzahl, Positionen), gewähltes Profil pro Task auf Debug-Level.
            - Lazy-Initialisierung: Ein inkompatibles oder gesperrtes Modell fällt erst beim ersten Task auf. Der Fehler geht sauber an den wartenden Task zurück, die Subengine wird für dieses Modell markiert, damit Folgetasks die Prüfung nicht wiederholen.
            - Kein Laufzeitcheck pro Batch als Spezifikationsanforderung (ein Batch ändert weder Kernel, Index noch Gewichte).
            - Keine stille Ersetzung durch andere Rechenpfade außerhalb der beschriebenen Profil-Abbildung.
        - id: H7vE.0EPx
          type: Section
          code: |
            ## Nicht Teil dieser Ergänzung

            - Chunking, Query-Formulierung, Reranking, Kandidaten-k, Indexstruktur: Aufgabe der Suchschicht.
            - Index-Persistenzformat und VRAM-Spiegelung: unverändert im Hauptkonzept.
            - Reproduzierbarkeit auf Bit-Ebene: ausdrücklich kein Ziel. Tests prüfen Schranken, nicht Gleichheit.
        - id: H7vE.ZgWi
          type: Section
          code: |-
            ## Umsetzungsvorgaben für den Agenten

            - Neue Komponenten: `CapabilitySet`, `Calibrator`, `CalibrationStore`, `Profile { position: f32, config }`, Matching-Funktion.
            - Rust-Konventionen: `thiserror` für Fehler, `tracing` für Logging, tokio für Async. Kalibrierung und CPU-Kernel laufen im eigenen Thread-Pool, nicht im tokio-Runtime-Thread.
            - Tests:
              - Matching: Klemmen, NaN-Fehler, Tie-Break zum genaueren, Einzelprofil.
              - Profilbildung: Spread-Schwellwert, Zusammenfassen redundanter Punkte, Positionsberechnung über Bogenlänge.
              - Pareto-Auswahl: dominierte Kombinationen werden verworfen.
              - Persistenz: Fingerprint-Wechsel führt zu `Stale`, fehlende Datei zu `Missing`.
              - Stabilitätslogik: simulierte verrauschte Messwerte (Mock-Messfunktion), Abbruch bei Obergrenze mit `unstable`.
            - Die Kalibrierung wird über ein Trait für die Messung abstrahiert (Mock für Tests, reale Kernel für Betrieb).
```
/answer 1851-6-5 allow
Text:
 Ich prüfe noch, wie andere Abschnitte Abstrakt und Invarianten formulieren, damit der Stil konsistent bleibt.
ReasoningToken: 184
Control Request:
```yaml
id: 1851-7-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
    ids:
    - NnvA.l763
    - NnvA.fFs8
    - NnvA.nMt9.wetR
    - NnvA.nMt9.oRUi
    - NnvA.NMhN.tpFv
    - NnvA.vVFz
  reason: "Stilkonventionen (Einleitung/Abstrakt, Invarianten, Regeln) anderer Abschnitte im Konzept ansehen"
```
/answer 1851-7-0 deny andere Abschnitte dienen hier nicht als Vorlage für Konventionen
Thinking:
Ich ersetze jetzt den Abschnitt und ergänze Abstrakt, Begriffe, Invarianten sowie die bisher fehlenden Teile aus dem Originalentwurf.


ReasoningToken: 5320
Control Request:
```yaml
id: 1851-8-0
toolName: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/rag/resident/project/abstract.md
    id: NnvA.Fugy
    source: |
      ## Präzision, Kalibrierung, Profile

      ### Abstrakt
      Jede Subengine zeigt, welche Rechenvarianten ihre Hardware bietet (Fähigkeitenmenge). Die Kalibrierung misst je Modell die daraus gebildeten Kombinationen nach Laufzeit und Abweichung von einer f32-Referenz. Aus der Pareto-Front entstehen Profile: unbenannte Rechenkonfigurationen mit einer Position zwischen 0 (schnellste) und 1 (präziseste). Ein Task gibt die Präzision als Wunsch auf derselben Skala an, und die ausführende Subengine wählt das nächstliegende ihrer eigenen Profile. Das Ergebnis wird je Maschine gespeichert, gemessen wird also nur einmal.

      ### Begriffe
      - **Achse:** einstellbarer Parameter eines Rechenpfads (z. B. Operanden-Datentyp, Kachelgröße).
      - **Kombination:** je Achse ein Wert, also ein konkreter Rechenpfad.
      - **Abweichung:** Distanz der Ausgabe einer Kombination zur f32-Referenz.
      - **Pareto-Front:** Kombinationen, die von keiner anderen zugleich in Zeit und Abweichung übertroffen werden.
      - **Profil:** aktivierte Kombination der Front mit Position 0–1, gültig je (Modell, Subengine).
      - **Wunsch:** Präzisionsparameter des Tasks, Float 0–1.

      ### Invarianten
      - Zwischen CPU und GPU gibt es keinen Rundungs- oder Datentypvertrag. Bitgleiche Reproduzierbarkeit ist kein Ziel: Tests prüfen Schranken, nicht Gleichheit.
      - Präzision ist ein Wunsch, keine Zusicherung. Bei aktivem Profil ist der Wunsch immer erfüllbar, ohne Fehler und ohne Warten. Der einzige Fehler ist NaN.
      - Die Skala ist relativ je (Modell, Subengine). Derselbe Wert bedeutet auf CPU und GPU nicht dasselbe Genauigkeitsniveau.
      - Profile entstehen nur aus Messungen. Es gibt keine Profilnamen, keine Profil-Enum und keine künstlichen Profile.
      - Außerhalb der Subengine kennt niemand Profile, nur den Wunsch als Task-Parameter:
        - Fassade, Task-API, Planner und Queue: kein Profil-Prädikat beim Claim, keine Konsistenzbedingung zwischen Tasks.
        - Die Lastverteilung folgt allein dem realen Fortschritt der Lanes, nie den Durchsatzwerten aus der Kalibrierung.
        - Index: Die einzige harte Bindung sind Modell-ID und Dimension. Ein „erzeugendes Profil“ ist höchstens Diagnose.
      - Die Kalibrierung unterbricht oder blockiert die Nutzung nie.
      - Rechenpfade werden nur über den Abgleich gewählt. Es gibt keine stille Ersetzung durch andere Rechenpfade und keine Laufzeitprüfung je Batch, denn ein Batch ändert weder Kernel noch Index noch Gewichte.
      - Ohne aktives Profil für ein Modell ist die Subengine für dieses Modell gesperrt.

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

      ### Wunsch und Abgleich
      - Werte außerhalb von 0–1 werden geklemmt, NaN ist ein Fehler.
      - Es gewinnt das Profil mit dem kleinsten Abstand |Wunsch − Position|, bei Gleichstand deterministisch das genauere.
      - Jede Subengine gleicht nur gegen ihre eigenen Profile ab.

      ### Laufzeit und Fehler
      - Ein inkompatibles oder gesperrtes Modell fällt erst beim ersten Task auf (lazy). Der Fehler geht an den wartenden Task zurück. Die Subengine merkt sich die Sperre für dieses Modell, Folgetasks prüfen nicht erneut.
      - Fehlerarten: inkompatibel, Kalibrierung instabil, kein aktives Profil, ungültige Präzision (NaN).
      - Protokoll: Ergebnis je Kombination, verworfene Kombinationen mit Grund, abgeleitete Profile (Anzahl, Positionen), gewähltes Profil je Task auf Debug-Ebene.

      ### Persistenz
      - Die Kalibrierung läuft einmal initial und wird je Maschine in einer Datei gespeichert. Die Erstkalibrierung darf deshalb lang sein.
      - Sie gilt je (Modell, Subengine), weil das Verhalten von Dimension und Sequenzlänge abhängt.
      - Fingerprint als Schlüssel: GPU-Modell, Treiber- und Plattformversion, CPU-Modell, Modell-ID, Engine-Version.
      - Zustände:
        - **kalibriert:** laden und verwenden.
        - **veraltet** (Fingerprint weicht ab): mit dem alten Ergebnis starten.
        - **fehlend:** konservativer Standard mit Warnung oder expliziter Kalibrierbefehl. Der Standard ist die genaueste gültige Kombination und gilt als einziges aktives Profil.
      - Zusätzlich gespeichert, für Diagnose und Nachmessung: Instabil-Markierungen, Verwerfungen wegen überschrittener Maximalabweichung, Pruning-Ergebnisse.
  reason: "Abschnitt Präzision, Kalibrierung, Profile um Abstrakt, Begriffe und Invarianten ergänzen und fehlende Inhalte des Originalentwurfs übernehmen"
```
/answer 1851-8-0 allow
Result Stats: id=722d15ab-d086-47aa-b20e-6f22970be09b, total: 48218, in: 12, out: 12482, reason: 203, read: 85558, write: 35724, start: 1796154462389, end: 1796154477299, time: 14837, total: 110769, io: 0, control: 73, sent: 0, recv: 227
ReasoningToken: 203
Ich habe den Abschnitt „Präzision, Kalibrierung, Profile“ in `abstract.md` überarbeitet. Grundlage war der Originalentwurf.

**Neu hinzugekommen:**
- **Abstrakt:** ein kurzer Absatz, der den ganzen Ablauf zusammenfasst: Fähigkeitenmenge → Messung → Pareto-Front → Profile mit Position 0–1 → Abgleich mit dem Wunsch → Speichern je Maschine.
- **Begriffe:** Achse, Kombination, Abweichung, Pareto-Front, Profil und Wunsch sind jetzt definiert. Bisher wurden sie benutzt, ohne erklärt zu werden, und das war die Hauptursache für die Unklarheit.
- **Invarianten:** die festen Regeln, die vorher über die Abschnitte verteilt waren oder ganz fehlten:
  - Es gibt keinen Rundungs- oder Datentypvertrag zwischen CPU und GPU, und bitgleiche Ergebnisse sind kein Ziel.
  - Der Wunsch ist immer erfüllbar. Die Skala gilt relativ je (Modell, Subengine).
  - Profile entstehen nur aus Messungen.
  - Außerhalb der Subengine kennt niemand Profile: Es gibt kein Profil-Prädikat beim Claim, und die Lastverteilung nutzt keine Kalibrierwerte. Index und Modell sind nur über Modell-ID und Dimension verbunden.
  - Die Kalibrierung blockiert nie.
  - Es gibt keine stille Ersetzung durch andere Rechenpfade und keine Prüfung je Batch.
  - Ohne aktives Profil ist die Subengine für das Modell gesperrt.

**Aus dem Original übernommen:**
- **Kalibrierung:** Calibrator, die Schritte des Ablaufs, die Messmethodik (verschränkt gemessen, Median oder Minimum, adaptive Streuung, Obergrenze mit Markierung „instabil“, keine Preemption auf der GPU) und das Pruning.
- **Achse Dichte** in der Fähigkeitenmenge: Sie entscheidet, ob der Manager ein ganzes Segment lädt oder einzelne Einträge einsammelt. Im Original stand das auf Englisch, jetzt ist es auf Deutsch.
- **Laufzeit und Fehler:** Ein Fehler zeigt sich erst beim ersten Task, die Sperre wird gemerkt, dazu Fehlerarten und Protokoll.
- **Persistenz:** Der Hinweis „Die Erstkalibrierung darf lang sein“ ist ergänzt.

Weggelassen habe ich die Rust-Details aus dem Original (`thiserror`, `tracing`, Testliste), weil das Konzept sonst keine Bibliotheken nennt.

**Zwei Stellen, die ich selbst interpretiert habe, bitte prüfen:**
1. **Zustand „fehlend“:** Der konservative Standard gilt jetzt als *einziges aktives Profil*. Ohne diese Festlegung widerspricht er der Regel „ohne aktives Profil gesperrt“.
2. **f32-Referenz:** Ich habe offen gelassen, ob sie je Subengine gemessen wird. Wegen des fehlenden Vertrags zwischen CPU und GPU läge das nahe, aber das Original sagt dazu nichts.

Die Leitprinzipien am Anfang des Dokuments überschneiden sich teilweise mit den neuen Invarianten. Die habe ich nicht angefasst.
