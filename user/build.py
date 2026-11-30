from pathlib import Path
import os
import re
import subprocess

BASE_ADDRESS = 0x80400000
APP_SIZE_LIMIT = 0x20000
MAX_APP_NUM = 4

ROOT = Path(__file__).resolve().parent
LINKER = ROOT / "src" / "linker.ld"

apps = sorted((ROOT / "src" / "bin").glob("*.rs"))

if not apps:
    raise RuntimeError("No applications found")

if len(apps) > MAX_APP_NUM:
    raise RuntimeError("Too many applications")

original = LINKER.read_text(encoding="utf-8")

try:
    for app_id, source in enumerate(apps):
        address = BASE_ADDRESS + app_id * APP_SIZE_LIMIT

        script, count = re.subn(
            r"BASE_ADDRESS\s*=\s*0x[0-9a-fA-F]+\s*;",
            f"BASE_ADDRESS = {address:#x};",
            original,
        )

        if count != 1:
            raise RuntimeError("Invalid BASE_ADDRESS in linker.ld")

        LINKER.write_text(script, encoding="utf-8")

        env = os.environ.copy()

        # 链接参数包含地址，使Cargo区分各应用的构建
        env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join([
            "-C",
            "link-arg=-Tsrc/linker.ld",
            "-C",
            f"link-arg=--defsym=__app_build_base={address:#x}",
        ])

        subprocess.run(
            [
                "cargo",
                "build",
                "--bin",
                source.stem,
                "--release",
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )

        print(
            f"[build.py] {source.stem} entry={address:#x}",
            flush=True,
        )

finally:
    # 编译结束后恢复原始链接脚本
    LINKER.write_text(original, encoding="utf-8")
