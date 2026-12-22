import csv, re, sys
from datetime import datetime, timedelta
from pathlib import Path
from statistics import mean

def stamp(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).astimezone()

def read(folder):
    log = (folder / "game.log").read_text(encoding="utf-8", errors="replace").splitlines()
    path = next(folder.glob("GPU-*.csv"), None)
    adl = list(csv.DictReader(path.open())) if path else []
    start = None
    run = 0
    for line in log:
        if "benchmark: the ride starts route=" in line:
            start = stamp(line.split()[0])
            run += 1
            rows = []
            camera = {}
        if start is None:
            continue
        if "benchmark: the route's clock stopped" in line or "benchmark: stopped" in line:
            start = None
            continue
        if "camera_off_most=" in line:
            camera = dict(re.findall(r'(camera_off_most|camera_put_in_frames|of_game_frames|longest_ms)=([\d.]+)',line))
        if "BENCH_RESULT mode=run " not in line:
            rows.append(line)
            continue
        end = stamp(line.split()[0])
        data = dict(re.findall(r'(\w+)=([\d.]+)',line))
        if not camera or not data.get("frames") or not data.get("seconds"):
            raise ValueError(line)
        begin = end - timedelta(seconds=float(data["seconds"]))
        assert start - timedelta(seconds=.1) <= begin < end
        text = "\n".join(s for s in rows if s[:4].isdigit() and "T" in s[:11] and begin <= stamp(s.split()[0]) <= end)
        samples = [r for r in adl if begin <= stamp(r["localTime"]) <= end]
        result = dict(tag=folder.name, run=run, start=begin.isoformat(), end=end.isoformat(), **data, **camera)
        for key, pat in {
            "local_MB":r"card's own memory in use (\d+)",
            "budget_MB":r"card's own memory in use \d+ of a budget of (\d+)",
            "shared_MB":r"shared with the card in use (\d+)",
            "host_copies_MB":r"in the PC's memory \d+:[^;\n]*?Cópias de memória (\d+)",
            "graphics_ms":r"per frame over \d+ frames: graphics queue ([\d.]+) ms",
            "prepare_ms":r"ms/frame \(([\d.]+) ms preparing",
            "draws":r"\), (\d+) draws/frame",
            "between_lists_ms":r": between lists ([\d.]+) \(",
            "FSR_ms":r"layer: FSR upscaler ([\d.]+) \(",
            "AS_ms":r"layer: ray-tracing structure builds ([\d.]+) \(",
        }.items():
            values = list(map(float, re.findall(pat, text)))
            result[key+"_samples"] = len(values)
            result[key+"_mean"] = round(mean(values),3) if values else None
            result[key+"_max"] = max(values, default=None)
        result["adl_samples"] = len(samples)
        for key in ["MHz","busy","asicW","edge","hotspot"]:
            vals=[float(r[key]) for r in samples if r[key]]
            result[key+"_mean"]=round(mean(vals),2) if vals else None
            result[key+"_max"]=max(vals,default=None)
        assert int(data['over100']) <= int(data['over50']) <= int(data['over33']) <= int(data['frames'])
        yield result
        start = None

out = csv.writer(sys.stdout, lineterminator="\n")
keys = None
for name in sys.argv[1:]:
    for row in read(Path(name)):
        if keys is None:
            keys = list(row)
            out.writerow(keys)
        out.writerow([row.get(k) for k in keys])
