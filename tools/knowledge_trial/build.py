"""Build only in a private, disposable copy of the game sources."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target/knowledge-trial"
EXE = OUT / "build/work/examples/knowledge_trial"


def apply_in_copy(stage, core):
    # A Windows checkout used from Linux may have CRLF in either input.
    # Touch only the temporary copies, as in the farm trial.
    patch = stage / "core.patch"
    shutil.copyfile(HERE / "core.patch", patch)
    for path in (patch, *(core / "src" / name for name in
                          ("lib.rs", "state.rs", "econ.rs", "tech.rs", "mines.rs"))):
        path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))
    subprocess.run(["patch", "--batch", "--fuzz=0", "-p1", "-i", patch],
                   cwd=core, check=True)


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        stage = Path(tmp)
        for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
            shutil.copyfile(ROOT / name, stage / name)
        for name in ("crates", "data"):
            shutil.copytree(ROOT / name, stage / name, ignore=shutil.ignore_patterns("target", "__pycache__"))
        core = stage / "crates/isostate-core"
        shutil.copyfile(HERE / "trial.rs", core / "examples/knowledge_trial.rs")
        shutil.copyfile(HERE / "news.rs", core / "src/news.rs")
        apply_in_copy(stage, core)
        env = dict(os.environ, CARGO_TARGET_DIR=str(OUT / "build"))
        subprocess.run(["cargo", "test", "--locked", "--profile", "work", "-j4",
                        "-p", "isostate-core", "--lib", "news::tests"], cwd=stage, env=env, check=True)
        subprocess.run(["cargo", "build", "--locked", "--profile", "work", "-j4",
                        "-p", "isostate-core", "--example", "knowledge_trial"], cwd=stage, env=env, check=True)


if __name__ == "__main__":
    build()
