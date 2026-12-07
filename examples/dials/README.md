# Dial files for `growth`

Each file is one run: an optional `name`, `dials` at birth (any subset;
the rest take today's defaults) and `changes` made mid-life. See
[docs/dials](../../docs/dials/README.md).

```sh
cargo run --release --bin growth -- --dials examples/dials/harsh-later.json
```
