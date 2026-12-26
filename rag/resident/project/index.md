
Modell (multilingual-e5-small): `/home/user/xyan/xy.ai.workbench/rag/resident/model/multilingual-e5-small`
Hygiene/Arch Tests: `/home/user/xyan/xy.ai.workbench/rag/resident/tests`
Ausgabeverzeichnis ist `/home/user/xyan/xy.ai.workbench/rag/resident/.bin`, nicht `target`
weiterführend: `/home/user/xyan/xy.ai.workbench/rag/resident/README.md`

Umgebung:
- nvcc: /usr/local/cuda-13.3/bin/nvcc (CUDA 13.3, V13.3.73)
- GPU: NVIDIA GeForce GTX 1660 SUPER, compute capability 7.5 (sm_75), Treiber 610.57.04
- Ziel-Architektur: sm_75
- Von nvcc unterstützte Architekturen: compute_75, 80, 86, 87, 88, 89, 90, 100, 103, 110, 120, 121

Regeln:
- Projektsprache ist Englisch.
- Kommentare minimal halten; keine Referenzen auf Planelemente und Plannummern in Kommentaren.
- Die Tests eines Moduls liegen in `<ebene>/test/<name>.rs`. Am Ende der Quelldatei steht:
```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

Vordefinierte Tool Kommandos ("run_command", `/home/user/xyan/xy.ai.workbench/rag/resident`)
- "runTests": Führt einen Cargo Testlauf durch.
- "read.Cargo.toml": Gibt den Inhalt der `Cargo.toml` wieder.
