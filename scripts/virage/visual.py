"""Video indexing and automated visual comparison for VIrage runs."""
import argparse
import hashlib
import json
from pathlib import Path
import cv2
import numpy as np


def _ssim_gray(a: np.ndarray, b: np.ndarray) -> float:
    a = a.astype(np.float64)
    b = b.astype(np.float64)
    c1 = (0.01 * 255.0) ** 2
    c2 = (0.03 * 255.0) ** 2
    mu1 = cv2.GaussianBlur(a, (11, 11), 1.5)
    mu2 = cv2.GaussianBlur(b, (11, 11), 1.5)
    mu1_sq = mu1 * mu1
    mu2_sq = mu2 * mu2
    mu1_mu2 = mu1 * mu2
    sigma1_sq = cv2.GaussianBlur(a * a, (11, 11), 1.5) - mu1_sq
    sigma2_sq = cv2.GaussianBlur(b * b, (11, 11), 1.5) - mu2_sq
    sigma12 = cv2.GaussianBlur(a * b, (11, 11), 1.5) - mu1_mu2
    num = (2.0 * mu1_mu2 + c1) * (2.0 * sigma12 + c2)
    den = (mu1_sq + mu2_sq + c1) * (sigma1_sq + sigma2_sq + c2)
    return float(np.mean(num / np.maximum(den, 1e-12)))


def _psnr(a: np.ndarray, b: np.ndarray) -> float:
    mse = float(np.mean((a.astype(np.float64) - b.astype(np.float64)) ** 2))
    if mse <= 1e-12:
        return 99.0
    return float(10.0 * np.log10((255.0 * 255.0) / mse))


def _sharpness(gray: np.ndarray) -> float:
    return float(cv2.Laplacian(gray, cv2.CV_64F).var())


def index_video(folder: Path, report: dict) -> dict:
    """Index video.mp4 in a VIrage zone folder and attach metadata to report."""
    video = folder / "video.mp4"
    if not video.is_file():
        raise RuntimeError(f"Missing video file: {video}")
    cap = cv2.VideoCapture(str(video))
    if not cap.isOpened():
        raise RuntimeError(f"Cannot open video: {video}")
    try:
        fps = float(cap.get(cv2.CAP_PROP_FPS) or 15.0)
        width = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH) or 0)
        height = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT) or 0)
        count = 0
        sharpness_vals = []
        stride = max(1, int(round(fps)))
        while True:
            ok, frame = cap.read()
            if not ok:
                break
            if count % stride == 0:
                gray = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
                sharpness_vals.append(_sharpness(gray))
            count += 1
    finally:
        cap.release()
    if count == 0:
        raise RuntimeError(f"Video has zero readable frames: {video}")
    duration = count / fps if fps > 0 else 0.0
    h = hashlib.sha256()
    with video.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    meta = {
        "file": video.name,
        "sha256": h.hexdigest(),
        "frames": count,
        "fps": round(fps, 3),
        "width": width,
        "height": height,
        "durationSeconds": round(duration, 3),
        "meanSharpness": round(float(np.mean(sharpness_vals)), 2) if sharpness_vals else 0.0,
    }
    (folder / "visual-index.json").write_text(json.dumps(meta, indent=2), encoding="utf8")
    report["video"] = meta
    return meta


