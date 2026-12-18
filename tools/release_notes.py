"""Monta as notas de versão do SANJAKE a partir do CHANGELOG.md (inglês) e do
CHANGELOG.pt-BR.md (português), na seção da tag pedida.

    python -I tools/release_notes.py --tag v0.1.1 --check
    python -I tools/release_notes.py --tag v0.1.1 --out release-notes.md

A seção é o bloco "## [X.Y.Z] - data" até o próximo título "## [". O corpo
publicado na release leva o título "# SANJAKE X.Y.Z", a parte em inglês e a
parte em português. Sai com erro se a seção não existir ou estiver vazia em
qualquer um dos arquivos.
"""

import argparse
import re
import sys
from pathlib import Path


def version_of(tag: str) -> str:
    tag = tag.strip()
    if not tag or "/" in tag or "\\" in tag or ".." in tag or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", tag):
        raise SystemExit(f"tag inválida: {tag!r}")
    return tag[1:] if tag.lower().startswith("v") else tag


def section_of(text: str, version: str, path: Path) -> str:
    heading = re.compile(r"^##\s+\[?v?([^\]\s]+)\]?(?:\s|$)", re.IGNORECASE)
    wanted = version.lower()
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        m = heading.match(line)
        if not m:
            continue
        if start is not None:
            return "\n".join(lines[start:i]).strip()
        if m.group(1).lower() == wanted:
            start = i + 1
    if start is not None:
        return "\n".join(lines[start:]).strip()
    raise SystemExit(
        f"erro: seção da versão {version} não encontrada em {path}.\n"
        f"Acrescente nesse arquivo o bloco '## [{version}] - AAAA-MM-DD' antes de fazer a release."
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Extrai as notas de versão do SANJAKE para uma tag.")
    parser.add_argument("--tag", required=True, help="tag da release, ex.: v0.1.1")
    parser.add_argument("--en", default=str(Path(__file__).resolve().parent.parent / "CHANGELOG.md"), help="changelog em inglês")
    parser.add_argument("--pt", default=str(Path(__file__).resolve().parent.parent / "CHANGELOG.pt-BR.md"), help="changelog em português")
    parser.add_argument("--out", help="arquivo de saída com o Markdown das notas")
    parser.add_argument("--check", action="store_true", help="apenas confere que as notas existem")
    args = parser.parse_args()

    version = version_of(args.tag)
    en_path, pt_path = Path(args.en), Path(args.pt)
    if not en_path.is_file():
        raise SystemExit(f"erro: {en_path} não encontrado")
    if not pt_path.is_file():
        raise SystemExit(f"erro: {pt_path} não encontrado")
    en = section_of(en_path.read_text(encoding="utf-8-sig"), version, en_path)
    pt = section_of(pt_path.read_text(encoding="utf-8-sig"), version, pt_path)
    if not en:
        raise SystemExit(f"erro: seção {version} vazia em {en_path}")
    if not pt:
        raise SystemExit(f"erro: seção {version} vazia em {pt_path}")
    body = f"# SANJAKE {version}\n\n## English\n\n{en}\n\n## Português (Brasil)\n\n{pt}\n"

    if args.out:
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(body, encoding="utf-8", newline="\n")
        print(f"release notes: {en_path} + {pt_path} [{version}] -> {out} ({len(body.encode('utf-8'))} bytes)")
    elif args.check:
        print(f"release notes OK: {en_path} + {pt_path} [{version}] ({len(body.encode('utf-8'))} bytes)")
    else:
        print(body, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
