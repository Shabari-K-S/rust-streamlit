# Rust-Streamlit

A lightweight Streamlit-inspired UI builder for Rust, powered by **Axum**, with a simple widget API (title/markdown/inputs/buttons) and a callback-based compute endpoint.

## Features

- Streamlit-like builder API (`StreamlitApp`) to compose UI elements (title, headers, markdown, code, LaTeX, widgets).  
- Built-in `/api/calculate` endpoint that sends widget values to a Rust callback (`on_calculate`).  
- Static asset serving for templates/styles via `tower-http` `ServeDir`.
- KaTeX auto-render support in the HTML template for LaTeX display.

## Project structure

- `src/lib.rs` — Core `StreamlitApp` library and Axum router setup.
- `examples/app.rs` — Example app showing most components and `on_calculate` usage.
- `src/templates/index.html` — Main HTML template (loads CSS + KaTeX).
- `src/templates/style.css` — Styling (dark/light theme, widgets, metrics UI).
- `src/main.rs` — A minimal Axum example app (separate from the library-style approach).

## Getting started

### Prerequisites
- Rust (stable) + Cargo installed.

### Run the example app

```
cargo run --example app
```

Then open:

- http://127.0.0.1:3000

The server is typically started using Axum’s `axum::serve` with a `tokio::net::TcpListener`.

## Usage

Create an app with UI elements and a compute callback:

```rust
use rust_streamlit::StreamlitApp;

#[tokio::main]
async fn main() {
    let mut app = StreamlitApp::new("My Data App");

    app.title("Welcome");
    app.markdown("This is **bold** and this is *italic* text with `code`.");
    app.number_input("Enter a number", 10.0);
    app.text_input("Your name", "World");
    app.button("Calculate");

    app.on_calculate(|values| {
        let mut results = Vec::new();

        if let Some(num_str) = values.get("input_0") {
            if let Ok(num) = num_str.parse::<f64>() {
                results.push(("Doubled".to_string(), (num * 2.0).to_string()));
            }
        }

        if let Some(name) = values.get("input_1") {
            results.push(("Greeting".to_string(), format!("Hello, {}!", name)));
        }

        results
    });

    app.run(3000).await;
}
```

## How it works

- The UI is rendered as HTML by converting `Element` definitions into HTML fragments and injecting them into `src/templates/index.html`.  
- When the user clicks **Calculate**, the browser collects all widget values (`input_*`) and sends them to `/api/calculate` as an encoded JSON string.  
- The server parses the values into a `HashMap<String, String>` and passes it into the `on_calculate` callback, returning results as a list of `(key, value)` pairs.  
- LaTeX expressions are rendered on the client side using KaTeX auto-render.

## Static files

Static assets are served from `src/templates` under the `/static` path using `tower_http::services::ServeDir`.