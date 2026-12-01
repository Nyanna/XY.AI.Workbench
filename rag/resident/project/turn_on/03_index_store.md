# 03 – Index-Store: Eintragsmetadaten und Persistenz

**Ziel:** Ein persistenter Index pro Name, der Vektor **und** Fundstellen-Metadaten (Pfad, Bereiche, Chunk) trägt,
zwischen Läufen gespeichert und wieder geladen wird, und den die Engine via `.index(id, index)` erhält.

**Voraussetzungen:** keine (parallel zu 01/02).

**Kontext:** `d/index.rs` (Vertrag, `meta` in `PayloadRef`/`PayloadIndex`), `e/entry_store.rs`,
`i/impl_index_for_entry_store/`, `g/impl_lazy_index_for_file_lazy_index/a/impl_file_lazy_index_build/` (Bau von
`EntryStore` + `LazyIndexFile`), `g/impl_store_source_new.rs`, `h/impl_snapshot_source_for_store_source/`,
`g/impl_index_saver_new.rs`, `g/impl_index_saver_save/`, `c/save_config.rs`, `b/index_header.rs`,
`d/impl_index_header_from_descriptor/`, `a/open_options.rs`, `d/reference_index.rs` (In-Memory-Referenz),
`l/impl_cpu_context_score/` (`append_f16_row`: Vektorkodierung je dtype).

---

## Stufe 3a – Metadaten-Codec

```text
Implementiere `ChunkMeta { path: String /* relativ zur Wurzel, '/'-getrennt */, root: String,
byte_start: u64, byte_end: u64, line_start: u32, line_end: u32, chunk: u32, file_len: u64, mtime_secs: i64 }`
mit `encode(&self) -> Vec<u8>` und `decode(&[u8]) -> Result<ChunkMeta, MetaError>`.
Format: Versionsbyte (1) + Little-Endian-Felder + längenpräfixierte UTF-8-Strings. Keine neuen Crates.
Tests: Round-Trip (proptest), falsche Version, abgeschnittene Eingabe, ungültiges UTF-8.
```

## Stufe 3b – Entry-ID-Schema

```text
Implementiere `entry_id_for(index: &str, rel_path: &str, chunk: u32) -> EntryId` als FNV-1a-64 (lokal
implementiert, dokumentiert stabil). Kollisionsschutz: beim Schreiben (07) wird ein vorhandener Eintrag gelesen;
weicht dessen `ChunkMeta.path/chunk` ab, ist das ein ResidentError::Index (kein stilles Überschreiben).
Tests: Determinismus, bekannte Testvektoren, unterschiedliche Eingaben → unterschiedliche IDs.
```

## Stufe 3c – Index öffnen/anlegen

```text
Implementiere `IndexStore::open(dir: &Path, name: &str, descriptor: &ModelDescriptor) -> Result<IndexStore, …>`:
- Datei: <dir>/<name>.parquet. Header über IndexHeader::from_descriptor(descriptor).
- Existiert die Datei: LazyIndexFile (OpenOptions::default()) → EntryStore::new(header, Some(file), checksum).
  Header der Datei gegen den Descriptor prüfen (Modell, Dimension, dtype, Präfixe); Abweichung → Fehler.
- Sonst: EntryStore::new(header, None, checksum).
- `IndexStore { id: IndexId, store: Arc<EntryStore>, saver: IndexSaver }`, saver mit
  SaveConfig { path, header, row_group_rows } und StoreSource::new(store.clone()).
- `index(&self) -> Arc<dyn Index>` für EngineBuilder::index; `save(&self) -> Result<SaveOutcome, …>`.
Verwende die vorhandenen Bauwege (siehe impl_file_lazy_index_build) statt eigener Parquet-Logik; welcher
ChecksumProvider produktiv vorgesehen ist, im Code ermitteln.

Tests (Temp-Verzeichnis unter std::env::temp_dir(), eindeutiger Name, Aufräumen): leer anlegen → write mit meta →
save → neu öffnen → read liefert identischen Vektor und meta; Header-Mismatch wird erkannt; save ohne Änderung
liefert "nichts zu tun".
```

## Stufe 3d – Vektorkodierung

```text
Lege `encode_vector(dtype, &[f32]) -> Vec<u8>` und `decode_vector(dtype, &[u8]) -> Vec<f32>` fest bzw. verwende
vorhandene Funktionen (append_f16_row u. a.). Der IndexWrite-Executor (04/05) und die Query-Abbildung (08) nutzen
ausschließlich diese Funktionen. Tests: F32/F16 Round-Trip mit Toleranz.
```

**Abnahme:** Persistenz-Round-Trip-Test grün; keine Änderung an `Index`-Vertrag oder Parquet-Format.

## Nicht-Ziele

Kompaktierung, mehrere Dateien pro Index, Centroid-/Prefix-Zugriff.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)