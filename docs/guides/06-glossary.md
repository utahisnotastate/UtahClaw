# 6. Glossary

Short definitions for words you will see in UtahClaw docs.

## Assistant / AI assistant

A program that accepts language input and returns language output. UtahClaw’s assistant logic lives in Rust code (`AmbientAssistant`).

## Binary

A compiled program file your operating system can run directly (for example `utahclaw.exe` on Windows).

## Brain file (`.utah`)

UtahClaw’s on-disk memory container. It is **not** meant to be edited by hand.

## Build

Turning source code into a runnable program. In Rust, `cargo build` does this.

## Candle

A Rust machine learning framework used here for tensors and future local model inference.

## Cargo

Rust’s package manager and build tool. You run `cargo build` and `cargo run`.

## Core Directive Update

A phrase you type at the start of a line to change UtahClaw’s persona text without editing config files.

## Crate

Rust’s word for a package or library unit.

## Kernel (software sense)

A small **core** that other features attach to—not “Linux kernel,” but the same idea: minimal center, clear boundaries.

## Local / on-device

Running on **your** computer, not necessarily in “the cloud.” (You can still choose cloud models later; UtahClaw’s architecture nudges toward local files and local inference.)

## Memory (UtahClaw sense)

In this project’s first iteration, “memory” means **folding** new text-derived vectors into a tensor and saving it. It is not guaranteed semantic recall.

## Persona

The assistant’s instructions describing tone, role, and constraints.

## Placeholder response

A simple canned answer used until a real language model is connected.

## REPL

“Read, eval, print loop”: a program that waits for you to type a line, responds, and repeats.

## Rust

A programming language focused on reliability and performance. UtahClaw is written in Rust.

## Terminal / shell / command line

A text window where you type commands to your computer.

## Tensor

A grid of numbers used in modern ML. UtahClaw keeps a small tensor as part of its memory experiment.

## Toolchain

The set of programs used to build software—for Rust, mainly `rustc` and `cargo`.

---

Back to [documentation index](../README.md).
