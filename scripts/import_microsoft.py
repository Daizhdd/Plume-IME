"""Convert the local Microsoft Pinyin self-study table to a separate Rime text table.

Read-only by default. No history, network access or logging of words. Run from
the project after scripts/dependencies.ps1. Use --apply to create a new table.
"""
import argparse
from collections import Counter
from hashlib import sha256
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile

ICE = Path(__file__).resolve().parents[1] / ".cache/rime-ice-31ab2d1b4d0b12e94ec7346d9994998c4b02ff25/cn_dicts"
MAGIC = bytes.fromhex("55aa88810200600055aa55aa")
START, STRIDE = 0x2400, 60
SYLLABLE_HASH = "15d7789f859ef757035a4c086fbee2ff98abac7cce4a7b4caf2026bf3f70470e"
HEADER = "# Rime table\n#@/db_name\tlyshen_personal.txt\n#@/db_type\ttabledb\n"


def pronunciations(name):
    with (ICE / f"{name}.dict.yaml").open(encoding="utf-8-sig") as f:
        for line in f:
            fields = line.rstrip().split("\t")
            if len(fields) >= 2 and len(fields[0]) == 1 and re.fullmatch("[a-z]+", fields[1]):
                yield fields[0], {"lve": "lue", "nve": "nue"}.get(fields[1], fields[1])


def decode(data):
    # The UDL layout is documented in studyzy/imewlconverter issue 58.
    if len(data) < START or not data.startswith(MAGIC):
        raise ValueError("Unsupported Microsoft Pinyin UDL header")
    count, = struct.unpack_from("<I", data, 12)
    if not (1 <= count <= 100_000 and START + STRIDE * count <= len(data)):
        raise ValueError("Empty, truncated or incompatible UDL")
    readings = set(pronunciations("8105"))
    # The supported UDL uses sorted syllables with three differences vs Ice.
    codes = sorted(({p for _, p in readings} - {"biang", "cei"}) | {"nun"})
    if sha256(" ".join(codes).encode()).hexdigest() != SYLLABLE_HASH:
        raise ValueError("Unexpected syllable index")
    readings.update(pronunciations("41448"))
    result = set()
    for offset in range(START, START + STRIDE * count, STRIDE):
        size = data[offset + 10]
        if not 2 <= size <= 12:
            continue
        pos = offset + 12
        end = pos + size * 2
        word = data[pos:end].decode("utf-16-le", errors="replace")
        if len(word) != size or not all("\u3400" <= c <= "\u9fff" for c in word):
            continue
        indexes = struct.unpack_from(f"<{size}H", data, end)
        if not all(i < len(codes) and (ch, codes[i]) in readings for ch, i in zip(word, indexes)):
            continue
        result.add(("".join(codes[i] for i in indexes), word))
    if not result:
        raise ValueError("No validated entries, nothing written")
    return count, sorted(result)


def publish(path, rows):
    # Write beside the final file, then use a non-replacing rename on Windows.
    data = (HEADER + "".join(f"{word}\t{code}\t1\n" for code, word in rows)).encode()
    if path.exists():
        if path.read_bytes() == data:
            return "unchanged"
        raise FileExistsError("A different personal table exists. Preserve it before a new import.")
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        tmp = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        except BaseException:
            f.close()
            tmp.unlink(missing_ok=True)
            raise
    try:
        if os.name == "nt":
            tmp.rename(path)
        else:
            os.link(tmp, path)
    finally:
        tmp.unlink(missing_ok=True)
    return "created"


def check(rows):
    # The isolated user directory is automatically cleaned up on return.
    root = Path(__file__).resolve().parents[1]
    verify = root / "build/verify.exe"
    if not verify.is_file():
        raise FileNotFoundError("Build verify.exe first")
    with tempfile.TemporaryDirectory(prefix="lyshen-check-") as tmp:
        publish(Path(tmp) / "rime/lyshen_personal.txt", rows)
        env = dict(os.environ, SUYAN_HOME=tmp, SUYAN_DATA=str(root / "build/data"))
        result = subprocess.run([verify, "--personal"], env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.DEVNULL, text=True, timeout=600, check=True)
        stats = {k: int(v) for k, v in re.findall(r"([a-z0-9_]+)=(\d+)", result.stdout)}
        print(" ".join(f"{k}={v}" for k, v in stats.items()), flush=True)
        if stats.get("total") != len(rows) or stats.get("submitted") != len(rows):
            raise RuntimeError("One or more personal candidates could not be verified")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="Path to ChsPinyinUDL.dat")
    parser.add_argument("--apply", action="store_true", help="Create the private, local Rime table")
    parser.add_argument("--check", action="store_true", help="Verify with an isolated input engine before saving")
    args = parser.parse_args()
    path = args.source or Path(os.environ["APPDATA"]) / "Microsoft/InputMethod/Chs/ChsPinyinUDL.dat"
    if path.stat().st_size > 16 * 1024 * 1024:
        raise ValueError("Unexpected UDL file size")
    data = path.read_bytes()
    count, rows = decode(data)
    by_code = Counter(code for code, _ in rows)
    print(f"records={count} validated={len(rows)} codes={len(by_code)} homophones={sum(v>1 for v in by_code.values())}")
    if args.check:
        check(rows)
    if args.apply:
        if data != path.read_bytes():
            raise RuntimeError("Source changed during import, please retry")
        target = Path(os.environ["LOCALAPPDATA"]) / "SuyanIME/rime/lyshen_personal.txt"
        print("personal_table=" + publish(target, rows))


if __name__ == "__main__":
    main()
