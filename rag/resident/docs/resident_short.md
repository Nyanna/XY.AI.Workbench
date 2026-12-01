# Resident Engine

## Was
Resident ist eine dauerhaft laufende Engine für **Embedding** und **Similarity** gegen Indizes. Eine RAG-App startet sie. Nutzbar ist sie als Server, Library, Dienst oder über die CLI. Zwei Subengines (**CPU**, **GPU**) holen sich ihre Arbeit selbst aus Queues. Nach der Initialisierung belegt die Engine keine Ressourcen. Modelle, Kernel und Indizes werden lazy geladen und nach einer Frist wieder entladen.

Zielumgebung: GTX 1660 SUPER (SM 7.5), CUDA 13.3, Kernel per JIT. Erstes Modell: multilingual-e5-small (safetensors).

## Komponenten
- **Engine:** Fassade. Konfigurieren, initialisieren, Tasks einreihen.
- **Processor:** Worker (CPU-Kerne − 1), Task-Queue und drei Op-Queues (CPU, GPU, gemeinsam).
- **Planner:** ordnet Operationen den Queues zu.
  - **Expander:** zerlegt einen Task in eine Operationskette.
- **Subengine (CPU/GPU):** Gerät, Lanes, Speicher-Arenen, Kernel-Register, Index-Manager.
- **Gemeinsame Ressourcen:** Modellbeschreibung, Tokenizer, Normalizer, Gewichte.
- **Task:** Embedding oder Similarity. Wird zu Operationen expandiert.

## Ablauf
1. Ein Task wird eingereiht.
2. Der Expander bildet die Op-Kette, z. B. Tokenisierung → Encoder → Pooling + L2 → Similarity → Top-k.
3. Der Planner reiht die Ops ein und aktiviert die Subengines.
4. Freie Lanes ziehen passende Ops, laden benötigte Ressourcen lazy, bilden Batches und führen sie aus.
5. Das Ergebnis ist per Notify abholbar.

## Kernkonzepte
- **Queue:** eine lock-free verkettete Liste in Altersreihenfolge. Zustände: eingereiht → übernommen → erledigt bzw. abgebrochen.
- **Lane:** Ausführungskontext, der Ops zieht (auf der GPU mit Stream, Events und Workspace).
- **Region/Layout:** Speicherhandle (Arena, Offset, Länge, Generation) und dessen Form.
- **Index:** Einträge mit ID, Stempel und Payload, als Parquet gespeichert. Die RAM-Instanz ist primär, der VRAM hält nur einen Spiegel.
- **Manager:** Teil der Subengine. Bildet Einträge auf Segmente und Slots ab, verwaltet die Residenz und wendet Updates in Lücken zwischen Kernel-Batches an.
- **Kernel:** kennt nur Segmente und Offsets und liefert Adresse plus Score.
- **Stempel:** Versionsmarke eines Eintrags. Über Stempelvergleich synchronisieren sich Index und Spiegel.
- **Präzision:** Der Task gibt einen Wunsch zwischen 0 (schnell) und 1 (präzise) an. Jede Subengine wählt dazu das nächstliegende ihrer Profile. Die Profile stammen aus einer einmaligen Kalibrierung je Maschine (Pareto-Front aus Laufzeit und Abweichung).

## Perspektivisch
Inferenz, mehrere Modelle gleichzeitig, fusionierter MaxSim-Kernel, persistenter Kernelmodus, zusätzliche Zugriffsmethoden (Zentroid, Präfix, Teilbaum, Bereich).