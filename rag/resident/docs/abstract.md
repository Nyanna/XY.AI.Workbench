# Resident

## Zweck und Rahmen

- Resident ist eine dauerhaft lauffähige Engine für Embedding und Similarity gegen einen Index.
  - Perspektivisch kann sie um Inferenz ergänzt werden.
- Eine RAG-Anwendung startet sie. Nutzbar ist sie als Server, Library, Dienst oder über die CLI.
- Es gibt zwei Subengines (CPU, GPU). Beide ziehen ihre Arbeit selbstorganisiert aus Queues.
- Speichereffizient: Nach der Initialisierung ist die Engine bereit, Ressourcen werden erst bei Bedarf geladen.

### Initiale Zielumgebung

- GTX 1660 SUPER, SM 7.5 (Turing), Treiber 610.57.04, CUDA 13.3.73 (Build 382441710).
- Kernel werden zur Laufzeit (JIT) für die vorhandene Architektur übersetzt.
- Turing reicht für die Acquire-Loads, die ab SM 7.0 verfügbar sind.

### Initiale Modelle, Formate, Abhängigkeiten

- Erstes Modell multilingual-e5-small. Perspektivisch multiple simultan.
- Der Modellsatz ist fest und wird vor der Initialisierung konfiguriert.
- Modelle und Tokenizer liegen in kompatiblen Formaten vor, die Gewichte als safetensors.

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

## Engine

- Nach der Instanziierung konfigurierbar, danach initialisiert.
- Reiht Embedding- und Similarity-Tasks ein.
- Konfiguriert den Planner (Subengines, Indizes).

## Task

- Kapselt Daten, Parameter, Ergebnis, Zustand und Operationen (mit Rückverweis auf den Task).
- Das Parameterobjekt ist erweiterbar.
- Priorität, kompatible Ressource, Modell und Modus sind Metadaten. Die Queue kennt sie nicht.
- Der Expander zerlegt den Task in eine Operationskette.

### Task Issuer

- Blockiert auf das Ergebnissignal und wacht zusätzlich periodisch auf, um den Zustand zu prüfen.
- Reihenfolge: Notify anmelden → Zustand lesen → warten. So geht kein Notify verloren.
- Timeout ist die eigene Deadline. „Abgebrochen“ wird lokal abgeleitet.

### Embedding-Task

- Ein: Text. Parameter: Zielmodell, Präzision, weitere. Aus: Eintragsreferenzen oder Index-IDs.
- Optional schreibt er Embedding und Metadaten direkt in den Index.

### Similarity-Task

- Ein: Text. Parameter: Index, daraus abgeleitetes Modell, Präzision.
- Aus: Referenzen oder IDs (Chunk, Zeile, Bereich, Datei, Index) mit Score.

## Planner, Expander, Operation

### Planner

- Nimmt Tasks an, lässt sie expandieren und reiht die Operationen ein. Ohne passende Queue gibt es einen Fehler.
- Queues: GPU, CPU, gemeinsam. Zuordnung nach Fähigkeiten, die gemeinsame wird bevorzugt.
- Beim Erzeugen einer Operation:
  - Er aktiviert die Subengines blockierend.
  - Diese aktivieren Ressourcen und Lanes, ebenfalls blockierend (nur Aktivierung, kein Laden).
  - Die Lanes registrieren sich in den Queues.
- Schwere Ressourcen (Modelle, Indizes, Kernel) lädt nur die Iteration der Subengine, lazy.

### Expander

- Erzeugt aus einem Task (Daten, Parameter) eine Folge von Operationen.
- Übersetzt die Parameter in Index, Tokenizer, Modell, Scorer, Pooling und Präfix.
- Nutzt nur Konfigurationsregeln und die Fähigkeiten der Subengines.
- Eingaben: der Task sowie die Pipeline-Konfiguration je Modell (Präfixe, Pooling, Normalisierung, max. Sequenzlänge, Datentyp).

### Operation

