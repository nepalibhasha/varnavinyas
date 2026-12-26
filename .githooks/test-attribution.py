"""Exercise real Git commit messages and history in a disposable repository."""

from pathlib import Path
import shutil
import subprocess
import tempfile


with tempfile.TemporaryDirectory() as repo:
    hooks = Path(repo) / ".githooks"
    hooks.mkdir()
    for name in ("commit-msg", "pre-push"):
        shutil.copy(Path(__file__).with_name(name), hooks)

    def run(*cmd, reject=False, data=None):
        result = subprocess.run(cmd, cwd=repo, text=True, input=data, capture_output=True)
        if reject:
            if result.returncode == 0 or "remove AI assistant" not in result.stderr:
                raise AssertionError((cmd, result))
        elif result.returncode:
            raise AssertionError((cmd, result.stderr))
        return result.stdout.strip()

    run("git", "init", "-q")
    run("git", "config", "user.name", "Human Author")
    run("git", "config", "user.email", "human@example.org")
    run("git", "config", "commit.gpgsign", "false")
    run("git", "config", "core.hooksPath", ".githooks")
    commit = ("git", "commit", "--allow-empty", "-m", "Mention Claude Code in prose")
    human = "Co-authored-by: Claude Martin <martin@example.org>"
    agent = "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
    run(*commit, "-m", human)
    run(".githooks/commit-msg", "--history", "HEAD")
    run(*commit, "-m", human + "\n" + agent, reject=True)
    run(*commit, "--author=Codex <codex@openai.com>", reject=True)
    run(*commit, "--no-verify", "-m", agent)
    run(*commit)
    run(".githooks/commit-msg", "--history", "HEAD", reject=True)
    head = run("git", "rev-parse", "HEAD")
    run(".githooks/pre-push", data=f"HEAD {head} refs/heads/main {'0'*40}\n", reject=True)
