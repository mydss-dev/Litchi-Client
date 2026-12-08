#!/usr/bin/env python3
"""Report Dart files under lib/ that nothing reaches from the entry point.

Why this exists: the repo carried two generations of theme and service code, and
"unused" was being argued by grep-ing filenames — which misses cascade deaths and
produces false positives on same-named files. Import-graph reachability answers
it mechanically.

Usage:
  python tool/check_reachability.py            # list unreachable files
  python tool/check_reachability.py --edges    # also print cross-directory edges
  python tool/check_reachability.py --strict   # exit 1 when anything is unreachable

Exit codes: 0 = clean (or default listing mode), 1 = --strict found dead code,
2 = could not locate lib/main.dart.
"""

from __future__ import annotations

import collections
import pathlib
import re
import sys

PKG = "litchi_client"
IMPORT_RE = re.compile(r"""^\s*(?:import|export)\s+['"]([^'"]+)['"]""", re.M)
ROOT = pathlib.Path(__file__).resolve().parent.parent
LIB = ROOT / "lib"


def resolve(spec: str, from_file: pathlib.Path) -> pathlib.Path | None:
    if spec.startswith(f"package:{PKG}/"):
        target = LIB / spec[len(f"package:{PKG}/") :]
    elif spec.startswith(("dart:", "package:")):
        return None
    else:
        target = (from_file.parent / spec).resolve()
    if target.suffix != ".dart":
        target = target.with_suffix(".dart")
    return target if target.exists() else None


def main(argv: list[str]) -> int:
    entry = LIB / "main.dart"
    if not entry.exists():
        print(f"error: {entry} not found; run from the repository root", file=sys.stderr)
        return 2

    files = sorted(LIB.rglob("*.dart"))
    graph = {f: set() for f in files}
    for f in files:
        text = f.read_text(encoding="utf-8", errors="ignore")
        for spec in IMPORT_RE.findall(text):
            target = resolve(spec, f)
            if target is not None:
                graph[f].add(target)

    reachable: set[pathlib.Path] = set()
    queue = collections.deque([entry])
    while queue:
        cur = queue.popleft()
        if cur in reachable:
            continue
        reachable.add(cur)
        queue.extend(graph.get(cur, ()))

    dead = [f for f in files if f not in reachable]
    dead.sort(key=lambda p: -len(p.read_text(encoding="utf-8", errors="ignore").splitlines()))

    total = sum(len(f.read_text(encoding="utf-8", errors="ignore").splitlines()) for f in dead)
    print(f"files={len(files)} reachable={len(reachable)} unreachable={len(dead)}")
    for f in dead:
        n = len(f.read_text(encoding="utf-8", errors="ignore").splitlines())
        print(f"{n:5d}  lib/{f.relative_to(LIB).as_posix()}")
    print(f"total unreachable lines: {total}")

    if "--edges" in argv:
        edges: collections.Counter[tuple[str, str]] = collections.Counter()
        for src, dsts in graph.items():
            a = src.relative_to(LIB).as_posix().split("/")[0]
            for d in dsts:
                b = d.relative_to(LIB).as_posix().split("/")[0]
                if a != b:
                    edges[(a, b)] += 1
        print("--- cross-directory imports ---")
        for (a, b), n in sorted(edges.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"{a:10s} -> {b:10s} {n}")

    return 1 if ("--strict" in argv and dead) else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
