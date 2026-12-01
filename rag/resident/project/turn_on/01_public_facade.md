# 01 – Öffentliche Fassade (Vertrag)

**Ziel:** Ein schmaler, öffentlicher Vertrag, den `./tests` und `examples/` nutzen. In dieser Komponente werden nur
Typen und Signaturen festgelegt; die Verdrahtung folgt in `06`–`08`.

**Voraussetzungen:** keine.

**Kontext:** `src/lib.rs` (nur `pub(crate) mod a…s`), `tests/api_hygiene.rs`, `tests/module_layout_hygiene.rs`,
`tests/dependency_direction.rs`, `tests/alias_chain_hygiene.rs`.

---

## Stufe 1a – Öffentliche Datentypen

```text
Lege in einer neuen Schicht `t` (src/t/, in lib.rs als `pub(crate) mod t;` deklariert) die öffentlichen
Datentypen der Fassade an. Jeder Typ in eigener Datei, Sichtbarkeit `pub`, keine Abhängigkeit auf crate-interne
Typen (nur std):

- ResidentConfig { model_dir: PathBuf, index_dir: PathBuf, devices: DeviceSelection,
                   chunking: ChunkingConfig, filter: TreeFilter, workers: Option<usize> }
- DeviceSelection { CpuOnly, GpuOnly, Dual }            // Dual = CPU + alle erkannten GPUs
- ChunkingConfig { max_tokens: usize, overlap_tokens: usize }   // Default: aus max_seq_len abgeleitet, s. 07
- TreeFilter { extensions: Vec<String>, max_file_bytes: u64, skip_dirs: Vec<String>, follow_symlinks: bool }
- IndexReport { files_seen, files_indexed, files_skipped, chunks, entries_written: usize, elapsed: Duration }
- SearchHit { path: PathBuf, byte_range: Range<u64>, line_range: Range<u32>, chunk: u32,
              score: f32, stale: bool, snippet: String }
- DeviceStats { ops: Vec<(DeviceClass, OpClass, u64)> }  // DeviceClass {Cpu, Gpu(u32)}, OpClass spiegelt OperationKind
- ResidentError (enum, Display + std::error::Error): Config, Io{path}, Model, Engine, Device, Index, Task, ShutDown

Defaults über `impl Default` bzw. `ResidentConfig::new(model_dir, index_dir)`. `TreeFilter::default()` schließt
`.git`, `target`, `.bin`, `node_modules` aus und erlaubt gängige Text-/Quellcode-Endungen.

Unit-Tests unter src/t/test/…: Defaults, Display von ResidentError.
```

**Abnahme:** Tests grün, `api_hygiene` grün, keine `pub(crate)`-Typen in öffentlichen Signaturen.

## Stufe 1b – Fassaden-Signatur und Re-Exports

```text
Lege den Fassadentyp `Resident` als `pub struct` an (Schicht gemäß README, voraussichtlich `v`). Signaturen:

    pub fn open(config: ResidentConfig) -> Result<Resident, ResidentError>
    pub fn index_tree(&self, index: &str, root: &Path) -> Result<IndexReport, ResidentError>
    pub fn search(&self, index: &str, query: &str, top_k: usize) -> Result<Vec<SearchHit>, ResidentError>
    pub fn save(&self, index: &str) -> Result<(), ResidentError>
    pub fn stats(&self) -> DeviceStats
    pub fn shutdown(self) -> Result<(), ResidentError>

In dieser Stufe liefern die Methoden `Err(ResidentError::Config("not wired"))`, damit der Vertrag kompiliert und
von außen testbar ist. `Resident: Send + Sync`.

lib.rs erhält ausschließlich `pub use crate::<layer>::<file>::<Type>;` je öffentlichem Typ (direkte Pfade, keine
Alias-Ketten). Keine Implementierung in lib.rs.

Lege tests/turn_on_api.rs an: prüft, dass alle Typen von außen erreichbar sind, `ResidentConfig::new` sinnvolle
Defaults hat und `Resident::open` mit nicht existierendem model_dir einen `ResidentError::Config`/`Model` liefert
(nach 06; bis dahin auf den "not wired"-Fehler prüfen und den Test in 06 anpassen).
```

**Abnahme:** `tests/turn_on_api.rs` grün; alle Hygiene-Tests grün; `#![allow(unused)]` in `lib.rs` bleibt
unverändert.

## Nicht-Ziele

- Server/CLI-Protokoll, asynchrone API, Streaming von Treffern.
- Konfiguration von Precision-Profilen nach außen (bleibt intern, Default `Precision::F32`/Kalibrierung).

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)