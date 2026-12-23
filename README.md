# SigmaOS-sys-declare

**Declarative system configuration with diff-and-apply semantics.**

Describe the desired state of every SigmaOS component in a `SystemSpec`.
The engine diffs against the current state and produces a minimal `DiffPlan`.
Only the deltas are applied — idempotent, atomic, and rollback-safe.

## Workflow

1. Write a `SystemSpec` (TOML/JSON or programmatically).
2. Call `diff(current, desired)` → `DiffPlan`.
3. Apply each `Change` in order.


## Commands

```sh
usage: sigma-declare <command> [args]
commands:
  add <name> <version> [enabled] [key=value...]
  remove <name>
  list
  get <name>
  validate <name>
  diff <desired-spec.json>      show changes needed to reach desired state
  apply <desired-spec.json>     apply the diff to current state
```

Run `sigma-declare --help` (or with no arguments) for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure
- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system
- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — Package format core — name/version validation, dependency parsing, version-constraint matching
