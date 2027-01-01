# Contributing

Thanks for having a look! What the editor knows about your program comes from [snacc](https://github.com/snacc-lang/snacc) itself, so a wrong mistake or a missing completion belongs there. The grammar comes from [tree-sitter-snacc](https://github.com/snacc-lang/tree-sitter-snacc). This repository has the part around them.

```sh
cargo test                                          # fetches the pinned grammar and tries every query
SNACC_EXAMPLES=../snacc/examples cargo test -- --ignored
cargo build --target wasm32-wasip2
```

To take a newer grammar, change `commit` in `extension.toml` and run the tests.
