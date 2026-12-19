
Projektverzeichnis: `/home/user/xyan/xy.ai.workbench/rag/base`
Hygiene/Arch Tests: `./tests`
Ausgabeverzeichnis ist `./.bin`, nicht `target`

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
- "buildRelease": Erstellt das Release Binary.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
