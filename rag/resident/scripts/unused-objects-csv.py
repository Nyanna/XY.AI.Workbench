#!/usr/bin/env python3
"""Export unused-code diagnostics from the resident release build as CSV."""

import argparse
import csv
import json
from pathlib import Path
import subprocess
import sys


SCRIPT_DIR = Path(__file__).resolve().parent
PROJECT_DIR = SCRIPT_DIR.parent
BUILD = ["cargo", "build", "--release", "--bin", "resident", "--message-format=json"]


def diagnostic_rows(diagnostic):
    lint = (diagnostic.get("code") or {}).get("code", "")
    if lint != "dead_code" and not lint.startswith(("dead_code_", "unused_")):
        return

    message = diagnostic["message"]
    spans = [span for span in diagnostic.get("spans", ()) if span["is_primary"]]
    for span in spans or [{}]:
        excerpt = "\n".join(
            line["text"][line["highlight_start"] - 1 : line["highlight_end"] - 1]
            for line in span.get("text", ())
        ).strip()
        yield (
            span.get("file_name", ""),
            span.get("line_start", 0),
            span.get("column_start", 0),
            excerpt or message,
            lint,
            message,
        )


def main():
    parser = argparse.ArgumentParser(
        description="Exportiert ungenutzten Code aus cargo build --release --bin resident."
    )
    parser.add_argument(
        "-o", "--output", type=Path, default=SCRIPT_DIR / "unused-objects.csv",
        help="CSV-Pfad (Standard: unused-objects.csv neben diesem Skript)",
    )
    args = parser.parse_args()

    rows = set()
    try:
        with subprocess.Popen(
            BUILD, cwd=PROJECT_DIR, stdout=subprocess.PIPE, encoding="utf-8"
        ) as cargo:
            for line in cargo.stdout:
                try:
                    event = json.loads(line)
                except json.JSONDecodeError:
                    sys.stderr.write(line)
                    continue
                if not isinstance(event, dict) or event.get("reason") != "compiler-message":
                    continue
                diagnostic = event["message"]
                if diagnostic["level"] in {"error", "failure-note"}:
                    sys.stderr.write(diagnostic.get("rendered") or diagnostic["message"] + "\n")
                rows.update(diagnostic_rows(diagnostic))
            status = cargo.wait()

        with args.output.open("w", encoding="utf-8", newline="") as output:
            writer = csv.writer(output)
            writer.writerow(["Datei", "Zeile", "Spalte", "Objekt", "Lint", "Meldung"])
            writer.writerows(
                (file, line or "", column or "", obj, lint, message)
                for file, line, column, obj, lint, message in sorted(rows)
            )
    except OSError as error:
        print(f"CSV-Export fehlgeschlagen: {error}", file=sys.stderr)
        return 1

    if status:
        print(f"Cargo-Build fehlgeschlagen (Status {status}); CSV ggf. unvollständig.", file=sys.stderr)
    print(f"{len(rows)} Einträge in {args.output}")
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    sys.exit(main())
