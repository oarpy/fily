# Releasing

Pushing a tag `vX.Y.Z` runs `.github/workflows/release.yml`, which builds Fily and publishes a GitHub release with the `.tar.gz` and `SHA256SUMS`. The same tag also makes `docker.yml` push the container image. Nothing is built or uploaded by hand.

Fily targets Arch Linux only. A release has four parts: test, tag and publish, bring the Arch package (`packaging/arch/PKGBUILD`) up to the new version, then bump the Fily version Flux bundles. A patch release takes about 15 minutes in total, most of it waiting for builds.

## Before you start

- **Push over SSH, never HTTPS.** An HTTPS remote makes git ask for a GitHub password, which doesn't work. Fily's `origin` is `git@github.com:oarpy/fily.git`. If you see `Permission denied (publickey)`, run `gitavail` to load the key and retry.
- **Install the build dependencies once:** `sudo pacman -S --needed rust pkgconf wayland libxkbcommon libx11 libxcursor libxi libxrandr libglvnd fontconfig`. Without them the binary fails with `NoWaylandLib`.
- **Use timeouts.** Give long commands a `timeout`, so a stuck build fails instead of hanging. A clean release build takes about 5 minutes and an incremental one 1–2 minutes. Never wait for a build with `pgrep -f "cargo build"`: the waiting shell's own command line matches the pattern, so the loop waits forever.
- **Merge pull requests first**, for example translations, with `gh pr merge <n> --squash`. Then `git pull`.

## 1. Test

1. Start from a clean, up-to-date `master`. `git pull`, then `git status -sb` must show `## master...origin/master` with no `[ahead]` or `[behind]`. Release only what is committed and pushed.
2. Run the whole test suite: `cargo test --locked`. All tests must pass.
   - `app::tests::rename_trash_restore_delete` sometimes fails while removing its temporary folder (`src/app.rs`, the last `remove_dir_all`) when the tests run in parallel. If it is the only failure, rerun it alone (`cargo test rename_trash_restore_delete`) and then the whole suite again. Any other failure blocks the release.
   - The `i18n` tests check every translation file (`src/i18n/<code>.json`): each must parse, cover every key in the sources, keep the `{}` holes, have enough plural forms, and contain no duplicate or unused entries.
3. Smoke-test the release binary for a few seconds, in a non-English language too:
   ```sh
   LANG=vi_VN.UTF-8 timeout 5 ./target/release/fily --resident
   ```
   Run `--resident` directly: a plain `fily` starts a detached resident and exits 0 at once, which tests nothing, and if a resident is already running (`pgrep -a fily`) it hands off to that one. Stop a running dev resident first, but leave `fily --portal` alone. Exit code 124 (stopped by `timeout`) with no output is a pass. A message like `the vi translation is broken` means that JSON file doesn't parse.

## 2. Release

1. Pick the version: the patch number goes up by one (`0.7.4` → `0.7.5`).
2. Set it in every place, which must agree:
   - `Cargo.toml`: `version`
   - `Cargo.lock`: the `version` line of the `fily` entry. Edit it by hand or let `cargo build --release` update it; `git diff Cargo.lock` must show only that one line.
   - `packaging/arch/PKGBUILD`: `pkgver`, with `pkgrel=1`.
3. Check it builds the way CI does: `cargo build --release --locked`.
4. Commit with `chore: release vX.Y.Z` and push `master`.
5. Optional dry run, which builds and packages but publishes nothing: `gh workflow run release.yml --ref master`, then `gh run watch`.
6. Tag and push:
   ```sh
   git tag -a vX.Y.Z -m "Fily X.Y.Z"
   git push origin vX.Y.Z
   ```
7. Wait for the run (about 4–8 minutes):
   ```sh
   gh run list --workflow=release.yml --limit 1
   gh run watch <id> --exit-status
   gh run view <id> --json conclusion   # must be "success"
   ```
   The warning that Node.js 20 is deprecated is harmless.
8. Confirm the release has two assets: `gh release view vX.Y.Z --json assets -q '.assets[].name'`. The notes are generated from the commits since the last tag; edit them with `gh release edit` if they need tidying.
## 3. Update the Arch package

`packaging/arch/PKGBUILD` builds the tagged source with cargo, the way the AUR expects.

1. In `packaging/arch`, refresh the checksum of the new tag's source tarball: `updpkgsums` (from `pacman-contrib`).
2. Build and check it in a clean chroot: `extra-x86_64-build` (from `devtools`), or `makepkg -sfc` for a quick local build. `namcap PKGBUILD` and `namcap fily-X.Y.Z-1-x86_64.pkg.tar.zst` must report no errors.
3. Write `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`), commit both files with `chore(arch): fily X.Y.Z` and push them to `master` and to the AUR repository.

## 4. Update the Fily version in Flux

Flux's AUR packages bundle a pinned Fily release binary, so each release bumps it there too. In `~/Projects/flux` (`git pull` first), both `packaging/aur/flux/PKGBUILD` and `packaging/aur/flux-git/PKGBUILD` have:

- `_skiver=X.Y.Z`: the new version.
- The Fily tarball's line in `sha256sums` (the second entry): the new tarball's hash, from the release's checksums:
  ```sh
  gh release download vX.Y.Z --repo oarpy/fily -p SHA256SUMS -O - | grep x86_64-linux.tar.gz
  ```

Also set `"fily"` in `install/requirements.json` to the new version. It is the minimum Fily that Flux's updater makes sure is installed, so without it existing installs keep the old Fily.

Find any other pinned version with `grep -rn "<old version>" --exclude-dir=.git .`. Commit the PKGBUILDs with `chore(aur): bundle Fily X.Y.Z` and `requirements.json` with `chore(install): require Fily X.Y.Z` (Flux's own `AGENTS.md` asks for one-line conventional commits) and push `master`.

## Things that go wrong

- The workflow fails at "Check the tag matches Cargo.toml": the tag and `version` differ. Fix the version, commit, then move the tag (`git tag -d`, `git push origin :refs/tags/vX.Y.Z`, tag again), as long as the release was not published yet.
- Never reuse a tag for a release that has already been published; cut a new patch version.
- New files that the package must contain go into `packaging/stage.sh`, which both the release tarball and the PKGBUILD use. A new run-time library goes into `depends` in `packaging/arch/PKGBUILD`, and a program Fily runs only for some features into `optdepends`; neither is detected automatically, because the graphics libraries are loaded at run time.
- Translation files are built into the binary (`include_str!`), so a new language needs no packaging change. It needs its `src/i18n/<code>.json` and its arms in the `Language` matches in `src/i18n/mod.rs`.
- Builds are x86_64 only, in an `archlinux:base-devel` container, so the binary matches the glibc of a current Arch Linux.
- `git push` asks for a password: the remote is HTTPS. Push to the `git@github.com:` URL instead.
- Commits and pull requests carry no AI attribution lines (see `AGENTS.md`).
