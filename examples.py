#!/usr/bin/env python3

import json
import sys
from pathlib import Path
import subprocess

metadata_process = subprocess.run(
    ["cargo", "metadata", "--format-version", "1", "-q"],  # noqa: S607
    capture_output=True,
    check=True,
)

metadata = json.loads(metadata_process.stdout)
# egglog-experimental may depend on another version of egglog.
resolve = metadata["resolve"]
root = next(node for node in resolve["nodes"] if node["id"] == resolve["root"])
root_paths = [
    Path(package["manifest_path"]).parent / "tests" / "web-demo"
    for package in metadata["packages"]
    if package["id"] in root["dependencies"]
    and package["name"] in ["egglog", "egglog-experimental"]
]
root_paths.append(Path(__file__).parent / "tutorial-upstream")
result = {}
sources = {}
for directory in root_paths:
    for path in sorted(directory.rglob("*.egg")):
        name = path.stem
        if name in sources:
            sys.exit(f"Duplicate example {name!r}: {sources[name]} and {path}")
        sources[name] = path
        result[name] = {
            "program": path.read_text(encoding="utf-8"),
            "proofs": "proofs" in path.parent.relative_to(directory).parts,
        }
json.dump(result, sys.stdout, indent=2)
