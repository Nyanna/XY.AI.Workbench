#!/bin/bash
export PYTHONPATH=src
python -m xy.ai.mcpc.tools.ast.python.reformat_cli "$@"