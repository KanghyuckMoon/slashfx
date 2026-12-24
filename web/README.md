# Playground

**Open it: <https://moonswork.stream/slash-lab/>**

The generator compiled for the browser, with sliders. Nothing is sent anywhere: all drawing happens on your machine.

```
rustup target add wasm32-unknown-unknown
cd web/wasm
cargo build --release
cp target/wasm32-unknown-unknown/release/slashfx_web.wasm ../slashfx.wasm
```

Then serve the `web` folder with any static file server and open it, for example `npx serve web`.
The four files `index.html`, `app.js`, `worker.js` and `slashfx.wasm` are the whole site.
