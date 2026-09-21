## Tests

### Integration tests structure (`tests/`)

Notes from working out how to organise `tests/` to mirror the `src/domain/...`
folder structure instead of dumping every integration test flat in `tests/`.

**Why `src/lib.rs` is required**

Integration test files under `tests/` are compiled as *separate crates* that
depend on your crate as an external library — they only see `pub` items
reachable from a *library* crate root. A binary-only crate (just `main.rs`)
has no library target to link against, so `tests/` can't `use` anything from
it. Fix: add `src/lib.rs` with `pub mod domain;`, and have `main.rs` do
`use martian_rover_rust::domain::...;` (the crate name comes from
`Cargo.toml`'s `[package] name`). `main.rs` becomes a thin entry point; the
library crate holds the real code and is what both `main.rs` and `tests/`
depend on. `lib.rs` isn't mandatory in general (a binary crate works fine on
its own) — it's only mandatory because something *external* (the tests)
needs to link against the code.

**Why `tests/` doesn't behave like `src/`**

Cargo auto-discovers *every* `.rs` file placed directly under `tests/` and
compiles each one as its own independent test binary (its own crate root).
Nested files (e.g. `tests/domain/services/foo.rs`) are invisible to this
auto-discovery — cargo won't even attempt to compile them unless they're
wired in via `mod` from a file that cargo does discover. There is no
cascading discovery for `tests/` the way there conceptually is for `src/`.

**Module resolution: root vs non-root files**

For any crate root (`main.rs`, `lib.rs`, or an integration test target's
entry file), its own filename is irrelevant to where its declared submodules
live — a root's `mod foo;` always resolves to `<root's directory>/foo.rs`,
never to `<root's directory>/<root's own name>/foo.rs`. The "name.rs` +
`name/` folder" convention only applies to *non-root* modules: a module's
own name becomes the folder namespace for *its* children, cascading down
(e.g. `domain.rs` → `domain/services.rs` → `domain/services/foo.rs`).
Confirmed by two different `E0583` errors while working this out: as soon
as `tests/domain.rs` was treated as a crate root, its `mod services;` looked
for `tests/services.rs` (sibling in `tests/`), not `tests/domain/services.rs`.

**The dual-discovery trap**

Wrapping everything under one root (`tests/integration_tests.rs` declaring
`pub mod domain;`) requires `domain.rs` to sit as a direct sibling in
`tests/` (per the rule above) — but that also makes cargo's auto-discovery
pick up `tests/domain.rs` *again*, as its own separate, broken test target
(broken because, compiled standalone, `domain.rs` is itself a root, so its
`mod services;` fails to find `tests/domain/services.rs`). Confirmed by
`cargo test --no-run` producing two failing targets: `integration_tests`
and `domain`.

**The fix: disable autodiscovery, declare the target explicitly**

In `Cargo.toml`:

```toml
[package]
autotests = false

[[test]]
name = "integration_tests"
path = "tests/integration_tests.rs"
```

`autotests = false` stops cargo from auto-discovering anything under
`tests/`; the explicit `[[test]]` entry is now the *only* test binary that
gets built. This is the standard "single integration-test binary" pattern
(faster than one binary per file, since each binary statically relinks the
whole crate) and lets `tests/` mirror `src/`'s folder structure freely.

**Final structure**

```
tests/
  integration_tests.rs              # sole entry point (autodiscovery-exempt)
    "pub mod domain;"
  domain.rs                         # "pub mod services;"
  domain/
    services.rs                     # "pub mod instruction_processor_test;"
    services/
      instruction_processor_test.rs # actual tests
```

Note `tests/src/` is not a real Cargo/Rust concept — only files placed
directly under `tests/` are auto-discovered as crate roots; a `src/` folder
nested in there has no special meaning to the build system.