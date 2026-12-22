#!/usr/bin/env python3
"""Fast, stdlib-only precheck: the declared manifests must agree.

Runs first in CI and installs nothing (GEN-001/GEN-002: a cheap precheck gates
every compile-bearing job). It enforces the invariants that would otherwise
surface 20 minutes later inside `soldr lint` or a platform lane:

* rust-toolchain.toml channel == Cargo.toml rust-version (RUST-035)
* every workspace member exists and is listed exactly once
* every declared soldr target looks like a triple and is unique
* soldr lint steps are a known subset
* the required fleet dependency profile block is present

Exit code 0 means every manifest agrees; 1 prints one line per violation.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = re.compile(r"^[a-z0-9_]+-[a-z0-9]+-[a-z0-9]+(?:-[a-z0-9]+)?$")
KNOWN_STEPS = {"fmt", "clippy", "dylint"}


def load(path: Path) -> dict:
    with path.open("rb") as handle:
        return tomllib.load(handle)


def main() -> int:
    problems: list[str] = []

    cargo = load(ROOT / "Cargo.toml")
    workspace = cargo.get("workspace", {})
    members = workspace.get("members", [])
    metadata = workspace.get("metadata", {}).get("soldr", {})
    lint = metadata.get("lint", {})

    if not members:
        problems.append("Cargo.toml: [workspace].members is empty")
    seen: set[str] = set()
    for member in members:
        if member in seen:
            problems.append(f"Cargo.toml: member {member!r} listed twice")
        seen.add(member)
        if not (ROOT / member / "Cargo.toml").is_file():
            problems.append(f"Cargo.toml: member {member!r} has no Cargo.toml")

    toolchain = load(ROOT / "rust-toolchain.toml").get("toolchain", {})
    pinned = str(toolchain.get("channel", ""))
    declared = str(workspace.get("package", {}).get("rust-version", ""))
    if not pinned:
        problems.append("rust-toolchain.toml: [toolchain] channel is unset")
    if pinned != declared:
        problems.append(
            "toolchain drift: rust-toolchain.toml pins "
            f"{pinned or '<unset>'} but Cargo.toml rust-version is "
            f"{declared or '<unset>'}"
        )

    targets = metadata.get("targets", [])
    if not targets:
        problems.append("Cargo.toml: [workspace.metadata.soldr].targets is empty")
    for target in targets:
        if not TARGET.match(target):
            problems.append(f"malformed target triple: {target!r}")
    if len(set(targets)) != len(targets):
        problems.append("duplicate target triples in metadata.soldr.targets")

    steps = lint.get("steps", [])
    if not steps:
        problems.append("Cargo.toml: [workspace.metadata.soldr.lint] is unset")
    for step in steps:
        if step not in KNOWN_STEPS:
            problems.append(f"unknown soldr lint step: {step!r}")

    for profile in ("dev", "test"):
        block = cargo.get("profile", {}).get(profile, {}).get("package", {}).get("*")
        if not block:
            problems.append(
                f"Cargo.toml: [profile.{profile}.package.\"*\"] "
                "dependency profile block is missing (RUST-035)"
            )

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1

    print(
        "manifest ok: toolchain {channel}, {members} members, "
        "{targets} targets, lint steps {steps}".format(
            channel=pinned,
            members=len(members),
            targets=len(targets),
            steps=", ".join(steps),
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
