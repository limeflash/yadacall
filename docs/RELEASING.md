# Releasing YadaCall

The release workflow builds the macOS arm64, Windows x64 and Linux x64 installers, signs the list of
updates and opens a draft GitHub release. It runs when a `v*` tag is pushed. `workflow_dispatch` builds
the workspace version of the checked out commit.

## Cut a release

1. Make sure the changes are merged and CI is green.
2. Set the version and tag it:

   ```sh
   ./scripts/bump-version.sh 0.2.0
   git commit -am "Release 0.2.0"
   git tag v0.2.0
   git push origin HEAD v0.2.0
   ```

3. Wait for every job. The draft must contain:

   | File | For |
   | --- | --- |
   | `YadaCall_<version>_aarch64.dmg` | installing on macOS |
   | `YadaCall_<version>_aarch64.app.zip` | updates on macOS |
   | `YadaCall_<version>_x64-setup.exe` | installing on Windows |
   | `YadaCall_<version>_x64.zip` | updates on Windows |
   | `YadaCall_<version>_amd64.AppImage` | installing and updates on Linux |
   | `YadaCall_<version>_amd64.deb` | installing on Linux; the app only links to new versions |
   | `update.json` | the signed list running apps check |

4. Review the notes and publish the draft. Apps look at the latest published release, so a draft is never
   offered to anyone.

The site links to installers by these names (`site/src/lib/release.ts`), so keep them.

## Moving from 0.1.x

Versions before 0.2 look for `latest.json` in another format and will not see newer releases. Say in
the 0.2 notes that it has to be downloaded and installed over the old version once, and that calls,
settings and models stay. On Windows and Linux the old version stays installed beside the new one and is
to be removed without deleting its data.

## Building an installer locally

```sh
rev=$(sed -n 's/^rune = .*rev = "\(.*\)".*/\1/p' Cargo.toml)
cargo install --locked --git https://github.com/anomalyco/rune.git --rev "$rev" rune-cli --bin rune
./scripts/bundle.sh
```

The files appear in `dist/`. Linux also needs `appimagetool`. When the Rune revision in `Cargo.toml`
changes, change `RUNE_REV` in `.github/workflows/release.yml` too.

## GitHub Actions secrets

| Secret | Purpose |
| --- | --- |
| `RUNE_UPDATE_KEY` | Private key that signs `update.json`, a base64 Ed25519 seed. |
| `YADACALL_GOOGLE_CLIENT_ID` | Google OAuth client ID compiled into the app. May be empty. |
| `YADACALL_GOOGLE_CLIENT_SECRET` | Google OAuth client secret compiled into the app. May be empty. |

The public half of the update key is `apps/desktop/assets/update.pub` (32 raw bytes). Back up the private
key: installed apps accept only updates signed with it, and losing it means another manual install for
everyone. A new pair comes from `rune-update-sign keygen`.

## Signing certificates

There is no Developer ID or Windows publisher certificate yet, so macOS signatures are ad-hoc. On the
first launch macOS asks for approval (right-click the app and choose **Open**), or run:

```sh
xattr -dr com.apple.quarantine /Applications/YadaCall.app
```

An ad-hoc signature changes with every build, so macOS may ask for the microphone, system audio and
Accessibility permissions again after an update.

`rune bundle` reads credentials from the environment. Once they exist, pass them to the bundle step as
secrets: `APPLE_SIGN_IDENTITY` and `APPLE_NOTARY_KEY`, `APPLE_NOTARY_KEY_ID`, `APPLE_NOTARY_ISSUER_ID` with
`--notarize` for macOS; `WINDOWS_SIGN_PFX` and `WINDOWS_SIGN_PFX_PASS` with `--sign` for Windows.
