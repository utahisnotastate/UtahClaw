# UtahClaw

**UtahClaw** is a small **Rust** assistant **kernel**: one process, one optional **brain file** (`.utah`), and a path toward **local inference** with [Candle](https://github.com/huggingface/candle) (no Python runtime in the loop). Today it ships as a **library + terminal REPL** that demonstrates **intent-style persona updates** and a **folding memory tensor** persisted to disk.

This repository is for **builders**: people who want a **compiled**, **inspectable** foundation instead of a fragile stack of interpreters, YAML, and sidecar databases.

---

## Documentation map

**Non-technical readers:** start at the [Guides hub](docs/guides/README.md) (numbered path from “what is this?” to “wildest ideas”).

| Audience | Start here |
|----------|------------|
| **Guides hub (non-technical)** | [docs/guides/README.md](docs/guides/README.md) |
| **Everyone (plain language)** | [What you can do with UtahClaw right now](docs/guides/01-what-you-can-do.md) |
| **Non-technical: install & run** | [Install and build (step-by-step)](docs/guides/02-install-like-a-recipe.md) |
| **Non-technical: first chat** | [Your first chat and persona](docs/guides/03-first-chat-and-persona.md) |
| **Creative / ambitious users** | [Wildest ideas workbook](docs/guides/04-wildest-ideas-workbook.md) |
| **When something breaks** | [Troubleshooting](docs/guides/05-when-things-go-wrong.md) |
| **Words explained** | [Glossary](docs/guides/06-glossary.md) |
| **Engineers & researchers** | [Technical architecture & rationale](docs/technical/architecture.md) |
| **Full doc index** | [docs/README.md](docs/README.md) |
| **Contributing** | [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) |

---

## Why UtahClaw matters (short version)

Many “open assistant” projects treat the runtime like **plumbing**: Python versions, virtual environments, vector database services, and long setup guides. UtahClaw explores the opposite shape:

1. **Single compiled artifact** — Rust produces one binary (plus your data files). Distribution is “copy the executable,” not “recreate my ecosystem.”
2. **No separate memory server** — State lives in a **local `.utah` file** (a versioned binary blob), not a hosted vector DB you have to operate.
3. **Persona without config files** — You steer behavior with a **plain-language prefix** in chat (`Core Directive Update:`), which matches how humans actually iterate.

UtahClaw is **early**. It is honest scaffolding: **memory folding** and **disk persistence** are real; **full local LLM generation** is the next integration step (hooks are documented in code). See [Technical architecture](docs/technical/architecture.md) for precision.

---

## Quick start (technical)

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (`rustc`, `cargo`)

### Build

```bash
cargo build --release
```

### Run the REPL

```bash
cargo run --release
```

Optional: use a specific brain file path (default is `local_state.utah`):

```bash
cargo run --release -- path/to/my_brain.utah
```

### Use as a library

```toml
# In your crate's Cargo.toml (path or crates.io when published)
utahclaw = { path = "../UtahClaw" }
```

```rust
use utahclaw::AmbientAssistant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut a = AmbientAssistant::spawn("local_state.utah")?;
    let reply = a.process_intent("Hello!")?;
    println!("{reply}");
    Ok(())
}
```

### Logging

```bash
RUST_LOG=info cargo run --release
```

---

## How chatting works today

- **Normal message** — Processed through `AmbientAssistant::process_intent`; the reply is currently a **placeholder** that still **records** the turn into the brain file.
- **Persona update** — Send a line starting with `Core Directive Update:` followed by your instructions. The assistant stores the new directive and folds a short memory note.

Example:

```text
Core Directive Update: You are a patient tutor. Use simple words and ask one question at the end.
```

Exit the REPL with `exit`, `quit`, or end stdin.

---

## Repository layout

| Path | Role |
|------|------|
| `src/lib.rs` | Public exports (`AmbientAssistant`, `HolographicBrain`) |
| `src/core/ambient_runner.rs` | Assistant loop, persona, placeholder inference |
| `src/memory/holographic.rs` | Tensor “brain,” folding, `.utah` persistence |
| `src/main.rs` | CLI REPL |
| `docs/` | Guides (non-technical + technical) |

---

## Roadmap (honest)

- Wire **Candle transformer weights** into `generate_inference` for real local text generation.
- Replace or augment the **deterministic pseudo-embedding** with a real embedding model when you are ready to ship model files.
- Optional: GPU backends, packaging (`cargo dist`, MSI/AppImage), plugin ABI.

Details: [docs/technical/architecture.md](docs/technical/architecture.md).

---

## License

Dual-licensed under **MIT OR Apache-2.0** (see `Cargo.toml`). Add full `LICENSE-MIT` / `LICENSE-APACHE` files if you distribute publicly.

---

## Contributing

Issues and PRs welcome. Keep changes **focused** and **documented** in `docs/` when behavior or install steps change.

If you only read one more file: pick [Wildest ideas workbook](docs/guides/04-wildest-ideas-workbook.md) for creativity, or [Architecture](docs/technical/architecture.md) for depth.
