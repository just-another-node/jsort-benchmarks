# jsort Benchmarks

This profile is purely for running benchmarks of the sorting algorithms in the [jsort](https://crates.io/crates/jsort) crate.

## How it works

Run the benchmarks using `cargo run`. This runs using the dev profile which has been setup to match the release profile by default (so that no --release arg has to be passed). The default profile is:

```toml
[profile.dev]
opt-level = 3
debug = false
split-debuginfo = '...'  # Platform-specific.
strip = "none"
debug-assertions = false
overflow-checks = false
lto = false
panic = 'unwind'
incremental = false
codegen-units = 16
rpath = false
```

All sorting algorithms are run in ascending order by default. They are run 20 times each for 5 different data lengths:

- 10 items,
- 100 items,
- 1,000 items,
- 10,000 items,
- 100,000 items

After the 20 rounds have finished, the times for each data length are averaged out to find the final speed.

The test data used is `Vec<TestStruct>`:

```rust
pub struct TestStruct {
    pub age: u32,
    name: &'static str,
}
```

The data is randomised on each round.