def _sample_frames(video: Path, sample_count: int) -> list[np.ndarray]:
    cap = cv2.VideoCapture(str(video))
    if not cap.isOpened():
        raise RuntimeError(f"Cannot open video: {video}")
    try:
        total = int(cap.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
        if total <= 0:
            frames = []
            while True:
                ok, f = cap.read()
                if not ok:
                    break
                frames.append(f)
            if not frames:
                return []
            idxs = np.linspace(0, len(frames) - 1, min(sample_count, len(frames)), dtype=int)
            return [frames[i] for i in idxs]
        idxs = sorted(set(np.linspace(0, max(0, total - 1), min(sample_count, total), dtype=int).tolist()))
        out = []
        for idx in idxs:
            cap.set(cv2.CAP_PROP_POS_FRAMES, int(idx))
            ok, f = cap.read()
            if ok:
                out.append(f)
        return out
    finally:
        cap.release()


def compare_zone(base_video: Path, cand_video: Path, out_dir: Path | None = None, samples: int = 24) -> dict:
    base_frames = _sample_frames(base_video, samples)
    cand_frames = _sample_frames(cand_video, samples)
    n = min(len(base_frames), len(cand_frames))
    if n == 0:
        raise RuntimeError(f"No comparable frames between {base_video} and {cand_video}")
    ssims, psnrs, maes, base_sharp, cand_sharp = [], [], [], [], []
    worst_idx, worst_ssim = 0, 2.0
    worst_pair = None
    for i in range(n):
        a = base_frames[i]
        b = cand_frames[i]
        if a.shape[:2] != b.shape[:2]:
            b = cv2.resize(b, (a.shape[1], a.shape[0]), interpolation=cv2.INTER_AREA)
        ga = cv2.cvtColor(a, cv2.COLOR_BGR2GRAY)
        gb = cv2.cvtColor(b, cv2.COLOR_BGR2GRAY)
        s = _ssim_gray(ga, gb)
        p = _psnr(a, b)
        m = float(np.mean(np.abs(a.astype(np.float32) - b.astype(np.float32))))
        ssims.append(s)
        psnrs.append(p)
        maes.append(m)
        base_sharp.append(_sharpness(ga))
        cand_sharp.append(_sharpness(gb))
        if s < worst_ssim:
            worst_ssim = s
            worst_idx = i
            worst_pair = (a, b)
    mean_ssim = float(np.mean(ssims))
    min_ssim = float(np.min(ssims))
    mean_psnr = float(np.mean(psnrs))
    mean_mae = float(np.mean(maes))
    sharp_ratio = float(np.mean(cand_sharp) / max(float(np.mean(base_sharp)), 1e-6))
    verdict = "PASS" if (mean_ssim >= 0.90 and min_ssim >= 0.78 and sharp_ratio >= 0.80) else "WARN"
    result = {
        "samples": n,
        "meanSsim": round(mean_ssim, 4),
        "minSsim": round(min_ssim, 4),
        "meanPsnrDb": round(mean_psnr, 2),
        "meanMae": round(mean_mae, 2),
        "sharpnessRatio": round(sharp_ratio, 3),
        "worstSample": worst_idx,
        "verdict": verdict,
    }
    if out_dir and worst_pair is not None:
        out_dir.mkdir(parents=True, exist_ok=True)
        a, b = worst_pair
        diff = cv2.absdiff(a, b)
        diff = cv2.applyColorMap(cv2.cvtColor(diff, cv2.COLOR_BGR2GRAY), cv2.COLORMAP_INFERNO)
        strip = np.hstack([a, b, diff])
        img_path = out_dir / "worst-diff.jpg"
        cv2.imwrite(str(img_path), strip, [int(cv2.IMWRITE_JPEG_QUALITY), 88])
        result["worstDiffImage"] = str(img_path)
    return result


def compare_runs(baseline: Path, candidate: Path, out_dir: Path | None = None, samples: int = 24) -> dict:
    zones = {}
    if (baseline / "video.mp4").is_file() and (candidate / "video.mp4").is_file():
        zones[baseline.name] = compare_zone(baseline / "video.mp4", candidate / "video.mp4", out_dir, samples)
    else:
        for sub in sorted(p for p in baseline.iterdir() if p.is_dir()):
            bv = sub / "video.mp4"
            cv = candidate / sub.name / "video.mp4"
            if bv.is_file() and cv.is_file():
                z_out = (out_dir / sub.name) if out_dir else None
                zones[sub.name] = compare_zone(bv, cv, z_out, samples)
    if not zones:
        raise RuntimeError(f"No matching video.mp4 pairs found in {baseline} and {candidate}")
    overall = "PASS" if all(z["verdict"] == "PASS" for z in zones.values()) else "WARN"
    summary = {
        "baseline": str(baseline),
        "candidate": str(candidate),
        "verdict": overall,
        "zones": zones,
    }
    if out_dir:
        out_dir.mkdir(parents=True, exist_ok=True)
        (out_dir / "visual-compare.json").write_text(json.dumps(summary, indent=2), encoding="utf8")
        lines = [f"Visual comparison: {overall}", f"Baseline:  {baseline}", f"Candidate: {candidate}", ""]
        for name, z in zones.items():
            lines.append(
                f"{name:24s} {z['verdict']:4s}  SSIM={z['meanSsim']:.4f} (min {z['minSsim']:.4f})  "
                f"PSNR={z['meanPsnrDb']:.2f} dB  SharpRatio={z['sharpnessRatio']:.3f}"
            )
        (out_dir / "visual-compare.txt").write_text("\n".join(lines) + "\n", encoding="utf8")
    return summary


def main() -> None:
    p = argparse.ArgumentParser(description="VIrage video indexer & visual comparator")
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("compare", help="Compare two VIrage visual run folders")
    c.add_argument("baseline", type=Path)
    c.add_argument("candidate", type=Path)
    c.add_argument("--out", type=Path)
    c.add_argument("--samples", type=int, default=24)
    args = p.parse_args()
    if args.cmd == "compare":
        res = compare_runs(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve() if args.out else None, args.samples)
        print(json.dumps(res, indent=2))
        if res["verdict"] != "PASS":
            raise SystemExit(2)


if __name__ == "__main__":
    main()
