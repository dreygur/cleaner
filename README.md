# Cleaner

A disk reclaimer for macOS and Linux development machines. It finds build output,
package caches, and downloaded dependencies (the things a tool can rebuild),
measures them, and deletes only what you approve.

It does not touch source code or browser profiles, and deletes files only
in your home directory, attached local disks and the system temp folders.
Docker and Podman data goes only through their own prune commands, and
images and volumes only when you ask for them by name.

It comes as a window app (`Cleaner.app` on macOS, `cleaner-ui` on Linux) and
a command line tool (`cleaner`). Both are written in Rust; the window is built with GPUI and
drives the same engine through `cleaner --json`. [`go/`](go/) keeps the
earlier Go build as a reference for `make compare`.

![Review: groups largest first, one folder picked at a time](docs/screenshots/review.png)

| Confirm | Deleting |
| --- | --- |
| ![Confirm permanent deletion](docs/screenshots/confirm.png) | ![Deleting, progress by group](docs/screenshots/deleting.png) |
| **Done** | **Settings** |
| ![Done, space freed](docs/screenshots/done.png) | ![Where Cleaner looks](docs/screenshots/settings.png) |

## Install

### macOS

With Homebrew, this installs `Cleaner.app` and puts `cleaner` on your PATH.
Apple Silicon only for now. The cask lives in this repo, so tap it by URL.
Homebrew asks you to trust a third party tap once before it installs from it:

```sh
brew tap dreygur/cleaner https://github.com/dreygur/cleaner
brew trust dreygur/cleaner
brew install --cask dreygur/cleaner/cleaner
```

