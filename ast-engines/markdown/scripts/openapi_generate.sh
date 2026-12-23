#!/bin/bash

export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH=../../codegen/src

clear && python3 -m "xy.cgen" \
--schema "js-scripting/consoleapi.yaml" \
--out "./src" \
--base-package "xy.ai.mcpc.jsscript.openapi" \
--language typescript