- Die Parameter sind unveränderlich und dienen zum Filtern vor der Übernahme. Sie liefern die Anforderung: Ressourcenart, Modell, Index, erlaubte Subengine.
- Priorität und Task-ID sind Metadaten.
- Flag „Materialisieren“: Das Ergebnis wird bei Abschluss in den RAM geholt oder bleibt als VRAM-Verweis.
- Ein- und Ausgabe sind ein RAM-Wert oder ein Geräteverweis.
- Jede Operation gehört zu genau einem Task. Der Graph ergibt sich implizit aus der Reihenfolge.
- Jede Berechnung ist eine Operation mit expliziten Ein- und Ausgaberegionen.
- Embedding-Op: Text → Vektoren. Parameter: Zielmodell, Präzision, weitere.
- Similarity-Op: Vektoren → Scores plus Anzahl, Lücken, Streuung, Entropie, Knickpunkt. Parameter: Index, abgeleitetes Modell, Präzision.

### Expansionsregeln (Beispiele)

- Embedding: Tokenisierung (CPU) → Embedding (CPU/GPU) → Pooling + L2 → optional Schreiben in den Index.
- Anfrage-Similarity: Tokenisierung → Embedding → Similarity über den Scope → Top-k.
- Cross-Encoder: Paare (Anfrage, Payload-Text) → Inferenz → Scores. Der Scope stammt aus einem früheren Ergebnis.

### Materialisieren

- Wahr bei CPU-Nachfolger, Task-Ende oder nötiger Spiegelung in den Index.
- Falsch bei GPU-Nachfolger: Das Ergebnis bleibt im VRAM.

## Processor

### Struktur

- Besitzt die Task-Queue, drei Op-Queues (CPU, GPU, gemeinsam), den Worker-Parkplatz.
- Ruft den Planner zur Expansion auf.
- Eine Subengine bevorzugt erst die eigene Queue, dann die gemeinsame.

### Worker

- Anzahl für die ganze Engine: CPU-Kerne − 1. Das ist eine Obergrenze für Kontextwechsel, kein Pinning.
- Worker parken im Processor und wachen bei jeder Zustandsänderung auf.
- CPU: Der Worker führt synchron aus und kehrt mit dem Ergebnis zurück.
- GPU: Der Worker startet den Kernel und kehrt zurück. Nach dem Abschluss-Notify verarbeitet ein freier Worker das Ergebnis.
- Blockiert ein Worker (Bibliothek oder deren Thread-Pool), ist das natürliches Backpressure ohne Sonderbehandlung.

### Worker-Schleife (Prioritätsreihenfolge, nach jeder Operation neu geprüft)

1. GPU-Ergebnisse verarbeiten, Index zurückspiegeln.
2. GPU füttern: Index in den VRAM synchronisieren, bei freier Lane starten.
3. CPU füttern, ausführen, Ergebnis zurückgeben (auch Indizes).
4. Neue Tasks expandieren.

### GPU-Abschluss

- Der Stream-Callback legt nur einen Abschlusseintrag ab und löst Notify aus. Im Callback gibt es keine CUDA-Aufrufe.

## Queue

### Struktur

- Genau eine einfach verkettete Liste, keine getrennten Listen je Priorität oder Ressource.
- Nur Anhängen (CAS auf `next` des letzten Knotens) und Entlinken (CAS).
- Altersreihenfolge. Keine Version, kein Snapshot, keine Sperre.
- Die Queue kennt die Task-Parameter nicht.

### Knoten

- Unveränderliche Parameter (Filter vor der Übernahme).
- Geteiltes Zustandsobjekt des Tasks, zugleich Handle des Aufrufers: atomarer Zustand, einmal setzbares Ergebnis, Notify.
- Geschütztes, optionales Payload-Fach, das bei der Übernahme geleert wird.
- Atomar tauschbarer `next`-Verweis.

### Zustandsübergänge

- **Übernahme:** CAS eingereiht → übernommen. Einzige Stelle, an der Abbruch zählt. Scheitert bei „abgebrochen“.
- **Fertigstellung:** CAS übernommen → erledigt, Ergebnis setzen, Notify. Bei „abgebrochen“ wird das Ergebnis verworfen.
- **Abbruch:** CAS eingereiht → abgebrochen, dann Notify. Nach der Übernahme wirkungslos.

## Pull-Ausführung der Subengines

