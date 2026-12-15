"""Analyze a single isolated stress-candidate run (all time columns in ms)."""
import csv
import sys
from collections import defaultdict
from pathlib import Path

root = Path(sys.argv[1])
events = defaultdict(dict)
with (root / "render.log").open(errors="replace") as log:
    for line in log:
        if line.startswith("perf "):
            _, stage, serial, us = line.split()
            events[int(serial)].setdefault(stage, int(us))

groups = defaultdict(list)
for line in (root / "input.log").read_text().splitlines():
    run, hz, elapsed, serial, ipc, changed = map(int, line.split())
    groups[run, hz, elapsed].append((events.pop(serial, {}), ipc, changed))


def pct(values, p=95):
    v = sorted(values)
    return round(v[min(len(v) - 1, len(v) * p // 100)] / 1000, 3) if v else None


results = []
for (run, hz, elapsed), rows in groups.items():
    times = [e["render"] for e, _, _ in rows if "render" in e]
    if len(times) < 2 or any("engine" not in e for e, _, _ in rows):
        raise ValueError(f"Incomplete trace: round {run}, {hz} Hz")
    gaps = [b - a for a, b in zip(times, times[1:])]
    result = dict(run=run, hz=hz, inputs=len(rows), changed=sum(c for _, _, c in rows),
                  frames=len(times), fps=round(len(times)*1e6/elapsed, 2),
                  coverage=round(100*len(times)/len(rows), 2),
                  gap50=pct(gaps, 50), gap95=pct(gaps), gap99=pct(gaps, 99),
                  over25=sum(g > 25000 for g in gaps), over50=sum(g > 50000 for g in gaps),
                  ipc95=pct([us for _, us, _ in rows]),
                  ipc99=pct([us for _, us, _ in rows], 99))
    for name, start, end in [
        ("engine", "input", "engine"), ("queue", "queue", "ui"),
        ("layout", "ui", "layout"), ("place", "place", "refresh"),
        ("wait", "refresh", "render"), ("broker_to_render", "input", "render")
    ]:
        samples = [e[end]-e[start] for e, _, _ in rows if start in e and end in e]
        result[name + "95"] = pct(samples)
        result[name + "99"] = pct(samples, 99)
    results.append(result)

if not results:
    raise ValueError("No samples")
with (root / "summary.csv").open("w", newline="") as out:
    writer = csv.DictWriter(out, fieldnames=results[0])
    writer.writeheader()
    writer.writerows(results)
    for row in results:
        print(row["run"], row["hz"], row["fps"], row["coverage"], row["gap95"], row["wait95"])
