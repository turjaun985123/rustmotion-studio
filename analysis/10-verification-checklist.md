# Verification Checklist

These are commands to run later in CI or by the user. They were **not executed locally** after the instruction to stop local runs.

## Baseline

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p rm-cli
```

## Examples

```sh
./target/release/rustmotion validate projects/examples/spinning-cube
./target/release/rustmotion render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube --force-fallback-adapter
./target/release/rustmotion verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360

./target/release/rustmotion validate projects/examples/character-walk
./target/release/rustmotion render projects/examples/character-walk \
  --frames 0-89 --output output/character-walk --force-fallback-adapter
./target/release/rustmotion verify-frames output/character-walk \
  --expect-count 90 --width 640 --height 360

./target/release/rustmotion validate projects/examples/fox-dialogue
./target/release/rustmotion export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard --force-fallback-adapter
```

## Distributed

```sh
./target/release/rustmotion plan projects/examples/fox-dialogue \
  --chunk-size 60 --output plan.json
./target/release/rustmotion render-chunk projects/examples/fox-dialogue \
  --plan plan.json --chunk 0 --output chunks/chunk-0 --force-fallback-adapter
./target/release/rustmotion assemble projects/examples/fox-dialogue \
  --plan plan.json --chunks chunks --output final.mp4
```

## Editor

```sh
cd editor
npm ci
npm run typecheck
npm test
npm run build
```

## Future MCP gate

```sh
cargo run --release -p rm-mcp
```

Then drive a real MCP client through:

1. initialize,
2. open `fox-dialogue`,
3. inspect state,
4. apply one edit,
5. render frame 90,
6. undo,
7. export MP4,
8. read the manifest.

Gate passes only if the editor sees the same state and the manifest verifies.
