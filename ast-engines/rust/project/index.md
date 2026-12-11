
Projektverzeichnis: `/home/user/xyan/xy.ai.workbench/ast-engines/rust`
Eigene zusätzliche Hygiene/Arch Tests: `./tests`
Ausgabeverzeichnis ist `./.bin`, nicht `target`
Generierter Server Stub: `/home/user/xyan/xy.ai.workbench/ast-engines/rust/src/generated` (nicht editieren)

Regeln:
- Projektsprache ist Englisch.
- Kommentare minimal halten; keine Referenzen auf Planelemente und Plannummern in Kommentaren.
- Die Tests eines Moduls liegen in `<ebene>/test/<name>.rs`. Am Ende der Quelldatei steht:
```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

Vordefinierte Tool Kommandos ("run_command")
- "runTests": Führt einen Cargo Testlauf durch.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
