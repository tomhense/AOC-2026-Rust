# Advent of Code 2025 (Rust)

## Run as WebAssembly with WASI

This is a command-line program. Build it for WASI and run it with a WASI runtime such as Wasmtime.
The program reads its puzzle inputs from `inputs/`, so grant the runtime access to the project
directory when running it.

Install the Rust target and Wasmtime, then from the project root run:

```sh
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1 --release
wasmtime --dir . target/wasm32-wasip1/release/AOC-2025-Rust.wasm
```

`--dir .` preopens the current directory to the WebAssembly program, allowing its existing
`inputs/day_*/input.txt` reads to work. Run the command from the project root so those paths resolve.

To build a debug module, omit `--release` from both the Cargo build and module path.

## Run in a browser

The browser runner uses `wasm32-unknown-unknown` and `wasm-bindgen`. The checked-in inputs for
the implemented days are embedded into the WebAssembly build, then loaded automatically by the
page. You can edit the input in the page to try other cases.

Install the WebAssembly target and `wasm-pack`, then from the project root run:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
wasm-pack build --target web --out-dir web/pkg --release
python3 -m http.server 8000 --directory web
```

Open <http://localhost:8000> in a browser. Rebuild with `wasm-pack build` after changing Rust code
or any of the embedded input files.
