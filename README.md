# PlantUML for Satz

Render Markdown and AsciiDoc diagrams through a PlantUML server you choose.
Local delivery prepares the images once. Remote delivery embeds URLs
that send the diagram to that server when readers open the page.

## Installation

Start with a Satz site that has a layout and a visual theme.
[Verify a release](#verify-a-release) or [build a local module](#local-module).
Both methods set `MODULE`. From your site root, run

```sh
satz plugins install --local "$MODULE"
```

Append this table to `satz.toml`, using the version printed by the installer.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "local"
value = { name = "satz-plugin-plantuml", version = "0.1.0" }
[plugins.value.settings]
mode = "local"
endpoint = "http://127.0.0.1:8080"
format = "svg"
theme = "plain"

[diagrams]
allowed_origins = ["http://127.0.0.1:8080"]
storage = "project"
```

If your site already has a `[diagrams]` table, merge the settings there.
Replace both loopback URLs with your renderer's origin. Use a server
you trust with the complete diagram source, including comments.

## Try a diagram

In Markdown, add this code block.

```plantuml
@startuml
' alt: Ada asks the catalogue for a book
Ada -> Catalogue : Find a book
@enduml
```

In AsciiDoc, use a source block.

```asciidoc
[source,puml]
----
@startuml
' alt: Ada asks the catalogue for a book
Ada -> Catalogue : Find a book
@enduml
----
```

Use `plantuml` or `puml`. A source `!theme` overrides the configured theme.
Includes, imports and externally loaded themes are refused.
Local preparation encodes the source in a GET request.

## Prepare and build

With the server running, authorize that same origin for this preparation.

```sh
satz plugins prepare --allow-origin http://127.0.0.1:8080
satz build
```

The build reads prepared images offline. Repeat preparation after changing
the diagram or its settings. Keep the prepared files with the project
if another machine needs to build it offline.

For remote delivery, set `mode = "remote"` and run `satz build` directly.
Each published image URL exposes the source to anyone with the page.
Use an endpoint reachable by your readers. Loopback points to their machine.

## Local module

From this checkout, run

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
dir="${CARGO_TARGET_DIR:-$PWD/target}/wasm32-unknown-unknown/release"
export MODULE="$(cd "$dir" && pwd)/satz-plugin-plantuml.wasm"
cp "$dir/satz_plugin_plantuml.wasm" "$MODULE"
```

Cargo may hard-link the output. The copy gives Satz a standalone file to install.

## Verify a release

The signature and build attestation cover `satz-plugin-plantuml.wasm`.
Unpack the download before verification. Only install the module after
both checks pass. The same signature works on the installed bytes.

Use GitHub CLI and Cosign in an empty directory. Set `TAG` to the release tag
and `COMMIT` to the full commit ID you reviewed. Stop if either check fails.

```sh
set -eu
: "${TAG:?Set the reviewed release tag}" "${COMMIT:?Set the reviewed commit ID}"
repo=satz-rs/satz-plugin-plantuml
workflow="$repo/.github/workflows/artifacts.yml"
file=satz-plugin-plantuml.wasm
assets=$(gh release view "$TAG" --repo "$repo" --json assets --jq '.assets[].name')
download="$file"
if printf '%s\n' "$assets" | grep -Fxq "$file.gz"; then download="$file.gz"; fi
gh release download "$TAG" --repo "$repo" -p "$download" -p "$file.sigstore.json"
if [ "$download" != "$file" ]; then gzip -dk "$download"; fi
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity "https://github.com/$workflow@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$file"
gh attestation verify "$file" --repo "$repo" \
  --signer-workflow "$workflow" --source-ref "refs/tags/$TAG" \
  --source-digest "$COMMIT" --deny-self-hosted-runners
sha256sum "$download"
export MODULE="$PWD/$file"
```

## Project

[Contributing](CONTRIBUTING.md) · [Accessibility](ACCESSIBILITY.md) ·
[Security](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md)

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
