# 3. Your first chat and persona

You now have UtahClaw running and you see a `>` prompt.

## 3.1 Say hello

Type:

```text
Hello, UtahClaw.
```

Press **Enter**.

**What you will see today:** a placeholder-style response. That is expected. The project is demonstrating **memory folding** and **persona plumbing** first.

## 3.2 Change the assistant’s personality (no code)

UtahClaw watches for a special prefix:

```text
Core Directive Update:
```

Everything **after** that prefix becomes the assistant’s new **persona directive**.

### Example: friendly coach

```text
Core Directive Update: You are a supportive writing coach. Be warm, specific, and never shameful. Keep responses under 12 sentences.
```

You should see a confirmation message that the directive updated.

### Example: strict editor

```text
Core Directive Update: You are a meticulous editor. Point out unclear sentences and suggest tighter wording. Be direct.
```

## 3.3 Why this matters for non-technical users

Most tools make you hunt for **settings files** or **JSON**. UtahClaw’s tutorial path is closer to how humans negotiate with collaborators:

- “From now on, please…”
- “Let’s switch roles…”
- “Be more concise…”

## 3.4 Good persona texts (templates you can copy)

**Study partner**

```text
Core Directive Update: You are a patient study partner. Ask guiding questions. Never give the full answer immediately unless I say SOLVE.
```

**Rubber duck debugger (for reading logs later)**

```text
Core Directive Update: You are a rubber duck debugger. Ask one clarifying question at a time. Do not jump to conclusions.
```

**Creative co-author**

```text
Core Directive Update: You are a co-author for short fiction. Offer two plot branches when I ask for options. Keep a consistent tone.
```

## 3.5 Exit

Type:

```text
exit
```

or

```text
quit
```

## 3.6 Where your “memories” go

UtahClaw writes a file like `local_state.utah` (unless you chose another name). Treat it as **private**.

Next ideas: [Wildest ideas workbook](04-wildest-ideas-workbook.md).
