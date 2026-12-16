"""Every file in vectors/ through the installed extension: the same
cases the engine's own test runs. Standard library only."""

import json
import pathlib
import sys

import eight_bells

vectors = pathlib.Path(__file__).resolve().parents[3] / "vectors"
failed = []
count = 0
for path in sorted(vectors.glob("*.json")):
    case = json.loads(path.read_text(encoding="utf-8"))
    try:
        got = json.loads(eight_bells.judge(json.dumps(case["input"])))
    except ValueError as error:
        got = {"error": str(error)}
    count += 1
    if got != case["expected"]:
        failed.append(path.name)

if failed or count == 0:
    sys.exit(f"python: {len(failed)} of {count} vectors differ: {', '.join(failed)}")
print(f"python {eight_bells.__version__}: {count} vectors agree")
