"""Replay VIrage v0.7.0 zone data with SANJAKE's scripted camera."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import time
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ZONES = ["jason-house", "vice-city-downtown-1", "fast-drive", "abismo-key-road",
         "atlantic-coast", "emerald-spring", "port-gellhorn-road"]
RAIN = "rain-day-night"
TRACKS = {"vodka-gate": ZONES[:3], "vodka-visual-gate": ZONES[:2],
          "vodka-fast-drive-visual": ["fast-drive"], "vodka-visual-all-zones": ZONES,
          "vodka-rain-gate": [RAIN], "all": ZONES + [RAIN]}
TRACKS.update({z: [z] for z in ZONES + [RAIN]})


def route(zone, target):
    # The private rain path isn't distributed. Use Downtown's first 225 m.
    source = "vice-city-downtown-1" if zone == RAIN else zone
    data = tomllib.loads((HERE / "zones" / (source + ".toml")).read_text(encoding="utf8"))
    lines = ["sanjake-benchmark-route 2", "# " + zone]
    if "path" in data:
        samples = data["path"]["samples"]
        seconds = round(samples[-1][0])
        for t, x, y, z, pitch, yaw in samples:
            us = round(t * seconds * 1e6 / samples[-1][0])
            lines.append(f"shot {us} {x} {y} {z} {math.radians(pitch)} 0 {math.radians(yaw)} 50 {x} {y} {z}")
    else:
        a, b = data["route"]["start"], data["route"]["end"]
        duration = round(math.dist(a, b) / data["passes"][0]["speed_mps"])
        seconds = 45 if zone == RAIN else duration
        yaw = math.atan2(a[0] - b[0], b[1] - a[1])
        for i in range(seconds * 20 + 1):
            x, y, z = (v + (w-v)*i/(duration*20) for v, w in zip(a, b))
            lines.append(f"shot {i*50000} {x} {y} {z+0.6} -0.12 0 {yaw} 50 {x} {y} {z}")
    lines.append(f"end {seconds*1000000}")
    target.write_text("\n".join(lines)+"\n", encoding="ascii", newline="\n")
    return seconds


def replay(args, zone, folder):
    folder.mkdir()
    track = folder / "route-1.txt"
    seconds = route(zone, track)
    scene = zone if zone in (RAIN, "fast-drive") else "day-night"
    env = dict(os.environ, SANJAKE_BENCH_SCENE=scene, SANJAKE_BENCH_TRACK=str(track))
    env.pop("SANJAKE_VIRAGE_VIDEO", None)
    cmd = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
           str(HERE.parent / "run-benchmark.ps1"), "-Mode", "replay", "-Route", "1",
           "-Tag", args.out.name+"-"+zone, "-RunDir", str(folder), "-Runs", str(args.runs)]
    if args.warmup:
        cmd.append("-Warmup")
    if args.console:
        cmd.extend(["-Console", args.console])
    if args.preset:
        cmd.extend(["-Preset", args.preset])
    if args.visual:
        env["SANJAKE_VIRAGE_VIDEO"] = "1"
    with subprocess.Popen(cmd, env=env, cwd=ROOT) as game:
        if args.visual:
            capture(game, folder, seconds)
        if game.wait():
            raise RuntimeError(f"Replay failed in {folder}")
    report = json.loads((folder/"report.json").read_text(encoding="utf-8-sig"))
    report["zone"] = zone
    report["trackSha256"] = hashlib.sha256(track.read_bytes()).hexdigest()
    if args.visual:
        from visual import index_video
        report["visual"] = True
        if report["reason"] == "RUN_OK":
            index_video(folder, report)
            report["reason"] = "VISUAL_OK"
    return report


def capture(game, folder, seconds):
    marker = folder/"window.txt"
    while game.poll() is None:
        if marker.exists() and (hwnd := marker.read_text().strip()).isdigit():
            break
        time.sleep(0.1)
    else:
        raise RuntimeError("No game window marker")
    # Restrict capture to the game's HWND. Preserve wall-clock timestamps before rebasing.
    cmd = ["ffmpeg", "-hide_banner", "-nostats", "-f", "gdigrab", "-framerate", "15",
           "-draw_mouse", "0", "-i", "hwnd="+hwnd, "-copyts", "-t", str(seconds+120),
           "-vf", "settb=1/1000000,showinfo=checksum=0,setpts=PTS-STARTPTS,pad=ceil(iw/2)*2:ceil(ih/2)*2",
           "-fps_mode", "passthrough", "-an", "-c:v", "libx264", "-preset", "ultrafast",
           "-crf", "16", "-pix_fmt", "yuv420p", str(folder/"video.mp4")]
    with (folder/"capture.log").open("wb") as log, subprocess.Popen(cmd, stdin=subprocess.PIPE, stderr=log) as ff:
        while game.poll() is None and ff.poll() is None:
            time.sleep(0.25)
        if ff.poll() is None:
            ff.communicate(b"q")
        if not (folder/"video.mp4").exists():
            raise RuntimeError(f"Capture failed: {folder}/capture.log")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("action", choices=["run"])
    p.add_argument("track", choices=TRACKS)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--runs", type=int, choices=range(1, 11), default=1)
    p.add_argument("--warmup", action="store_true")
    p.add_argument("--visual", action="store_true")
    p.add_argument("--console")
    p.add_argument("--preset")
    args = p.parse_args()
    if args.visual:
        if args.runs != 1 or args.warmup:
            p.error("Visual evidence requires one separate unscored pass per zone")
        if not shutil.which("ffmpeg"):
            p.error("ffmpeg is required")
        import cv2
    args.out = args.out.resolve()
    args.out.mkdir(parents=True, exist_ok=True)
    results = []
    expected = "VISUAL_OK" if args.visual else "RUN_OK"
    summary = dict(mode="replay", track=args.track, tracks=results, reason="INCOMPLETE", visual=args.visual)
    for zone in TRACKS[args.track]:
        try:
            result = replay(args, zone, args.out/zone)
            results.append(result)
            if result["reason"] != expected:
                break
            if len(results) == len(TRACKS[args.track]):
                summary["reason"] = expected
        except Exception as exc:
            summary["error"] = str(exc)
            raise
        finally:
            (args.out/"report.json").write_text(json.dumps(summary, indent=2), encoding="utf8")
            (args.out/"report.txt").write_text("\n".join(
                f"{r['zone']} {r['reason']} " + ("" if args.visual else f"{r.get('averageFps')} FPS")
                for r in results) + summary.get("error", ""), encoding="utf8")
    if summary["reason"] != expected:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
