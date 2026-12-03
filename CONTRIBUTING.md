# Contributing

OxidePaper is experimental and not ready for production. **This repository accepts neither issues nor pull requests before 1.0.**

## Why not yet?

OxidePaper is at an early stage, and I want to shape it my own way and focus on what matters to me. There's no shortage of ideas. The security architecture aims high, but it hasn't been pentested or hardened yet, and I don't want to drown in vulnerability reports. Until 1.0, don't consider OxidePaper secure enough to run on a public network or the internet.

OxidePaper also has clear boundaries: it will never be multi-user, and it's meant to run on a private LAN.

## Want a feature?

Fork the repository and have your coding agent of choice build it. OxidePaper gives you a solid foundation to start from, and I'll keep an eye on forks for inspiration.

Once the project's non-goals are clearly defined and more features are in place, I plan to open up issues first and pull requests later.

## After 1.0

Once pull requests are open, before you open one:

- Keep it focused on one change.
- Follow the conventions in [AGENTS.md](AGENTS.md).
- Make sure these pass:

  ```sh
  cargo fmt
  cargo clippy --all-targets
  cargo test
  npm run types:check
  npm run check
  ```

See [SECURITY.md](SECURITY.md) for security problems.
