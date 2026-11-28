# Packaging

Package manager manifests for debloatx. Each one points at the release zip.

| folder | manager | status |
| --- | --- | --- |
| `scoop/` | Scoop | template, needs the release hash |

## Release checklist

1. Run `scripts/check.ps1`. Everything must pass.
2. Run `scripts/build_release.ps1`. It prints the zip's SHA-256.
3. Create a GitHub release tagged `v<version>` and upload the zip.
4. Replace `REPLACE_WITH_SHA256_FROM_BUILD_RELEASE` in each manifest with that hash.
5. Submit the manifest to the package manager's repository.

The manifest's version must match `Cargo.toml` and `CHANGELOG.md`.
