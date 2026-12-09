---
name: clone-debug-plan
description: >-
  Diagnoses CodeCrafters git clone bugs in plan mode without editing code.
  Runs ./your_program.sh clone https://github.com/codecrafters-io/git-sample-1 testdir and inspects
  GET refs / POST git-upload-pack responses. Use when debugging clone, upload-pack,
  pack responses that look like HTML, or when the user asks to find clone bugs
  without changing code.
disable-model-invocation: true
---

# Clone debug (plan mode only)

## Hard rules

- Stay in plan mode for the whole workflow.
- Do not modify code, configs, or create commits.
- Do not implement fixes. Only find and explain bugs; update the plan if needed.

## Command

From the repo root, run exactly:

```sh
./your_program.sh clone https://github.com/codecrafters-io/git-sample-1 testdir
```

Use this as the reproduction command. Do not substitute another URL unless the user gives one.

## Workflow

1. Read `src/clone.rs` and the `clone` branch in `src/main.rs`.
2. Run the command above; capture stdout/stderr and note whether the body looks like pack data or HTML.
3. Compare request URLs and headers to Git Smart HTTP:
   - GET `{url}/info/refs?service=git-upload-pack`
   - POST `{url}/git-upload-pack` with `Content-Type: application/x-git-upload-pack-request`
4. Report concrete bugs (wrong path, wrong object type, pkt-line, parsing) with file/line and a short example of expected vs actual.
5. If a plan already exists, update it; otherwise create/update a plan. Do not start coding.
