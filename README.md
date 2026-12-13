# egglog-demo

This repository contains the web demo for [egglog](https://github.com/egraphs-good/egglog), a e-graph library for equality saturation and term rewriting. The web demo allows users to interactively run and visualize egglog programs in the browser.

## Features

- Run egglog programs in your browser
- Visualize e-graphs and outputs interactively
- No server required—everything runs client-side via WebAssembly

## Building and Running Locally

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/)

### Steps

1. **Clone the repository** (if you haven’t already):

   ```fish
   git clone https://github.com/egraphs-good/egglog-demo.git
   cd egglog-demo
   ```

2. **Install wasm-pack** (if not already installed):

   ```fish
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
   ```

3. **Build the WebAssembly package and copy static files:**

   ```fish
   make
   ```

   This will generate the necessary `.wasm` and JS files in the `pkg/` directory and copy everything to `dist/`.

   An older checkout may still pin outdated egglog revisions in the ignored `Cargo.lock`. If the build reports that `with_proofs_enabled` is private or examples are stale, run `cargo update` and then `make` again.

4. **Serve the static files:**

   ```fish
   make serve
   ```

   This builds, then serves `dist/` with Python. Open [http://localhost:8080](http://localhost:8080) in your browser (`make serve PORT=8000` picks another port). Any static file server for `dist/` works too.

## Repository Structure

- `src/` — Rust source code for the WebAssembly module
- `static/` — Static files for the web demo (HTML, JS, CSS)
- `examples.py` — Script to bundle example `.egg` files as JSON for the demo
- `tutorial-upstream/` — Local clone of the upstream [egglog tutorial](https://github.com/egraphs-good/egglog-tutorial) repo (ignored by git)

## Examples

The web demo loads its example programs from the `tests` directories of the upstream [egglog](https://github.com/egraphs-good/egglog), [egglog-experimental](https://github.com/egraphs-good/egglog-experimental), and [egglog tutorial](https://github.com/egraphs-good/egglog-tutorial) projects. These are automatically downloaded and bundled into a JSON file (`static/examples.json`) by running:

```fish
make static/examples.json
```

Examples in a `proofs` subdirectory (e.g. egglog's `tests/web-demo/proofs/`) are listed under "Proofs" in the dropdown and turn on proof mode by default. If you want to add or update examples, edit them in the upstream repos and re-run the above command.

In proof mode, each proof printed by `prove` is shown with egglog's interactive proof viewer. The wasm module hands the page the viewer from the egglog it runs (`egglog::proof::VIEWER_JS`), so it always matches the proofs.

Every night the site is rebuilt on Github Actions and the examples are pulled in.

## License

This project is licensed under the MIT License.