The app is signed ad hoc, not with an Apple Developer ID, so macOS would
block a downloaded copy. The cask clears the quarantine flag after install.
If you download the zip from [Releases](https://github.com/dreygur/cleaner/releases)
yourself, do the same:

```sh
xattr -dr com.apple.quarantine /Applications/Cleaner.app
```

### Linux

x86_64 builds need glibc 2.43 or newer. Each
[release](https://github.com/dreygur/cleaner/releases) has a `.deb` and a
tarball with `cleaner`, `cleaner-ui`, a desktop entry and the icon:

```sh
sudo apt install ./cleaner_0.3.1_amd64.deb
```

Homebrew on Linux installs the same tarball from the formula in this tap:

```sh
brew tap dreygur/cleaner https://github.com/dreygur/cleaner
brew trust dreygur/cleaner
brew install --formula dreygur/cleaner/cleaner
```

App launchers don't look in Homebrew's `share` directory. To find Cleaner in
the app search, run the `ln` commands that `brew info cleaner` prints under
Caveats.

### From source

```sh
git clone git@github.com:dreygur/cleaner.git
cd cleaner
make install-app      # macOS: Cleaner.app into /Applications
                      # Linux: binaries, launcher and icon under ~/.local
make install          # builds the CLI into ~/.local/bin/cleaner
```

## Usage

Scan and report, delete nothing:

```sh
cleaner --dry-run
```

Scan, then confirm each group interactively:

```sh
cleaner
```

Delete every matched group without prompting:

```sh
cleaner --yes
```

List every rule without scanning:

```sh
cleaner --list-rules
```

| Flag | Effect |
| --- | --- |
| `--dry-run` | Report what would be deleted, then exit |
| `--yes` | Delete every matched group without prompting |
| `--only a,b` | Run only these rule ids |
| `--skip a,b` | Leave these rule ids alone |
| `--roots a,b` | Search these directories instead of the defaults |
| `--list-rules` | Print every rule id, then exit |
| `--version` | Print the version, then exit |

## Rules

Each rule targets one class of reclaimable data and carries its own
regeneration note, shown alongside its size in every report.

| Id | What it removes | How it comes back |
| --- | --- | --- |
| `rust-target` | Cargo build output | `cargo build` |
| `node-modules` | Installed npm dependencies | `npm install` / `pnpm install` |
| `next-build` | Next.js build output | `next build` |
| `pycache` | Compiled Python bytecode | Regenerated on next import |
| `go-build` | Go build cache | `go build` |
| `pnpm-store` | pnpm package store | `pnpm install` |
| `brew-cache` | Downloaded Homebrew bottles | Refetched on demand |
| `pip-cache` | pip wheel cache | Refetched on next install |
| `js-tool-cache` | node-gyp and TypeScript caches | Refetched on demand |
| `chrome-cache` | Chrome on-disk HTTP cache (profile untouched) | Refills as you browse |
| `cargo-registry` | Downloaded crate sources | `cargo fetch` (needs network) |
| `xcode-derived` | Xcode DerivedData (macOS) | Rebuilt by Xcode |
| `trash` | Trash | Nothing, this is a permanent delete |
| `temp` | Your own entries in `/tmp` and `$TMPDIR` untouched for 3 days | Apps recreate them when needed |
| `docker-cache` | Docker stopped containers and build cache | Next `docker build` |
| `docker-images` | Docker images no container uses (opt in) | `docker pull` (needs network) |
| `docker-volumes` | Docker volumes no container uses (opt in) | Nothing, volume data is gone for good |
| `podman-cache` | Podman stopped containers and dangling images | Next `podman build` |
| `podman-images` | Podman images no container uses (opt in) | `podman pull` (needs network) |
| `podman-volumes` | Podman volumes no container uses (opt in) | Nothing, volume data is gone for good |

Opt in rules run on the command line only when named in `--only`, so
`--yes` never prunes images or volumes by itself. The window lists them but
leaves them out of "Select all safe groups", along with `trash` and
`cargo-registry`.

The container rules call the engine's own CLI (`system prune`,
`image prune`, `volume prune`), since the data sits inside its VM or root
owned storage. They show up only when `docker` or `podman` is installed and
running.

On Linux the caches live where each tool puts them under `~/.cache` and
`~/.local/share` (or `$XDG_CACHE_HOME` and `$XDG_DATA_HOME`), and the Trash
is `~/.local/share/Trash`.

Build artifacts are searched across your whole home directory and every
attached disk that is local and writable, so external and removable drives
are included: disks under `/Volumes` on macOS, and under `/media`,
`/run/media` and `/mnt` on Linux. Override with `--roots`.

The search stays out of:

- `~/Library`, `~/Applications`, `~/Pictures`, `~/Movies`, `~/Music`,
  `~/Public`, and the Go module cache in `~/go/pkg`; on Linux `~/snap`,
  `~/Pictures`, `~/Videos`, `~/Music`, `~/Public` and `~/go/pkg`
- hidden directories directly under a search root (`~/.nvm`, `~/.cargo`),
  whose dependencies belong to installed tools; hidden directories deeper in
  a project are searched
- every `.git` directory
- other filesystems mounted inside a root, such as `~/OrbStack`
- network shares, read only disks and images, and Time Machine disks

## Safety

Deletion is permanent, nothing is moved to Trash first. The guards below
are enforced on every path, immediately before it is removed:

- Paths outside `$HOME` and the attached disks found at startup are
  rejected.
- `$HOME` itself is rejected, as are `Documents`, `Desktop`, `Downloads`,
  `Pictures`, `Movies`, `Music`, `Library`, `Applications`, and `Public`.
  On Linux the list is `Documents`, `Desktop`, `Downloads`, `Pictures`,
  `Videos`, `Music`, `Templates`, `Public` and `snap`.
- The root of an attached disk is rejected.
- Symlinks are rejected, so a link can never be followed somewhere it
  should not reach.
- `target`, `node_modules`, and `.next` match only when the expected marker
  file (`Cargo.toml` or `package.json`) sits beside them. A directory named
  `target` in a notes folder is left alone.
- Cache directories are emptied but kept, so the owning tool still finds
  them. Build artifact directories are removed whole, since they are
  recreated as a unit.
- In the temp folders an entry goes only when it belongs to you, nothing in
  it changed for 3 days, and no socket sits anywhere inside it.
- A failure on one path does not stop the remaining paths in its group.

Chrome's *profile* (history, passwords, extensions) is deliberately outside
every rule. Container volumes are reached only through the opt in volume
rules above.

## Reported sizes

Sizes are the sum of apparent file sizes. On APFS, sparse files and
transparent compression mean the space actually reclaimed can be somewhat
lower than the figure in the report.

## Development

On macOS the window compiles Metal shaders, so building it needs full Xcode
selected with `xcode-select`, not only the command line tools. On Linux it
needs `libxkbcommon-dev`, `libxkbcommon-x11-dev` and `libxcb1-dev`, and
`make package` needs `dpkg-dev`. `rust-toolchain.toml` pins Rust 1.100.1.

```sh
make test     # cargo test
make lint     # cargo clippy
make build    # builds target/release/cleaner
make ui       # builds and opens the window
make package  # macOS: dist/Cleaner.app, the release zip and Casks/cleaner.rb
              # Linux: the tarball, the .deb and Formula/cleaner.rb
make a11y     # Linux: drives the window through AT-SPI, as a screen reader would
make compare  # benchmarks the Rust build against the Go build in go/
```

## License

MIT, see [LICENSE](LICENSE).
