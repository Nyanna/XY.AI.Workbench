Die folgenden **sechs Umsetzungsprompts** sind für eine sequenzielle Ausführung gedacht. Ich teile sie in drei Ausgabeblöcke:

1. **Schnittstellen und Einzeldatei-Indizierung**
2. **Index-View und RAG-Layer**
3. **Anbindung und Gesamtvalidierung**

Der gemeinsame Kontextblock gehört **vor jeden Prompt**, damit die Schritte auch in getrennten Agentensitzungen funktionieren. Zusätzlich sollte jeweils der Abschlussbericht des vorangegangenen Schritts übergeben werden.

# Gemeinsamer Kontext für alle Umsetzungsschritte

Arbeite an der Integration der Resident Engine als Retrieval-Layer in RAG.

Repositories:
- RAG: /home/user/xyan/xy.ai.workbench/rag/base
- Resident: /home/user/xyan/xy.ai.workbench/rag/resident

Weitere Informationen:
- Resident README: /home/user/xyan/xy.ai.workbench/rag/resident/README.md
- Modell: /home/user/xyan/xy.ai.workbench/rag/resident/model/multilingual-e5-small
- Hygiene-/Architekturtests liegen jeweils unter ./tests.
- Build-Ausgaben gehören nach ./.bin, nicht nach target.

Umgebung:
- CUDA: /usr/local/cuda-13.3
- nvcc: /usr/local/cuda-13.3/bin/nvcc
- NVIDIA GeForce GTX 1660 SUPER
- Compute capability und Zielarchitektur: sm_75
- Treiber: 610.57.04

Projektregeln:
- Quellcode, Bezeichner, Kommentare und Projektdokumentation auf Englisch.
- Kommentare minimal halten.
- Keine Referenzen auf Planphasen oder Plannummern in Kommentaren.
- Modultests liegen unter <ebene>/test/<name>.rs.
- Am Ende der jeweiligen Quelldatei:
  #[cfg(test)]
  #[path = "test/<name>.rs"]
  mod tests;
- Bestehende Architektur- und Hygieneregeln beider Projekte beachten.
- Keine fachfremden Refactorings.
- Vorhandene Änderungen anderer Autoren nicht überschreiben.

Verfügbare vordefinierte Kommandos, sofern die Umgebung sie anbietet:
- read.Cargo.toml
- runTests
Verwende jeweils das richtige Projekt als Arbeitsverzeichnis.
Führe nur tatsächlich verfügbare Kommandos aus und berichte Einschränkungen.

Verbindliches Zielmodell:

1. RAG kennt Suchwurzeln und Dateikorpus.
2. RAG baut für die Query den relevanten Dateibaum auf.
3. Dateibezogene Query-Filter können bereits auf diesen Baum angewendet werden.
4. Änderungserkennung, Spiegelverwaltung, Fehler- und Bereinigungsverhalten
   werden aus der bestehenden Trigram-Implementierung wiederverwendet.
5. Die Spiegelstruktur enthält einen Parquet-Index pro indizierter Quelldatei.
6. RAG entscheidet, welche Datei neu indiziert werden muss.
7. RAG erzeugt dafür einen expliziten Einzeldatei-Auftrag.
8. Resident übernimmt Chunking und Embedding und liefert das Indexergebnis.
9. RAG übernimmt dessen Persistierung und den Lebenszyklus des Artefakts.
10. Resident entdeckt keine Quelldateien und verwaltet nicht den
    persistenten Corpus-Indexbestand.
11. Resident benötigt für diesen Vertrag keine zusätzliche Quellenrevision
    und keine eigene Änderungserkennung.
12. RAG stellt die ausgewählten Dateiindizes zu einer anfragebezogenen
    Index-View zusammen.
13. Der Wrapper darf in der Resident-Bibliothek implementiert werden.
14. Der bestehende Index-Trait ist die Grundlage; er wird nicht durch
    eine neue Read-only-Architektur ersetzt.
15. Der Wrapper delegiert auch Schreiboperationen und bildet Stamps ab.
16. Die feste Reihenfolge der Subindizes einer View liefert ihre numerischen
    ID-Prefixes. Eine dauerhafte, anfrageübergreifende Prefixidentität
    wird nicht benötigt.
17. Die View ist eine Metaiteration über den bestehenden linearen Suchpfad.
    Kein zusätzliches Sharding, keine Teilqueries mit lokalem Top-k
    und anschließendem Shard-Merge.
18. Die Zusammensetzung der View bleibt während einer Anfrage fest.
    Eine Snapshot-Garantie für die referenzierten Dateien wird nicht verlangt.
    Atomarer Austausch persistierter Indexdateien ist zulässig.
19. Anfänglich blockierende Indizierung ist akzeptiert.
    Keine verpflichtende Hintergrundqueue, kein neues Änderungsjournal,
    keine zusätzliche Revisions- oder Snapshot-Architektur einführen.

Normalisierung und Quellenreferenzen:

- Verwende dieselbe Textnormalisierung wie der Trigram-Layer.
- Verwende dafür Residents vorhandenen Erweiterungspunkt.
- Diese zusätzliche Normalisierung gilt für Dokumente UND Queries.
- Die normale modellabhängige Verarbeitung bleibt erhalten.
- Chunking bleibt Verantwortung von Resident.
- Die Modellpräfixe dürfen nicht versehentlich als Corpus-Text durch
  die zusätzliche Normalisierung verändert werden.
- Retrieval liefert relevante Zeilen beziehungsweise Zeilenbereiche
  der Originaldateien.
- Ein Offsetmapping innerhalb einzelner Zeilen ist nicht erforderlich.
- Bytepositionen normalisierter Texte dürfen nicht als Bytepositionen
  der Originaldateien ausgegeben werden.
- Ergebnistext wird aus den Originaldateien gelesen.

Bekannte Einstiegspunkte; vor Änderungen am aktuellen Stand verifizieren:

RAG:
- src/core/layer.rs
- src/core/engine.rs
- src/core/persistence.rs
- src/core/result.rs
- src/layers/dir_cache.rs
- src/layers/trigram/layer.rs
- src/layers/trigram/index.rs
- src/layers/trigram/normalize.rs
- src/layers/merge_layer.rs
- src/bin/xyrag.rs

Resident:
- src/lib.rs
- src/c/text_normalizer.rs
- src/d/text_preprocessor.rs
- src/d/model_setup.rs
- src/d/index.rs
- src/b/index_header.rs
- src/b/index_spec.rs
- src/a/entry_id.rs
- src/a/stamp.rs
- src/r/impl_resident_index_tree/
- src/r/impl_resident_search/
- src/h/impl_index_store_save/
- src/i/impl_index_for_entry_store/

Hinweise:
- Resident besitzt lokale Cargo-Patches. Diese müssen beim tatsächlichen
  Build-Root berücksichtigt werden; sie werden nicht automatisch als
  Dependency-Konfiguration übernommen.
- Die Resident-Quellstruktur ist sehr umfangreich. Suche gezielt nach
  Einstiegspunkten und ihren direkten Abhängigkeiten, nicht durch
  vollständiges Einlesen des gesamten Repositories.

Abschlussformat jedes Schritts:
1. Implementierte Änderungen beziehungsweise Analyseergebnis.
2. Verbleibende konkrete Probleme.
