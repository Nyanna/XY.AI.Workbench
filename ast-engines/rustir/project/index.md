
Projekt: `/home/user/xyan/xy.ai.workbench/ast-engines/rustir`
Hygiene/Arch Tests: `/home/user/xyan/xy.ai.workbench/ast-engines/rustir/tests`

Regeln:
- Projektdokumente und Code-Kommentare ausschließlich in Englisch.
- Kommentare minimal halten; keine Referenzen auf Planelemente und Plannummern oder konkrete Anforderungen in Kommentaren.
- Die Tests eines Moduls liegen in `<ebene>/test/<name>.rs`. Am Ende der Quelldatei steht:
```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

Vordefinierte Tool Kommandos ("run_command")
- "runTests": Führt einen Cargo Testlauf durch.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
- "renderResident": Führt das Rendering durch den IR durch

[include](`/home/user/xyan/xy.ai.workbench/ast-engines/rustir/README.md`)