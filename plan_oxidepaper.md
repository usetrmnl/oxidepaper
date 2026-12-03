**Requirements**

**Scope**

Replace the welcome screen with three empty Inertia React pages in a shared, full-width top-navigation layout:
- Dashboard at `/`, with a grid icon.
- Devices at `/devices`.
- Plugins & Recipes at `/plugins-recipes`, with a puzzle-piece icon.

Navigation uses Inertia visits, indicates the active page, and remains usable on narrow screens. The header persists across page changes; the existing error page remains separate. Install Flux React and `epaper-pipeline`; install the framework-independent `trmnl` crate if it compiles with this Laravel for Rust application. Device management, plugin functionality, and image processing are out of scope.

**Technical Design**

**Approach**

- Follow the [Flux React Inertia installation guide](https://fluxui.dev/react/docs/installation): install `@fluxui-dev/react`, import its CSS and dark variant, wrap the existing Inertia app with `FluxProvider` from `@fluxui-dev/react/inertia` using `withApp`, and add its documented early dark-mode script to the HTML head. Preserve existing `serverHead` and development reload behavior.
- Use a shared Inertia persistent layout for the three application pages. Build its responsive full-width header with Flux navigation and Inertia-aware links. Use Heroicons' current grid equivalent `Squares2X2Icon`, `PuzzlePieceIcon`, and a suitable device icon; mark decorative icons appropriately and expose the current page accessibly.
- Follow `welcome::show`'s `laravel::inertia::render` pattern for routes. Keep page contents limited to headings/placeholders and use `Error.tsx` independently.
- Add `epaper-pipeline` to Cargo. Its `magick_rust` dependency requires ImageMagick 7 development libraries, `pkg-config`, and Clang; document build prerequisites and validate an actual build. The local tools appear available but have not yet been tested with the crate.
- `trmnl` 0.1.0 has no default framework-specific features; its Axum helpers are optional, not Laravel integration. Add its core without optional features if Cargo resolution and a project build succeed; otherwise document the concrete incompatibility without claiming Laravel integration.

**Files**

- Modify `Cargo.toml`, `Cargo.lock`, and `README.md` for crate installation, prerequisites, and the compatibility result.
- Modify `package.json`, `package-lock.json`, `resources/css/app.css`, `resources/js/app.tsx`, and `resources/views/app.html` for Flux and Heroicons setup.
- Add `resources/js/layouts/AppLayout.tsx` and `resources/js/pages/{Dashboard,Devices,PluginsRecipes}.tsx`.
- Replace `src/http/handlers/welcome.rs` with handlers for the three pages; update `src/http/handlers/mod.rs` and `src/routes/web.rs`.
- Remove `resources/js/pages/Welcome.tsx` and its welcome-only terrain and image assets. Remove obsolete WebGPU dependencies, Vite plugin configuration, and TypeScript types if no other consumers remain.
- Replace `tests/welcome.rs` with route tests for the three pages.

**Architecture**

```mermaid
graph LR
Browser --> Routes[Laravel routes]
Routes --> Pages[Inertia pages]
Pages --> Layout[Persistent layout]
Layout --> Header[Flux navigation]
Header --> Browser
```

**Testing**

**Validation**

- Extend the Laravel application tests to check each route succeeds and returns the expected Inertia component; retain existing API and error behavior.
- Run `cargo test`, `npm run types:check`, `npm run check`, and `npm run build:ssr`; report native dependency or compatibility failures rather than masking them.
- Where browser automation is available, check direct page loads, navigation and active states, narrow-screen usability, keyboard access, persistent-header behavior, and error-page isolation.

**Delivery Steps**

**Step 1: Install and verify Rust dependencies**

The requested e-paper dependency is installed and `trmnl` compatibility is established.
- Add `epaper-pipeline` and update `Cargo.lock`.
- Check whether `trmnl` core builds with Laravel for Rust; add it without Axum features if compatible.
- Document native ImageMagick and Clang prerequisites and the verified compatibility result in `README.md`.
- Run the relevant Cargo build and tests, recording any native build blockers.

**Step 2: Replace welcome with Inertia pages and routes**

The three empty application pages resolve at their intended URLs.
- Add Dashboard, Devices, and Plugins & Recipes React pages with minimal headings.
- Replace the welcome handler and root route with the three Inertia handlers and routes.
- Replace `tests/welcome.rs` with assertions for route status and component names.
- Remove welcome-only terrain, assets, WebGPU dependencies, and associated Vite and TypeScript configuration when confirmed unused.

**Step 3: Add Flux persistent navigation layout**

All three pages share an accessible, responsive, full-width persistent Flux header.
- Install Flux React and Heroicons, configure CSS, the Inertia provider, and the documented dark-mode head script.
- Add the shared layout and attach it to the three application pages while leaving `Error.tsx` independent.
- Connect navigation links and active states with the specified labels and icons.
- Run frontend type, lint, production and SSR checks; exercise navigation and layout behavior where browser automation is available.