### Schleife und Iteration

- Die Iteration läuft in Altersreihenfolge Knoten für Knoten:
  - Sind alle Ressourcen ausgelastet, endet sie.
  - Lehnt der Filter ab, wird übersprungen. Prioritätspräferenz entsteht über Filter und Reihenfolge, also aus Metadaten.
  - Die Ressource wird über die Anforderung der Operation bestimmt.
  - Nicht initialisiert: Lazy-Init anstoßen (CAS → „lädt“). Der Task bleibt in der Queue.
  - Bereit, freie Kapazität und Übernahme gelungen: ausführen.
  - Sonst (lädt, belegt, Backoff): überspringen.
- Am Ende jeder Iteration werden ungenutzte Ressourcen verdrängt.

### Lanes, Batches, Ressourcen

- Lanes ziehen Operationen. Die CPU-Lane ist ein Processor-Thread, der sich selbst bedient.
- Batching: Ab der Ausgangsoperation geht die Ressource vorwärts durch die Liste, übernimmt alles, was der Filter akzeptiert und in den Batch passt, und startet dann.
- Packen, Längen-Bucketing und Streams sind reine Ressourcenlogik.
- Ein Ergebnis löst das Notify der Subengine aus.
- Ressourcenzustände: nicht initialisiert, lädt, bereit, Backoff nach Fehler.

### Notify-Topologie

- Anhängen an eine Queue → Notify an jede Subengine.
- Ergebnis, abgeschlossene Initialisierung, Verdrängungstimer → eigenes Notify der Subengine.
- Iteration mit Fortschritt → eigenes Notify (die Schleife weckt sich selbst).

### Regeln

- Verdrängen nur ohne laufende Operation und nach abgelaufener TTL (im VRAM deutlich länger).

## Subengines

### Gemeinsam

- Jede Subengine liefert eine Fähigkeitenmenge und registriert Ressourcen und Lanes in den eigenen und gemeinsamen Queues.
- Sie kalibriert ihre Hardware per Benchmark und leitet daraus Präzisionsprofile ab.
- Sie implementiert ihre Rechenpfade hardwareoptimal und entscheidet selbst.

### Invarianten

- In öffentlichen Signaturen kein Tensor und kein Rohzeiger, nur Region und Layout.
- GPU-Arbeit läuft nur über einen Ausführungskontext, nie auf dem Default-Stream.
- Kernel nur über das Kernel-Register. Bibliothekskernel sind dort nur eine weitere Implementierung.
- Planung und Zuteilung kennen weder die NN-Bibliothek noch CUDA-Graphs.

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

## Geräte, Lanes, Speicher

### Geräte und Kontexte

- Gerätehandle: Ordinal bzw. CPU.
- GPU: ein Prozess, ein Primärkontext, mehrere Streams.
- Lane (Ausführungskontext): Stream, Priorität, Events, eigener Parameterblock, Workspace.
- Übergaben zwischen Lanes nur über die Queue.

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

## Index, Manager, Synchronisation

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

### Drei Schichten

- **Index:** Einträge, Vektoren, eigene Traversalstruktur.
- **Manager:** Zuordnung Eintrag → Segment/Slot, Residenz, Update-Queue. Zuständig für Upload, Verdrängen, Update und die Rückabbildung Adresse → Eintrag.
- **Kernel:** nur Segmente, Adressen und Offsets. Keine Eintragsidentität, keine Traversierung.
- Der Manager gehört zur Subengine, nicht zur Fassade oder zum Index. Er wird mit Subengine und lazy aktiviertem Index konstruiert.
- Der CPU-Manager liest den Index direkt (der RAM ist die Primärinstanz) und hat fast nichts zu tun.
  - Ausnahmen: Residenz bei mmap-Indizes, die größer als der RAM sind, und Entladen nach Leerlauf.
  - Dafür gibt es Prefetch mit Hinweis an das Betriebssystem.

### Kernel-Schnittstelle und Layouts

