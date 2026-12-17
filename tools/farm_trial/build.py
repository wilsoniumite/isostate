"""Build only in a private, disposable copy of the game sources."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target/farm-trial"
EXE = OUT / "build/work/examples/farm_trial"


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        stage = Path(tmp)
        for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
            shutil.copyfile(ROOT / name, stage / name)
        for name in ("crates", "data"):
            shutil.copytree(ROOT / name, stage / name, ignore=shutil.ignore_patterns("target", "__pycache__"))
        core = stage / "crates/isostate-core"
        shutil.copyfile(HERE / "trial.rs", core / "examples/farm_trial.rs")
        shutil.copyfile(HERE / "households.rs", core / "src/households.rs")
        (core / "src/households").mkdir()
        shutil.copyfile(HERE / "choice.rs", core / "src/households/choice.rs")
        # A Windows checkout read under Linux can have CRLF in the source,
        # the patch or both. Normalise only the disposable copies.
        patch = stage / "core.patch"
        shutil.copyfile(HERE / "core.patch", patch)
        for path in (patch, *(core / "src" / name for name in ("lib.rs", "state.rs", "econ.rs"))):
            path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))
        subprocess.run(["patch", "--batch", "--fuzz=0", "-p1", "-i", patch],
                       cwd=core, check=True)
        env = dict(os.environ, CARGO_TARGET_DIR=str(OUT / "build"))
        subprocess.run(["rustc", "--edition", "2024", "--test", HERE / "choice.rs",
                        "-o", stage / "check"], cwd=stage, env=env, check=True)
        subprocess.run([stage / "check"], cwd=stage, env=env, check=True)
        subprocess.run(["cargo", "build", "--locked", "--profile", "work", "-j4",
                        "-p", "isostate-core", "--example", "farm_trial"], cwd=stage, env=env, check=True)


if __name__ == "__main__":
    build()
