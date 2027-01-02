# Contributing

Run these commands from the repository root with Rustup and cargo-nextest.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings
cargo nextest run --locked
```

The integration test builds the release module and calls its public WIT export.
Set `SATZ_TEST_WASM` to test an existing Wasm file instead.

CI runs `cargo llvm-cov nextest --locked --lib --fail-under-lines 80`.
See [the installation instructions](README.md#local-module) to try your build on a site.

## Submit a change

Use a Conventional Commit subject such as `fix(endpoint): reject a URL with credentials`.
Run `git config core.hooksPath .githooks` to enable the local subject check.
The [hook](.githooks/commit-msg) lists the accepted types. Sign off with
`git commit -s` to certify the [Developer Certificate of Origin](https://developercertificate.org/).
Use `-S` to sign with your configured key.

See the [code of conduct](CODE_OF_CONDUCT.md), [accessibility guidance](ACCESSIBILITY.md),
and the [security policy](SECURITY.md).

## Prepare a release

Each push to `main` runs [Release PR](.github/workflows/release-pr.yml).
When changes qualify for a release, release-plz opens or updates the release
pull request. To retry, choose **Actions → Release PR → Run workflow** and
select `main`.

The GitHub App needs write access to contents and pull requests in this
repository. Set `APP_ID` to its client ID and `APP_PRIVATE_KEY` to its private key in Actions secrets.

Review the version, changelog, dependency changes and test results before
merging the release pull request. Merging it starts [Release](.github/workflows/release.yml),
which creates a tag and a draft GitHub release. The tag starts
[Release artifacts](.github/workflows/artifacts.yml). It signs the raw Wasm
module with Cosign and records GitHub build provenance for that module.
The release contains `satz-plugin-plantuml.wasm.gz` and
`satz-plugin-plantuml.wasm.sigstore.json`. Before publishing, the workflow
unpacks the uploaded file and checks it against the signed module.
The workflow uses the package name for the public filename and converts
hyphens to underscores to locate Cargo’s build output.

To retry, run **Release artifacts** on the existing tag. If an uploaded file
differs from the rebuild, investigate the mismatch. Never replace a released
module under the same version.

## Registry review

Pin the expected repository and workflow in the registry policy. Follow the
[release verification steps](README.md#verify-a-release) using the reviewed
commit. Check the embedded plugin name, version and supported host range
before adding the download URL and the SHA-256 digest of the compressed
file to the catalogue.

Reject digest changes for any previously accepted version. Keep the signature
and provenance as review evidence. The installer checks the downloaded bytes
against the catalogue, so users must trust the configured catalogue.
