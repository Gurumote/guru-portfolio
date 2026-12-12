# Guruprasad Mote — Rust + Leptos Portfolio

A responsive, dark technical portfolio built with Rust and Leptos (client-side rendering). The pixel-art developer scene is drawn with CSS, so there is no external avatar asset to manage.

## Requirements

- Rust stable (`rustup`)
- `wasm32-unknown-unknown` target
- Trunk

## Run locally

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```

The development server rebuilds when source files change.

## Production build

```bash
trunk build --release
```

Deploy the generated `dist/` directory to any static host (Cloudflare Pages, GitHub Pages, Netlify, or an ordinary web server). No backend process is required for this portfolio.

## Personalize before publishing

1. Confirm the project descriptions and contribution summaries are accurate and link each contribution to its exact pull request or issue.
2. Add a real contact email if you want an email link; none was inserted because an address was not provided.
3. Add a PDF resume to `public/resume.pdf` and a resume link if desired.
4. Replace the current LinkedIn URL if your public profile URL differs.
5. Add project screenshots or demos when available. The current project artwork is CSS illustration, not a screenshot of a running product.
6. Review the education and availability wording before publishing.

## Notes

- Rust + Leptos is used for the frontend; CSS provides layout and styling.
- This is intentionally static-first. Do not add a database, API server, authentication, or message queue to a portfolio unless a real feature requires one.
- Technology tags are descriptive, not skill ratings. Rust and AI infrastructure are identified as learning/exploration areas rather than professional claims.
# guru-portfolio
# guru-portfolio
