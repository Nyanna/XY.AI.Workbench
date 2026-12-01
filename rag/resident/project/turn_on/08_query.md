# 08 – Query: Anfrage → Treffer mit Pfad und Textstelle

**Ziel:** `Resident::search(index, query, top_k)` liefert `SearchHit`s mit Pfad, Byte-/Zeilenbereich, Score und
Snippet.

**Voraussetzungen:** 03 (ChunkMeta, decode), 06 (embed/similarity), 07 (Index mit Daten).

**Wichtig (Befunde B2/B3):** Kein manuelles `query: `. Die Suche besteht aus zwei Tasks:
(1) `Embed { texts: [query], mode: Query, target: None }` → Vektor, (2) `Search { query: vector, index, top_k }`.

---

## Stufe 8a – Zweistufige Suche

```text
Implementiere ResidentCore::search_vector(query_text, index, top_k) -> Result<Vec<HitResult>, ResidentError>:
Embed (Query, ohne target) → genau ein Vektor der Länge descriptor.dimension → Search → Hits (sortiert absteigend
nach Score, max. top_k). Leere Query → ResidentError::Config; top_k = 0 → leere Liste ohne Task (der Expander
würde ZeroTopK melden). Unbekannter Index → ResidentError::Config.
Tests: Query-Vektor normiert; Treffer sortiert; top_k-Grenze.
```

## Stufe 8b – Abbildung auf Fundstellen

```text
Implementiere die Abbildung HitResult → SearchHit:
- Index::read(id).meta → ChunkMeta::decode; fehlender Eintrag (zwischenzeitlich gelöscht) → Treffer verwerfen
  und zählen, nicht abbrechen.
- path = root + rel_path; snippet: Bytes byte_range aus der Datei lesen, falls (len, mtime) unverändert, sonst
  stale = true und Snippet leer (Datei geändert seit Indizierung). HitResult.stale wird mit ODER verknüpft.
- Snippet auf eine Maximallänge (z. B. 400 Zeichen) an UTF-8-Grenze kürzen.
Tests: Treffer zeigt auf richtige Datei/Zeilen; geänderte Datei → stale; gelöschter Eintrag wird verworfen.
```

## Stufe 8c – Fassade

```text
Resident::search delegiert an 8a/8b. Dokumentiere am Typ SearchHit: Basis der Zeilennummern, Bedeutung von stale,
Scoring (Kosinus auf L2-normierten Vektoren).
```

**Abnahme:** Suche von außen nutzbar; kein manuelles Präfix im Code.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)