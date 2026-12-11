
Projektverzeichnis: `/home/user/xyan/xy.ai.workbench/ast-engines/rust-check`
Eigene zusätzliche Hygiene/Arch Tests: `./tests`
Ausgabeverzeichnis ist `./.bin`, nicht `target`
Weiterführend: `/home/user/xyan/xy.ai.workbench/ast-engines/rust-check/README.md`

Regeln:
- Projektsprache ist Englisch.
- Kommentare minimal halten; keine Referenzen auf Planelemente und Plannummern in Kommentaren.
- Tests dürfen Contracts nicht über Loging verifizieren
- Keine const assertions und static_assertions. Diese gehören in Methoden in die Tests
- Direkte Use Pfade keine unnötigen Alias Ketten; Alias Importe vermeiden 
- Non-leaf modules sollen nur Moduldeklarationen und Re-Exports enthalten, keine Implementierungen
- Die Tests eines Moduls liegen in `<ebene>/test/<name>.rs`. Am Ende der Quelldatei steht:
```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

Vordefinierte Tool Kommandos ("run_command")
- "runTests": Führt einen Cargo Testlauf durch.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
