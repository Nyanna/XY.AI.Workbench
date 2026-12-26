
Eigene zusätzliche Hygiene/Arch Tests: `/home/user/xyan/xy.ai.workbench/ast-engines/rust/tests`
Ausgabeverzeichnis ist `/home/user/xyan/xy.ai.workbench/ast-engines/rust/.bin`, nicht `target`
generierter Server Stub: `/home/user/xyan/xy.ai.workbench/ast-engines/rust/src/generated` (nicht editieren)

Regeln:
- Projektsprache ist Englisch.
- Kommentare minimal halten; keine Referenzen auf Planelemente und Plannummern in Kommentaren.
- Die Tests eines Moduls liegen in `<ebene>/test/<name>.rs`. Am Ende der Quelldatei steht:
```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

Vordefinierte Tool Kommandos ("run_command", `/home/user/xyan/xy.ai.workbench/ast-engines/rust`)
- "runTests": Führt einen Cargo Testlauf durch.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
