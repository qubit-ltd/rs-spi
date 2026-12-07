#!/usr/bin/env bash
set -euo pipefail

project_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
cd "$project_root"
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/check-documentation.py
