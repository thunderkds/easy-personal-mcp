"""T158: the verify recipe starts the app only with a throwaway HOME and an empty agent folder.

`serve` and `app` ingest before they start, from `EASY_PERSONAL_AGENT_ROOT`, else `HOME`. So a recipe step
that starts `$B` with the caller's `HOME` reads the owner's real agent folders into the temp store.
"""

import os
import re
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
RECIPE = (ROOT / "skills" / "verify" / "SKILL.md").read_text(encoding="utf-8")
LEAKY = ("EASY_PERSONAL_CLAUDE_PROJECTS", "EASY_PERSONAL_UI_REPORTS", "EASY_PERSONAL_VERIFIER_REPORTS")


def bash_blocks() -> list[str]:
    return re.findall(r"```bash\n(.*?)```", RECIPE, flags=re.DOTALL)


def code_lines() -> list[str]:
    lines = []
    for block in bash_blocks():
        for line in block.splitlines():
            code = line.split("  #")[0].strip()  # an inline comment starts after two spaces
            if code and not code.startswith("#"):
                lines.append(code)
    return lines


def wrapper_blocks() -> list[str]:
    return [b for b in bash_blocks() if "R=$T/run" in b]


def test_every_start_of_the_app_goes_through_the_wrapper():
    starts = 0
    for line in code_lines():
        if line.startswith("pkill"):
            continue  # a pattern that names the command line, not a start
        for match in re.finditer(r"\$B\b", line):
            starts += 1
            assert line[: match.start()].endswith("$R "), f"start of $B without the wrapper: {line}"
    assert starts >= 10


def test_each_temp_dir_makes_its_wrapper_before_using_it():
    # The Python part (first block, then MCP stdio and HTTP) and the Rust section each make their own `$T`.
    parts = RECIPE.split("\n## Rust")
    assert len(parts) == 2
    for part in parts:
        made, uses = part.find("R=$T/run"), part.find("$R $B")
        assert -1 < part.find("T=$(mktemp -d)") < made < uses


def test_no_block_exports_home_for_the_shell():
    for line in code_lines():
        assert not re.search(r"\bexport\b[^#]*\bHOME=", line), f"cargo and uv need the real HOME: {line}"


def test_the_gotcha_says_why():
    assert re.search(r"`serve` and `app`[^\n]*ingest", RECIPE)


@pytest.mark.parametrize("shell", ["sh", "bash", "zsh"])
def test_the_wrapper_gives_the_app_a_temp_home_and_an_empty_agent_folder(tmp_path, shell):
    if shutil.which(shell) is None:
        pytest.skip(f"no {shell}")
    blocks = wrapper_blocks()
    assert len(blocks) == 2, "one wrapper for the Python section and one for the Rust section"
    for i, block in enumerate(blocks):
        made = block[block.index("mkdir $T/fake-home") : block.index("R=$T/run") + len("R=$T/run")]
        T = tmp_path / f"{shell}{i}"
        T.mkdir()
        script = f'T={T}\n{made}\n$R env\n'
        env = {
            "PATH": os.environ["PATH"], "HOME": str(tmp_path / "real-home"),
            **{name: str(tmp_path / "real" / name) for name in LEAKY},
            "CLAUDE_CONFIG_DIR": str(tmp_path / "real" / "claude"),
        }
        out = subprocess.run([shell, "-c", script], env=env, capture_output=True, text=True, timeout=30)
        assert out.returncode == 0, out.stderr
        seen = dict(line.split("=", 1) for line in out.stdout.splitlines() if "=" in line)
        home, agents = Path(seen["HOME"]), Path(seen["EASY_PERSONAL_AGENT_ROOT"])
        assert home.is_dir() and home.parent == T
        assert agents.is_dir() and agents.parent == T and not any(agents.iterdir())
        for name in (*LEAKY, "CLAUDE_CONFIG_DIR"):
            assert name not in seen, name
