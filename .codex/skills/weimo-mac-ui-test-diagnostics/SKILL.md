---
name: weimo-mac-ui-test-diagnostics
description: Diagnose command-line macOS UI test failures in `weimo-mac`, especially when `xcodebuild test` for `WeimoMacUITests` exits before any test case starts. Use when Codex sees `WeimoMacUITests-Runner.app` failures such as `Early unexpected exit`, `operation never finished bootstrapping`, `Test crashed with signal kill before establishing connection`, `AppleSystemPolicy: Security policy would not allow process`, `CSSMERR_TP_NOT_TRUSTED`, `com.apple.testmanagerd.control ... Sandbox restriction`, or suspicious `DerivedData` permission residue while running UI tests from the terminal.
---

# Weimo Mac UI Test Diagnostics

## Overview

Diagnose `weimo-mac` macOS UI tests that are run from the command line. Separate infrastructure failures from business-logic failures first, then inspect sandboxing, runner trust, `xcresult` diagnostics, system logs, and `DerivedData` state in that order.

## Quick Triage

1. Check whether the runner exited before any test case executed.
   Treat `Early unexpected exit`, `operation never finished bootstrapping`, and `Test crashed with signal kill before establishing connection` as infrastructure failures.
2. Check whether the command was run inside the sandbox.
   If logs mention `com.apple.testmanagerd.control ... Sandbox restriction`, rerun outside the sandbox before deeper analysis.
3. Check whether macOS security policy rejected the runner.
   If the system log shows `AppleSystemPolicy: Security policy would not allow process` or `codesign --verify` returns `CSSMERR_TP_NOT_TRUSTED`, treat signing trust as the primary root cause.
4. Check whether `DerivedData` issues are only secondary noise.
   A fresh `-derivedDataPath` can clear stale permission residue such as `CreateUniversalBinary ... Operation not permitted`, but it does not fix an untrusted runner.

## Workflow

### Reproduce Cleanly

Run the UI tests outside the sandbox when XCTest infrastructure access may be blocked. Prefer a fresh `-derivedDataPath` if previous attempts mixed different signing modes.

### Export Diagnostics

When the runner dies before establishing the test session, export diagnostics from the `.xcresult` bundle instead of relying on the last terminal lines. Inspect:

- `Session-WeimoMacUITests-*.log`
- `testmanagerd.log`
- `test-session-systemlogs-*.logarchive`

### Read System Logs

Use `log show --archive ...` against the exported `logarchive` to confirm whether `WeimoMacUITests-Runner` was spawned and then rejected by `AppleSystemPolicy`.

### Verify Signing

Inspect `WeimoMacUITests-Runner.app` and `WeimoMacUITests.xctest` with `codesign -dv`, then run `codesign --verify --deep --strict --verbose=2`. Treat `CSSMERR_TP_NOT_TRUSTED` as a signing or trust problem, not a UI interaction bug.

## Decision Rules

- Do not start by changing UI assertions or interaction code when the runner never established a test connection.
- Do not treat `CODE_SIGNING_ALLOWED=NO` as a stable long-term strategy for `weimo-mac` macOS UI tests.
- Do use a fresh `DerivedData` path to remove artifact contamination, but explain clearly that it will not solve a runner trust failure.
- Do prioritize getting `WeimoMacUITests-Runner.app` signed with a trusted identity if command-line UI testing must be reliable.

## Reference

Read [references/cli-ui-test-troubleshooting.md](references/cli-ui-test-troubleshooting.md) for the full diagnostic commands, typical log signatures, and project-specific conclusions that motivated this workflow.
