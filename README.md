# Accounts

Manage account ownership and access, review requests to update code and manage trusted applications in Psibase Home.

## Open in PsiDE

1. Choose **Open from GitHub**, enter **gofractally/accounts** and open the main branch in a PsiDE kit matching [pside.lock](pside.lock).
2. Open **Tests** to run all browser tests, a group or an individual case. The tests use the real page, prepared queries and recorded plugin responses with simulated Home sessions. They do not need a live chain or access to your keys.
3. Open **Dependencies** to check the five publication interfaces. **Build** compiles the C++ service pair, Rust client plugin, terminal view and web app with the pinned SDK.
4. Choose **Run in Home** on a private TestUsers chain. Review and confirm replacement of the system package. Check the profile, security and service tabs as a development account.

Accounts controls a core chain service. Use a disposable development chain for experiments. The local installer checks existing service owners and flags, keeps the installed schema and HTTP route, and leaves the original guest account intact. Boot-only actions are excluded from upgrades.

## Project layout

| Path | Purpose |
| --- | --- |
| [pside.json](pside.json) | Build order, web entry and native service sources |
| [services](services) | Accounts and query implementations, shared HTTP support and published ABIs |
| [network.json](network.json) and [services/package.json](services/package.json) | Accounts site and AccountsService metadata for the development node |
| [rust](rust) | Client API, client plugin, terminal view and optional Cargo tests |
| [ui/src](ui/src) | Home page, account routing, plugin queries and binary fixtures |
| [tests/pside.json](tests/pside.json) | Browser suites owned by this repository |
| [dependencies.lock](dependencies.lock) and [deps](deps) | Reviewed publication interfaces |
| [native](native) | Optional maintainer sources and regeneration tools |

The PSIDK supplies the platform service headers. Copies of the matching headers and upstream native query tests are in [native/cpp](native/cpp). For compatibility, the development host preserves the node's two WIT plugins. Their reference sources are under [native/legacy](native/legacy). The current client plugin and CLI are built from Rust on each clean build.

## Maintainer checks

The ordinary PsiDE build and tests need no separate Cargo or JavaScript installation. For native client and terminal tests, place a [Psibase checkout](https://github.com/gofractally/psibase/tree/070cd62c8f1491d6291600ae4a40209cf19d70ac) named `psibase` next to this repository with its PSIO sources at `external/psio` (revision `c9504032f069cdb49c6d6b7f6cf6a7add4a0413d`). Run the following from the repository root with the native target for your machine.

```sh
cargo +1.100.0 test --manifest-path rust/Cargo.toml --workspace --release --locked --target aarch64-apple-darwin
```

If the live schema changes, regenerate the checked-in readers and review the diff. The page uses the PSIO prepared-query runtime from the pinned SDK under [ui/psio](ui/psio).

```sh
node native/prepare-ui.mjs "$PSIDE_SDK"
cargo +1.100.0 run --manifest-path native/prepare-cli/Cargo.toml > rust/accounts-cli-view/src/queries.rs
```

The native C++ query tests use Psibase's native service test harness. The Cargo and C++ suites are separate from the IDE browser count.

See the [API guide](docs/API.md) for queries, permissions and account creation modes. Run `node tools/check.mjs "$PSIDE_SDK" BUILD_DIRECTORY` to check TypeScript and compare the API annotations to a local build.

## Compatibility for this branch

The [next platform revision](https://github.com/gofractally/psibase/tree/070cd62c8f1491d6291600ae4a40209cf19d70ac) supplies the publication interfaces in [dependencies.lock](dependencies.lock). The existing `pside-system` kit can run the browser tests. Its build catalog predates the five-argument `setCode`, `setEntry` and Files’ `followEntry`, so its dependency check blocks a complete build. Use the platform workspace for native builds until the matching SDK is released. Verify the refreshed SDK and update [pside.lock](pside.lock) before distributing a standalone release.

## Psibase workspace

This repository owns the app sources and tests. Psibase pins a checkout at
`packages/system/Accounts/app`. Edit shared files here and update the pin
after testing. The `platform/` directory holds workspace-specific entry points,
tests and implementation files that depend on the host version or layout.
Paths in those files are relative to their locations in `packages/system/Accounts`.

The platform build uses the active chain’s checker and compressed-code APIs. Its account page and plugin tests exercise those interfaces. Keep the privileged account installation policy and the SDK’s pinned ABI in sync with their respective hosts.

Run `yarn build` and `yarn test` from
`packages/system/Accounts/ui` in a configured Psibase checkout to check the
workspace integration. Use PsiDE’s Tests panel for the standalone project.
