"""The Linux / Proton package of a release, made from its Windows zip.

    python -I tools/package_linux.py <SANJAKE-X.Y.Z-windows.zip> <repo> <rev> <SANJAKE-X.Y.Z-linux.zip>

Takes every file of the Windows zip but the launcher and the Windows-only helpers, and adds
`linux/` and `docs/linux.md` (as `README-LINUX.md`) as git has them at `rev` (LF line ends, the
scripts executable). Entries sorted, deflate level 9, one fixed date, so the same inputs make the
same zip. Writes `<out>.sha256` beside it.
"""

import hashlib
import subprocess
import sys
import zipfile

# Files of the Windows package that make no sense under Proton.
WINDOWS_ONLY = {
    "SANJAKE.exe",
    "WebView2Loader.dll",
    "SANJAKE.cmd",
    "launcher.cmd",
    "configure.cmd",
    "series-s.cmd",
    "series-x.cmd",
    "README.md",
    "README.pt-BR.md",
    "launcher/ui/costa.svg",
    "BUILD.txt",
    "bin/configure.ps1",
    "bin/launch.ps1",
    "bin/sanjake-engine.ps1",
    "bin/sanjake-ps5-pro.psd1",
    "bin/sanjake-settings.txt",
}
WINDOWS_ONLY_PREFIXES = ("scripts/",)
DATE = (2026, 1, 1, 0, 0, 0)


def git(repo, *args):
    return subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True).stdout


def entry(name, mode):
    info = zipfile.ZipInfo(name, DATE)
    info.create_system = 3
    info.external_attr = mode << 16
    info.compress_type = zipfile.ZIP_DEFLATED
    return info


def main():
    win, repo, rev, out = sys.argv[1:5]
    files = {}
    with zipfile.ZipFile(win) as z:
        for i in z.infolist():
            if i.is_dir() or i.filename in WINDOWS_ONLY or i.filename.startswith(WINDOWS_ONLY_PREFIXES):
                continue
            files[i.filename] = (z.read(i), 0o100644)
    for line in git(repo, "ls-tree", "-r", rev, "--", "linux").decode().splitlines():
        meta, path = line.split("\t", 1)
        mode, _, blob = meta.split()
        files[path] = (git(repo, "cat-file", "blob", blob), int(mode, 8))
    files["README-LINUX.md"] = (git(repo, "show", f"{rev}:docs/linux.md"), 0o100644)
    for must in ("bin/sanjake.exe", "linux/run.sh", "linux/setup.sh", "LICENSE"):
        if must not in files:
            sys.exit(f"missing from the package: {must}")
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name in sorted(files):
            data, mode = files[name]
            z.writestr(entry(name, mode), data, compresslevel=9)
    digest = hashlib.sha256(open(out, "rb").read()).hexdigest()
    name = out.replace("\\", "/").rsplit("/", 1)[-1]
    with open(out + ".sha256", "w", newline="\n") as f:
        f.write(f"{digest}  {name}\n")
    print(f"{len(files)} files, {digest}  {name}")


if __name__ == "__main__":
    main()
