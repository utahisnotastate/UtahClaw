# Technical architecture and rationale

This document is for **engineers**, **security-minded reviewers**, and **technical founders** who need accurate mental models—not marketing.

## 1. Problem framing

### 1.1 What UtahClaw optimizes for

- **Deployability**: A Rust binary reduces “works on my machine” surface compared to interpreted stacks with many moving parts.
- **Operational simplicity**: No mandatory Redis/Chroma/Pinecone process for the demo kernel; state is a **file**.
- **Iterative steering**: Persona changes via **natural language** in-session (`Core Directive Update:`) instead of editing YAML in a second window.

### 1.2 What UtahClaw does not claim

- UtahClaw is **not** a drop-in replacement for a hosted frontier model.
- The current **reply generator** is a **stub**; real answers require wiring a Candle (or other) model and weights.
- The **memory mechanism** is a **folding tensor + serialization**, not a proven semantic retrieval system at scale.

## 2. Crate structure

```
utahclaw (lib)
├── core::ambient_runner::AmbientAssistant   # session + persona + inference hook
└── memory::holographic::HolographicBrain      # tensor state + .utah persistence

utahclaw (bin)
└── main.rs                                    # stdin REPL
```

### 2.1 `AmbientAssistant`

**Responsibilities**

- Owns a `HolographicBrain` and a `persona_directive` string.
- Parses **intent** for persona updates vs normal chat.
- Calls `generate_inference` (placeholder) for normal chat.
- After each meaningful turn, folds memory via `brain.absorb_memory`.

**Extension points**

- Replace `generate_inference` with Candle model forward pass + tokenizer.
- Add tool-calling, filesystem policies, or MCP-style adapters behind explicit interfaces.

### 2.2 `HolographicBrain`

**Responsibilities**

- Maintains an active `candle_core::Tensor` of shape `(1, 1024)`, `f32`.
- `absorb_memory`:
  1. `text_to_tensor` → embedding-like vector (see below).
  2. `broadcast_add` into `active_tensor`.
  3. `sync_to_disk` → atomic-ish rewrite of `.utah` file.

**On-disk format**

- Magic bytes: `UTAH\0` (5 bytes) for quick corruption checks.
- Payload: `bincode` serialization of `UtahDiskV1 { data: Vec<f32> }` with length `1024`.

**Embedding path today**

- `text_to_tensor` uses a **deterministic pseudo-embedding** (hash-mixing into 1024 floats, L2 normalized).
- **Why**: zero network fetch, reproducible tests, small binary, fast cold start.
- **Tradeoff**: not semantically meaningful like a trained encoder.

**Why not “O(1) semantic recall”**

True semantic search needs a representation where **distance correlates with meaning**. A single accumulated tensor updated only by addition does **not** magically provide that. Future directions include:

- Separate **embedding index** (still file-backed) with cosine search.
- Chunk store + rolling summaries.
- External store with explicit privacy policy.

## 3. Dependency stack

| Crate | Role |
|-------|------|
| `candle-core` | Tensors, device abstraction |
| `candle-nn` | Building blocks for neural nets (future) |
| `candle-transformers` | Transformer implementations (future local LLM) |
| `tokio` | Async runtime reserved for future IO (streams, sockets) |
| `serde` / `bincode` | Fast structured binary serialization |
| `log` / `env_logger` | Runtime diagnostics |
| `thiserror` | Library error ergonomics |

## 4. Threat model (minimal, but explicit)

- **Brain file is sensitive**: It contains folded representations of what you typed. Treat `.utah` like a **private diary file**.
- **No sandbox yet**: Anything you later add (file tools, shell, network) must be **permissioned deliberately**.
- **Stub inference**: Because no model is loaded, there is **no** model-based prompt injection surface yet—but there **will** be once you add LLMs.

## 5. Performance notes

- Debug builds are slow; ship with `--release`.
- First compile pulls Candle’s dependency graph; CI should cache `target/`.
- CPU-first default keeps onboarding predictable; GPU paths are a build-time concern for Candle.

## 6. Suggested integration order for production-minded forks

1. **Tokenizer + model load** in `generate_inference`.
2. **Prompt assembly**: system (persona) + optional memory snippets (not raw tensor—summaries or top-k chunks).
3. **Persistence policy**: when to rewrite `.utah`, max size, backup rotation.
4. **Tests**: golden tests for disk format versioning (`UtahDiskV2` migration path).

## 7. Versioning and compatibility

Bump `UtahDiskV1` carefully: add a **format version** field before you have users in the wild, or implement migration on load.

---

Back to [documentation index](../README.md) or [project README](../../README.md).
