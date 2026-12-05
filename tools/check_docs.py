#!/usr/bin/env python3
"""Basic UTF-8, conflict-marker, fence and relative-link checks for Markdown."""
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


def main():
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.md"]
    ).decode("utf-8").split("\0")
    failures = []
    for name in sorted(set(filter(None, paths))):
        path = Path(name)
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError) as exc:
            failures.append(f"{name}: unreadable as UTF-8 ({type(exc).__name__})")
            continue
        if "\ufffd" in text or "\x00" in text:
            failures.append(f"{name}: replacement character or NUL")
        fence = None
        for number, line in enumerate(text.splitlines(), 1):
            if re.match(r"^(<<<<<<< |=======\s*$|>>>>>>> )", line):
                failures.append(f"{name}:{number}: possible conflict marker")
            match = re.match(r"^\s{0,3}(`{3,}|~{3,})(.*)$", line)
            if match:
                marker, rest = match.groups()
                if fence is None:
                    fence = (marker[0], len(marker), number)
                elif marker[0] == fence[0] and len(marker) >= fence[1] and not rest.strip():
                    fence = None
                continue
            if fence:
                continue
            for target in re.findall(r"!?\[[^\]]*\]\(([^)]+)\)", line):
                target = target.strip().split()[0].strip("<>") if target.strip() else ""
                parsed = urlsplit(target)
                if parsed.scheme or parsed.netloc or not parsed.path:
                    continue
                relative = unquote(parsed.path)
                if not (path.parent / relative).exists():
                    failures.append(f"{name}:{number}: missing local link: {relative}")
        if fence:
            failures.append(f"{name}:{fence[2]}: unclosed code fence")
    for failure in failures:
        print(failure, file=sys.stderr)
    print(f"Markdown files checked: {len(set(filter(None, paths)))}; problems: {len(failures)}")
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
