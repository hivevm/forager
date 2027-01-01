# IR-c-ports-in-one-crate names `scripts/check-toolchain.sh`, which is gone

**Observed:** The branch of #253 dissolved `scripts/check-toolchain.sh` into a `[[check]]` table per
step (OPS-toolchain-steps-as-check-tables). The accepted
[IR-c-ports-in-one-crate](../adr/IR-c-ports-in-one-crate.md) still calls `scripts/check-rust.sh` a
step of that script, in its *Context* and its *Enforcement*. What it decides holds:
`scripts/check-rust.sh` runs clippy, now by a table of its own. The record does not edit an
accepted ADR
([NUC-decisions-are-proposed-then-accepted §6](../adr/NUC-decisions-are-proposed-then-accepted.md)).

**Where:** lines 15 and 221 of the ADR. Its next successor, or a normalization, names the table.
