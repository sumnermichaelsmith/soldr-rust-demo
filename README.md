<div align="center">

# ⚡ soldr-rust-demo

**A minimal, fully wired Rust workspace that builds through [soldr](https://github.com/forge-ci/soldr) — pinned toolchain, shared cache, one lint engine, one CI entrypoint.**

[![ci](https://img.shields.io/badge/ci-one%20entrypoint-2ea44f?style=flat-square)](.github/workflows/ci.yml)
[![soldr](https://img.shields.io/badge/front%20door-soldr-8957e5?style=flat-square)](https://github.com/forge-ci/soldr)
[![policy](https://img.shields.io/badge/policy-forge--ci%2Fci.yml-1f6feb?style=flat-square)](https://github.com/forge-ci/ci.yml)
[![rust](https://img.shields.io/badge/rust-1.98.1-dea584?style=flat-square)](rust-toolchain.toml)
[![license](https://img.shields.io/badge/license-MIT-lightgrey?style=flat-square)](LICENSE)

[**Quickstart**](#quickstart) · [**How it is wired**](#how-it-is-wired) · [**The CI gate**](#the-ci-gate) · [**Copy this into your repo**](#copy-this-into-your-repo) · [**Read the playbook**](https://github.com/sumnermichaelsmith/soldr-rust-playbook)

</div>

---

## What this is

A deliberately small workspace — a private logic crate, a public amalgam crate, and one binary — that is nonetheless wired exactly the way a production Forge-CI Rust repository is:

| Concern | Decision taken here |
| --- | --- |
| Build front door | `soldr cargo …` — tool fetch + transparent zccache, no per-repo cache plumbing |
| Toolchain | pinned `1.98.1` in `rust-toolchain.toml`; the fleet channel, so cache keys match sister repos |
| Dependencies | canonical `[profile.dev.package."*"]` / `[profile.test.package."*"]` block (`RUST-035`) |
| Lint | declared once in `Cargo.toml` `[workspace.metadata.soldr.lint]`, run as `soldr lint rust --check` (`RUST-034`) |
| Tests | `soldr cargo test --workspace`; `soldr ci-test` once Dylint libraries are declared |
| CI | one `ci.yml` entrypoint: install-nothing precheck → Dell-first lint + test jobs |
| Linking | opt-in `mold` config in `.cargo/config.toml` (~5–10× faster linking when enabled) |

```mermaid
flowchart LR
    dev["👩‍💻 developer"] -->|"soldr cargo test"| s["soldr front door"]
    s -->|"dispatch mode"| cargo["cargo"]
    cargo -->|"RUSTC_WRAPPER"| w["soldr cache mode"]
    w <-->|"compile request"| d["soldr-daemon<br/>embedded zccache"]
    d -->|"hit"| artifacts[("cached artifact")]
    d -->|"miss"| rustc["real rustc"]
    rustc --> d
    artifacts --> cargo
    cargo -->|"✅ tests"| dev
```

## Quickstart

```bash
# 1. Install soldr once (also the upgrade command)
uv tool install --upgrade soldr

# 2. Build and test through the front door
soldr cargo build
soldr cargo test --workspace
soldr cargo run -p demo -- ada grace        # Hello, ada! / Hello, grace! / But who is ada?
soldr cargo test --workspace          # tests, through the same front door
soldr lint rust --check               # fmt + clippy, every declared target

# 3. Look at the cache
soldr status
```

```console
$ soldr cargo run -p demo -- ada grace
Hello, ada!
Hello, grace!
But who is ada?
```

> **Why the front door matters:** the first compile starts `soldr-daemon` and pins the toolchain from `rust-toolchain.toml`. Every later compile — on any branch, any worktree, any sibling checkout — hits the same content-addressed cache. `cargo` alone has no shared cache at all.

## How it is wired

```text
soldr-rust-demo/
├── Cargo.toml                 # workspace + canonical profiles + soldr lint manifest
├── rust-toolchain.toml        # channel 1.98.1 (fleet pin)
├── clippy.toml                # test/const carve-outs for the unwrap/expect ban
├── .cargo/config.toml         # opt-in mold linker recipe (commented)
├── ci/check_manifest.py       # stdlib precheck: manifests must agree
├── .github/workflows/ci.yml   # the one entrypoint
└── crates/
    ├── demo-core/             # publish = false — the behaviour
    └── demo/                  # the amalgam + `demo` binary + integration test
```

**Workspace discipline.** `demo-core` is private: it can change freely. `demo` is the amalgam — it re-exports the behaviour and owns the binary. Every member opts into the workspace lint floor with `[lints] workspace = true`, so the `unwrap_used`/`panic_in_result_fn` bans are written once.

**The lint manifest is the source of truth.** `soldr lint`, `soldr prepare --target all`, and any `ci.toml` platform table all read the target list in `Cargo.toml`. Adding a platform is a one-line change there, not a new YAML job.

```toml
[workspace.metadata.soldr]
targets = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
           "x86_64-pc-windows-msvc",  "aarch64-pc-windows-msvc",
           "x86_64-apple-darwin",     "aarch64-apple-darwin"]

[workspace.metadata.soldr.lint]
steps = ["fmt", "clippy"]   # add "dylint" once dylints/ exists
```

## The CI gate

```mermaid
flowchart TB
    pr(["pull_request · push:main · merge_group"]) --> pool{"select-pool<br/>forge-ci/ci.yml/actions/pool-select"}
    pool -->|"Dell-first Signal lease"| dell["🖥️ self-hosted Dell pool"]
    pool -.->|"fork PR / outage → fail open"| hosted["☁️ ubuntu-24.04"]
    dell --> pre["precheck<br/>python3 ci/check_manifest.py<br/><i>installs nothing</i>"]
    hosted --> pre
    pre -->|"✅ manifests agree"| lint["lint<br/>soldr lint rust --check"]
    pre -->|"✅ manifests agree"| test["test<br/>soldr cargo test"]
    lint --> ok(["CI OK"])
    test --> ok
    pre -->|"❌ 5 s"| stop(["fail fast<br/>no compile spent"])
```

The rules this follows, straight from [`forge-ci/ci.yml`](https://github.com/forge-ci/ci.yml):

- **One entrypoint.** Every required check lives in `.github/workflows/ci.yml`; matrix/packaging work would get its own workflow, never a second PR gate.
- **Install-nothing precheck first** (`GEN-001`, `GEN-002`, `GEN-036`). A 5-second manifest gate stops a 25-minute compile from starting on a typo.
- **`soldr lint` is the only lint engine** (`RUST-034`, `GATE-016`) — the same command locally, on paired workers, and in CI. No per-job hand-rolled `cargo fmt && cargo clippy` sequences that recompile the workspace several times.
- **Dell-first routing** (`GEN-034`) with hosted fail-open; the selector itself runs on `forge-quick` when `vars.FORGE_QUICK_LABELS` is set.
- **Fleet alignment** (`RUST-035`): toolchain `1.98.1` + canonical dependency profiles + no undeclared global `--cfg` rustflags. This is what turns `0/187` third-party cache hits into `≥85–90%`.

## Copy this into your repo

1. Copy `rust-toolchain.toml`, `clippy.toml`, the `[profile.*.package."*"]` block, `[workspace.lints.clippy]`, and `[workspace.metadata.soldr]` from `Cargo.toml`.
2. Copy `ci/check_manifest.py` and the `.github/workflows/ci.yml` wiring (pin `pool-select` and `actions/checkout` to 40-hex SHAs).
3. Optionally adopt the full [`ci.toml`](https://github.com/forge-ci/ci.yml/blob/main/docs/ci-toml.md) schema-3 contract and `ci_lint` precheck — see the reference template.
4. `soldr cargo test`, `soldr lint rust --check`. Push.

> **Want the full picture, including the Python+Rust amalgam, `ci.toml`, merge queue and cache lineage?** Read the step-by-step guide: **[soldr-rust-playbook](https://github.com/sumnermichaelsmith/soldr-rust-playbook)**. Its canonical full-size example is **[zackees/template-python-rust-cmd](https://github.com/zackees/template-python-rust-cmd)**.

<div align="center">

---

*Built with [soldr](https://github.com/forge-ci/soldr) — instant tools, instant builds, one command.*

</div>
