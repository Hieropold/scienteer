# Scienteer — AI Agent Instructions

## Project Overview

Scienteer is a small retro-style 2D platformer built in **Rust** with the **Bevy** engine, using
pixel-perfect rendering (320×240 virtual resolution scaled into an 800×600 window). The player is
a scientist who jumps and throws rotating chemical bottles at alien enemies.

---

## Constitution Principles (Non-Negotiable)

1. **Performance-Focused** — minimize CPU and memory usage without sacrificing correctness.
2. **Test-Driven Development** — all new features require comprehensive automated tests.
3. **Clear Code** — follow Rust best practices and community style guides.
4. **Check Docs Before Using Libraries** — always verify up-to-date documentation before introducing or updating a dependency. Use Context7 MCP to check docs and code examples. Bevy changes its API between minor versions, so check docs for the exact version in `Cargo.toml`.
5. **Idiomatic Doc Comments (Focus on Rationale)** — mandatory on exported functions, types, and non-obvious logical blocks (see below).

---

## Change summary docs

Track all changes in the `docs/features/` folder. It should contain a summary document with the changes made and the reasoning behind those changes. The file should be named with a short feature name. Confirm the feature name with the user before starting the implementation. Examples of names: `enemy-ai.md`, `player-controls.md`, `tilemap-levels.md`.

Change summary doc should be validated as a last step in the implementation of some change - check if it exists and if it is aligned with the actual implementation.

Change summary doc should be referenced in relevant doc comments when applicable.

---

## Doc Comments & Conventions (Mandatory)

Doc comments should follow native language idioms. Focus on **WHY** (purpose, business rationale, reasons for chosen implementation, spec references) and **non-obvious side effects**, avoiding redundant parameter/return type wrappers already covered by code signatures.

```rust
/// Spawns projectiles from the player's facing side so they never overlap
/// the player sprite on the first frame. Ref: docs/features/player-controls.md.
///
/// Side effects: Spawns entities via `Commands`; resets the player's shot cooldown.
pub fn shoot_chemical(...) {
    ...
}
```

Rules:
- Comments must be in **English**.
- Follow native language doc formatting (Rust doc comments `///`, module docs `//!`).
- Focus on business intent, problem being solved, reasons for going with a particular implementation, and references to change summary docs (`docs/features/*.md`).
- Document non-obvious side effects (entity spawning/despawning, resource mutation, file I/O).
- Do **not** use verbose XML wrapper tags (`<inputs-start>`, `<outputs-start>`) or redundant parameter/return type annotations when static type signatures make them self-evident.

---

## Architecture

Single binary crate; all systems are registered directly on the `App` in `src/main.rs` (no custom
plugins yet).

| Module | Responsibility |
|---|---|
| `src/main.rs` | App setup: window, startup `setup` system, system registration (`gameplay_systems`) |
| `src/camera.rs` | Pixel-perfect camera: fixed 320×240 view, integer zoom, letterbox viewport |
| `src/constants.rs` | Window/virtual resolution, physics (gravity, jump, speeds), sprite and projectile tuning |
| `src/movement.rs` | `Velocity` component and the generic `apply_velocity` integration system |
| `src/player.rs` | `Player` component, spawn, input movement, gravity, chemical throwing |
| `src/projectile.rs` | `ChemicalProjectile` component, rotation, off-screen cleanup |
| `src/enemy.rs` | `Enemy` component, spawn, movement |
| `src/background.rs` | `Background` component and spawn |

Assets:
- `assets/` — runtime assets loaded via `AssetServer` (`scientist.png`, `alien.png`, `bottle.png`, `levels/`).
- `graphics/` — source art and work files (sprite sheets, `prompts.md`); not loaded at runtime.

Tune gameplay values in `src/constants.rs` rather than inlining magic numbers in systems.

---

## Key Dependencies

| Crate | Purpose |
|---|---|
| `bevy` `0.20` | Game engine (ECS, rendering, input, assets, windowing) |

Bevy runs with a minimal, explicit feature list in `Cargo.toml` (2D sprites, PNG, keyboard,
desktop window). Add a feature only when the game starts to use it (for example `bevy_text`,
`bevy_audio`). The pixel-perfect camera is in-house (`src/camera.rs`), so Bevy upgrades have
no third-party plugin to wait for. Ref: `docs/features/bevy-upgrade.md`.

---

## Development Rules

