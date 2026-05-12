# 2. Install and build (step-by-step)

This guide assumes you can **copy and paste** into a terminal. If any word is unfamiliar, see the [Glossary](06-glossary.md).

## 2.1 Install Rust (all platforms)

1. Open your browser and go to: https://rustup.rs/
2. Follow the installer’s instructions.
3. **Close and reopen** your terminal (important on Windows and macOS).
4. Check that it worked:

```bash
rustc --version
cargo --version
```

You should see version numbers, not “command not found.”

## 2.2 Get the UtahClaw code

### Option A: you already have the folder

If someone gave you `UtahClaw` on disk, open a terminal **inside that folder**.

### Option B: git clone (if the project is online)

```bash
git clone <YOUR_REPO_URL>
cd UtahClaw
```

Replace `<YOUR_REPO_URL>` with the real URL.

## 2.3 Build UtahClaw

In the `UtahClaw` folder:

```bash
cargo build --release
```

**First time notes**

- The first build can take **several minutes** because it downloads and compiles dependencies. That is normal.
- You need **internet** for the first build. Later builds are mostly offline.

## 2.4 Run UtahClaw

```bash
cargo run --release
```

### Windows (PowerShell) tips

- Use the same commands above if `cargo` is in your PATH.
- If the terminal says `cargo` is not recognized, Rust is not installed correctly or the terminal was not restarted after install.

### macOS / Linux tips

- If you see permission errors, you probably are not in the project folder. Run `pwd` and confirm you see `UtahClaw` in the path.

## 2.5 Optional: pick a brain file name

By default UtahClaw uses `local_state.utah` in the current folder. You can choose another file:

```bash
cargo run --release -- my_brain.utah
```

That is useful if you want **separate projects** (novel vs work notes) without mixing memories.

## 2.6 Success checklist

You succeeded if:

- `cargo build --release` finishes without errors.
- `cargo run --release` shows a prompt like `>` and waits for your typing.

Next: [Your first chat and persona](03-first-chat-and-persona.md).

## 2.7 If you are stuck

Go to [Troubleshooting](05-when-things-go-wrong.md).
