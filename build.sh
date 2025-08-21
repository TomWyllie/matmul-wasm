RUSTFLAGS="--cfg getrandom_backend=\"wasm_js\"" wasm-pack build --dev --target web --out-name matmul