- Language: **Rust only** — no other languages in the implementation.
- All changes must go through pull requests with at least one approval.
- **Git is read-only for agents.** Run only commands that do not change repository state:
  `git status`, `git diff`, `git log`, `git show`, `git branch` (listing only), `git blame`,
  and `git fetch` (it updates only remote-tracking refs such as `origin/main`, so agents can
  compare with `origin`).
  Never commit, amend, push, pull, merge, rebase, cherry-pick, reset, revert, stash,
  tag, stage or unstage (`git add`/`git restore --staged`), create, switch or delete branches
  (`git checkout`/`git switch`), or edit git config. The user does all commits, pushes and
  branches manually. If a skill or tool tells you to run one of these, skip that step and tell
  the user.
- Run `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test` before submitting changes.
- Do not skip pre-commit hooks or bypass signing.
- Do not add features beyond what is explicitly requested.
- Do not add error handling for scenarios that cannot happen.
- Use Context7 MCP to check docs and examples.

---

## Enforcement

Gates are described in `docs/features/quality-gates.md`. The lint policy is in `Cargo.toml`
`[lints]`, and the toolchain is pinned in `rust-toolchain.toml`. Do not restate lint rules here.

- **pre-commit** (`.githooks/`): fmt and clippy. **pre-push**: tests/coverage (report-only,
  no floor until tests exist) and an advisory `cargo audit`.
- **Claude Code Stop hook** (`.claude/settings.json` → `.agent-hooks/rust-lint.sh`): fmt and
  clippy at the end of each turn. It has a loop guard, so it blocks only once per turn.
- **CI** (`.github/workflows/ci.yml`): every gate, and `cargo audit` blocks.
- One-time activation (the user runs this, because agents do not edit git config):
  `git config core.hooksPath .githooks`
- Next ratchet: when tests exist, add `--fail-under-lines` to pre-push and CI with the
  same value. After the warn-tier backlog is cleared, promote those lints to deny.

---

## Building in a Docker Sandbox

A new sandbox has no Rust toolchain and no usable build cache. Set it up once:

```bash
sudo apt-get update && sudo apt-get install -y build-essential pkg-config \
  libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
curl -sSf https://sh.rustup.rs -o "$TMPDIR/rustup.sh" \
  && sh "$TMPDIR/rustup.sh" -y --profile minimal --component rustfmt,clippy
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> /etc/sandbox-persistent.sh
cat >> /etc/sandbox-persistent.sh <<'EOF'
# Sandbox-only Cargo build cache: <cargo workspace root>/target-sandbox.
# Exported (not a cargo() wrapper) so /bin/sh git hooks and cargo plugins inherit it.
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
  __sc_d=$PWD; __sc_crate=; __sc_ws=
  while :; do
    if [ -f "$__sc_d/Cargo.toml" ]; then
      [ -z "$__sc_crate" ] && __sc_crate=$__sc_d
      grep -qs '^\[workspace\]' "$__sc_d/Cargo.toml" && __sc_ws=$__sc_d
    fi
    [ "$__sc_d" = / ] || [ -z "$__sc_d" ] && break
    __sc_d=${__sc_d%/*}; [ -z "$__sc_d" ] && __sc_d=/
  done
  __sc_root=${__sc_ws:-$__sc_crate}
  [ -n "$__sc_root" ] && export CARGO_TARGET_DIR="$__sc_root/target-sandbox"
  unset __sc_d __sc_crate __sc_ws __sc_root
fi
EOF
```

- `/target-sandbox` must be listed in `.gitignore`.
- **Never build into the shared `target/`.** In direct workspace mode `target/` is the host's own
  directory. Host and sandbox use different Cargo registry paths, which are part of every
  dependency's hash, so neither side reuses the other's artifacts and they rebuild over each other.
  `target-sandbox/` is on the host mount, so it survives sandbox recreation; `~/.cargo` and
  `~/.rustup` do not — reinstall them.
- **Why not simpler forms:** a relative `CARGO_TARGET_DIR=target-sandbox` resolves against the
  current directory (running from `src/` creates `src/target-sandbox`), and a `cargo()` shell
  function is not seen by `#!/bin/sh` git hooks.
- **The first build is slow** (Bevy pulls in hundreds of crates and dependencies build at
  `opt-level = 3`); later builds take seconds. Run long builds with `run_in_background` and wait
  for the completion notice instead of polling.
- If a shell started right after setup cannot find `cargo`, prefix the command with
  `export PATH="$HOME/.cargo/bin:$PATH"`.

---

## Reference Files

- `README.md` — project intro and build prerequisites
- `graphics/prompts.md` — prompts used to generate the sprite art
