# SigmaOS-sys-declare

**Declarative system configuration with diff-and-apply semantics.**

Describe the desired state of every SigmaOS component in a `SystemSpec`.
The engine diffs against the current state and produces a minimal `DiffPlan`.
Only the deltas are applied — idempotent, atomic, and rollback-safe.

## Workflow

1. Write a `SystemSpec` (TOML/JSON or programmatically).
2. Call `diff(current, desired)` → `DiffPlan`.
3. Apply each `Change` in order.

## See Also

- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback)
- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system)
- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core)
