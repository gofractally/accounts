# Accounts

Manage account ownership and access, review requests to update code and manage trusted applications in Psibase Home.

## Generated pictures

The Accounts client plugin draws account pictures with `pictures(accounts, size)`
and token faces with `coins(tokens, size)`. Both return SVG strings in request
order. Each token has an `issuer` and a `name`. Pass the exact spellings,
including a leading `#`. Render the SVGs as image sources.

Use `rings(accounts, size)` to frame a picture your app already has. Each
`Ring` contains an `svg` frame and an `inside` diameter in hundredths of a
percent. Centre the circular picture over the frame at `inside / 100` percent
of its width. For example, 5600 means 56%. An empty, oversized or invalid
label yields an empty SVG and zero diameter at the same position.

Use `backs(tokens, size)` for the issuer side. Send each `issuer`, its
token’s `rim` inscription (one line, at most 16 UTF-8 bytes) and a `marked`
flag. If the caller has the issuer’s mark, set `marked` to true and centre
the image using the same `inside` diameter. Otherwise the returned SVG
includes the issuer’s generated figure in the ring metal, with `inside`
set to zero. An empty inscription leaves the entire edge visible.

Call through the requesting app’s plugin using the typed Accounts proxy.
All four reads run locally without fetching a photo, reading chain state
or prompting for approval.

Batch up to 64 entries. Size zero selects 24 pixels. Rows below 40 pixels
use the compact rendition. Changing the drawing requires a new recipe
number. See the [recipe](rust/accounts-client-plugin/src/pictures.rs)
and [robot artwork license](rust/accounts-client-plugin/ROBOT-CREDITS.txt).

## Open in PsiDE

1. Choose **Open from GitHub**, enter **gofractally/accounts** and open the main branch in a PsiDE kit matching [pside.lock](pside.lock).
2. Choose **Tests** → **Run all** or run `psidk test .` for all 83 browser tests. Use `psidk test . --list` to find names for `--suite` or `--case`. The tests use the real page, prepared queries and recorded plugin responses with simulated Home sessions. They do not need a live chain or access to your keys.
3. Open **Dependencies** to check the SetCode interface. **Build** compiles the C++ service pair, Rust client plugin, terminal view and web app with the pinned SDK.
4. Choose **Run in Home** on a private TestUsers chain. Review and confirm replacement of the system package. Check the profile, security and service tabs as a development account.

Accounts controls a core chain service. Use a disposable development chain for experiments. The local installer checks existing service owners and flags, keeps the installed schema and HTTP route, and leaves the original guest account intact. Boot-only actions are excluded from upgrades.

## Project layout

| Path | Purpose |
| --- | --- |
| [app.toml](app.toml) | Build targets, web entry and native service sources |
| [services](services) | Accounts and query implementations, shared HTTP support and published ABIs |
| [network.json](network.json) and [services/package.json](services/package.json) | Accounts site and AccountsService metadata for the development node |
| [rust](rust) | Client API, client plugin, terminal view and optional Cargo tests |
| [ui/src](ui/src) | Home page, account routing, plugin queries and binary fixtures |
| [tests/suite.json](tests/suite.json) | Browser suites owned by this repository |
| [dependencies.lock](dependencies.lock) and [deps](deps) | Reviewed SetCode interface |
| [native](native) | Optional maintainer sources and regeneration tools |

The PSIDK supplies the platform service headers. Copies of the matching headers and upstream native query tests are in [native/cpp](native/cpp). For compatibility, the development host preserves the node's two WIT plugins. Their reference sources are under [native/legacy](native/legacy). The current client plugin and CLI are built from Rust on each clean build.

## Maintainer checks

The ordinary PsiDE build and tests need no separate Cargo or JavaScript installation. For native client and terminal tests, place a [Psibase checkout](https://github.com/gofractally/psibase/tree/dcea9c728f779e3fd1c2b515b4c639d3470f5dba) named `psibase` next to this repository with its PSIO sources at `external/psio` (revision `c9504032f069cdb49c6d6b7f6cf6a7add4a0413d`). Run the following from the repository root with the native target for your machine.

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
