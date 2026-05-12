# 5. When things go wrong

## 5.1 `cargo` is not recognized

**Symptoms:** `cargo: command not found` (macOS/Linux) or similar on Windows.

**Fix**

1. Install Rust from https://rustup.rs/
2. Restart the terminal completely.
3. On Windows, confirm `cargo` exists in `%USERPROFILE%\.cargo\bin`.

## 5.2 Build takes forever

**Symptoms:** first build downloads many crates and compiles for a long time.

**Why:** UtahClaw depends on Candle and supporting libraries. The first compile is the heavy one.

**Fix**

- Wait. Grab tea.
- Use `cargo build --release` only when you want speed at runtime; `cargo build` is fine while iterating.

## 5.3 Windows linker errors (MSVC)

**Symptoms:** errors mentioning `link.exe` or MSVC tools.

**Fix**

- Install **Visual Studio Build Tools** with C++ workload, or install Visual Studio Community with desktop development for C++.
- Rustup may prompt you to install prerequisites—say yes.

## 5.4 “corrupt brain file” or strange crashes after editing `.utah`

**Symptoms:** errors referencing corrupt brain / decode failures.

**Why:** `.utah` is a **binary** file, not a text file. If it is opened in Notepad and saved, it can break.

**Fix**

1. Stop UtahClaw.
2. Rename the broken file (keep a backup if you want).
3. Start again so UtahClaw creates a fresh brain file.

## 5.5 Blank line does nothing

**Symptoms:** pressing Enter on an empty line returns to prompt.

**Why:** intentional; empty input is ignored.

## 5.6 I updated persona but answers still look “placeholder”

**Why:** the model-backed reply path is not wired in the default build yet.

**What still works**

- Persona string updates for future use.
- Memory folding into `.utah` for persistence experiments.

**Technical next step:** see [Architecture](../technical/architecture.md).

## 5.7 I want a graphical window

UtahClaw’s tutorial path is a **terminal REPL**. A GUI would be a separate project (or a wrapper).

## 5.8 Antivirus blocked the binary

Some antivirus tools flag fresh locally-built executables.

**Mitigations**

- Build from source yourself (you already trust your toolchain).
- Sign binaries when distributing (Windows code signing, macOS notarization).

## 5.9 Still stuck

Collect these four lines and open an issue (or ask a maintainer):

```bash
rustc --version
cargo --version
uname -a
cargo build --release
```

On Windows, replace `uname -a` with `systeminfo | findstr /B /C:"OS Name"` or describe your OS version.

Back to [Guides index](../README.md).
