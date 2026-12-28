# This fork: ssh connection reuse for remote machines

What this fork adds over `Gentleman-Programming/gentle-shell-gpui`, and how to
keep it on top of upstream's releases.

## The change

Upstream spawns a brand-new `ssh` child process for every remote request: each
terminal open, each `terminal_list`, and even each refresh while a remote shell
is focused (`crates/pi-rpc/src/remote/ssh.rs`, `crates/app/src/features/remote/terminals.rs`).
Over a high-latency link that is the whole cost of opening a terminal: two SSH
handshakes through a jump host cost ~3.0-3.5 s per terminal, against ~0.35 s
when the connection is reused.

This fork adds OpenSSH connection reuse, in one file
(`crates/pi-rpc/src/remote/ssh.rs`): every `ssh` it starts gets
`-o ControlMaster=auto -o ControlPath=/tmp/gentle-ssh-<uid>/%C -o ControlPersist=600`.
The first connection to a machine leaves a control master behind; later ones
ride its socket instead of paying a new login and key exchange.

Deliberately, it is scoped to this app:

- The user's `~/.ssh/config` is still read as usual, and nothing in it or in
  `~/.ssh` is changed: keys, agent, `known_hosts`, `ProxyJump` keep applying.
  Only `ControlMaster`, `ControlPath` and `ControlPersist` are set, on the
  command line, for these child processes alone. Any other `ssh` on the machine
  (terminal, git, other tools) is unaffected.
- The control sockets live in `/tmp/gentle-ssh-<uid>/`, a directory only this
  user can enter (0700), checked for symlinks and ownership. A directory that
  is not ours falls back to plain `ssh`.
- `GENTLE_SHELL_SSH_MUX=0` disables reuse without rebuilding.
- Windows' OpenSSH has no control master: there the code path is unchanged.
- `ControlPersist=600` means an idle master exits by itself ten minutes after
  the last connection it carried.

## Updating from upstream

`main` is a mirror of `upstream/main` and is never committed to. `origin` is
the fork (`matiads/gentle-shell-gpui`) and `upstream` the official repo. Our
work lives on `mati/ssh-mux`: the change from the PR branch
`perf/ssh-connection-reuse` plus this `FORK.md` and `scripts/update-upstream.sh`.
The same change is upstream PR #1820 (issue #1819).

```bash
git remote -v                        # origin: your checkout, upstream: Gentleman-Programming/gentle-shell-gpui
scripts/update-upstream.sh --check   # what would come in
scripts/update-upstream.sh           # fetch, fast-forward main, rebase mati/ssh-mux
```

The delta is one file, so a rebase is normally clean; if upstream rewrote
`ssh.rs` around those arguments, the conflict is in `attempt()` and is a
matter of re-adding the `mux_options()` block and the three options.

After an update:

```bash
cargo test -p pi-rpc --lib
cargo build --release -p gentle-shell-gpui
```

## Building and running it

```bash
cargo build --release -p gentle-shell-gpui

# Try it isolated: its own settings, workspaces and instance, next to the app
# you already use (docs/development.md, "isolated testing").
GENTLE_SHELL_GPUI_DATA_DIR=$(mktemp -d) target/release/gentle-shell-gpui $(mktemp -d)

# What I use: quit the installed app, then this binary with your real data dir.
target/release/gentle-shell-gpui
```

An `.app` that can live next to the official one:

```bash
cargo build --release --locked -p gentle-shell-server
GENTLE_BIN=$PWD/target/release/gentle-shell-gpui \
GENTLE_SERVER_BIN=$PWD/target/release/gentle-shell-server \
  packaging/macos/bundle.sh aarch64-apple-darwin "$(git describe --tags)"
ditto "dist/Gentle Shell.app" "$HOME/Applications/Gentle Shell Fork.app"
```

Both apps read the same data dir (`~/Library/Application Support/gentle-shell-gpui`),
so only one runs at a time: quit the official app before opening this one. This
build does not update itself; bring upstream in with `scripts/update-upstream.sh`
and rebuild.

Check that reuse is working after opening one remote terminal:

```bash
ls /tmp/gentle-ssh-$(id -u)/          # one control socket per machine, named by ssh's %C
ssh -O check -o ControlPath=/tmp/gentle-ssh-$(id -u)/<socket> dev
```