- Der Kernel liefert nur Adresse/Offset und Score. Die Form ist ein Implementierungsdetail. Während der Berechnung gibt es keine Kommunikation.
- Festes Layout (Stride): Eintragsgrenzen per Arithmetik.
- Variables Layout: Offset-Tabelle aus Präfixsummen, vom Manager gebaut.
- Der Kernel traversiert nie. MaxSim aggregiert je Eintrag über Stride oder Tabelle, ohne Identität.
- Eine Kandidatenmenge ist ein variables Layout, egal ob die Tabelle auf kompakte Kopien oder bestehende Segmente zeigt.
- Rückabbildung durch den Manager: bei festem Layout per Arithmetik, bei variablem per Binärsuche oder Intervall-Map auf Arena-Offsets.

### Segmente und Slots

- Segmentsicht: Basis (Region), Slot-Anzahl, Stride, Datentyp, Generation.
- Slot fester Größe: max. Tokens × Dimension × Datentypgröße. Bei variabler Länge gibt es Slot-Klassen je Segment (z. B. 32/64/128), damit der Kernel ohne Lookup auskommt.
- Je Slot: gültige Tokenzahl und Gültigkeitsbit (gelöscht, unbefüllt). Padding wird mit −∞ maskiert, nicht mit 0.
- Segment-Basisadressen gehen als kleine Tabelle über Segmente (nicht Einträge) an den Kernel.
- Schreiben: Der Manager vergibt den Slot vorab, der Encoder schreibt direkt hinein, das Gültigkeitsbit wird erst nach dem Event gesetzt.
- Insert/Update: neuer Slot, danach das Bit des alten löschen.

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

### Indexaufbau durch Kernel

- Der Manager vergibt vorab einen Arena-Bereich. Der Kernel schreibt per Cursor hinein und allokiert nie.
- Am Batch-Ende meldet der Kernel die belegten Bereiche. Reicht der Platz nicht, liefert er ein Teilergebnis und erhält den nächsten Bereich.
- Im nächsten Kommunikationsslot: Zuordnung und Commit am Index.
- Embedding-Ringe liefern Segmente, MaxSim-Ringe Treffer. Indexieren während der Suche geht, weil Schritt 1 vor Schritt 2 liegt.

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

## Encoder, Kernel, Scoring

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

### Kernel

- Register: (Name, Datentyp, Architektur) → geladene Funktion. Quellen:
  - JIT für die Zielarchitektur
  - vorkompilierter Binär-Fallback bei zu altem Treiber
  - Bibliothekskernel
- Zur Übersetzungszeit fest: Datentyp, Dimension, Kachelgröße (Varianten als eigene Funktionen).
- Dynamisch über den Parameterblock: Slot-Indizes, Zähler, Segmenttabelle, Anfragelänge, Kopf und Ende.

### MaxSim und Top-k

- Die Op erhält einen Slot-Bereich (Segment, von, bis) und einen Anfrage-Batch und liefert Scores je Slot.
- Phase 1: Kachelkette aus Bibliotheksoperationen (MatMul, Maske, Max, laufendes Max über Token-Kacheln, Summe über Anfragetokens). Die Zwischenmatrix ist durch die Kachelgröße begrenzt.
- Später ein fusionierter Kernel ohne Zwischenmatrix im VRAM, hinter derselben Op.
- CPU: Schleife je Slot mit laufendem Max je Anfragetoken, SIMD, keine Matrix über Slots.
- Die Dokumentseite ist maskiert, die Maskentokens der Anfrage zählen mit.
- Top-k wird je Abschnitt lokal reduziert, das Zusammenführen läuft auf der CPU.

### Arbeitsabschnitte und Anfrage-Batching

- Ein Abschnitt ist die Planungseinheit mit Zeitbudget. Seine Größe richtet sich adaptiv nach dem gemessenen Durchsatz.
- Unterbrechung nur an Abschnittsgrenzen. Anfragen überholen Indexier-Abschnitte.
- Eine Kachel wird gegen alle wartenden Anfragen bewertet, um die Lesekosten zu amortisieren.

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
- Rechenpfade werden nur über den Abgleich gewählt. Es gibt keine stille Ersetzung durch andere Rechenpfade und keine Laufzeitprüfung je Batch, denn ein Batch ändert weder Kernel noch Index noch Gewichte.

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
