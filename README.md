# Ferri PDF

Ferri PDF turns HTML and CSS into printable PDFs in pure Rust. It needs no browser engine and doesn't run scripts in your HTML. Use print CSS for page breaks, running headers, footnotes and page numbers.

[Documentation](https://ahg.dev/docs/ferri-pdf/) · [Guides](https://ahg.dev/docs/ferri-pdf/guides/) · [Examples](https://ahg.dev/docs/ferri-pdf/examples/) · [API reference](https://ahg.dev/docs/ferri-pdf/api/)

## Command line

Install with Rust 1.97 or later and render an HTML file.

```sh
cargo install ferri-pdf
ferri-pdf input.html output.pdf
```

Use `-` for stdin or stdout. See the [CLI reference](https://ahg.dev/docs/ferri-pdf/api/cli/) for templates, multiple inputs and other options.

## Library

| Runtime | Install |
| --- | --- |
| [Rust 1.97+](https://ahg.dev/docs/ferri-pdf/api/rust/) | `cargo add ferri-pdf` |
| [Python 3.10+](https://ahg.dev/docs/ferri-pdf/api/python/) | `python -m pip install ferri-pdf` |
| [Browsers and Node.js 18+](https://ahg.dev/docs/ferri-pdf/api/javascript/) | `npm install ferri-pdf` |

```rust
use ferri_pdf::{RenderOptions, render_html};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = render_html("<h1>Hello</h1>", &RenderOptions::default())?;
    std::fs::write("hello.pdf", output.pdf)?;
    Ok(())
}
```

Set a [resource base](https://ahg.dev/docs/ferri-pdf/guides/resources/) for relative files. Check [diagnostics](https://ahg.dev/docs/ferri-pdf/api/diagnostics/) for missing assets and other warnings.

## Development

See [Build and test from source](https://ahg.dev/docs/ferri-pdf/project/development/) for the Rust, Python and WebAssembly toolchains.

## Licence

Ferri PDF is [MIT licensed](LICENSE). [Vendored dependencies](vendor/FORKS.md), SVG libraries, fonts and specification data retain their original licences.
