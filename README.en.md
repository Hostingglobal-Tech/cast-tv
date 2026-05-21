<div align="center">
  <img src="assets/banner.png" alt="cast-tv banner" width="900">
</div>

# cast-tv

> **One-line Chromecast / Google Cast sender.**
> Native Rust binary for plain media. `catt` wrapper for YouTube live.

[한국어 README](README.md)

---

## At a glance

| Use case | Command | Implementation |
|---|---|---|
| Video / image / HLS / generic URL | `cast-tv` | Rust + `rust_cast`, single static binary |
| YouTube live / VOD | `cast-ytn` | bash wrapper around `catt` (pychromecast) |
| LAN discovery | `cast-tv discover` | mDNS `_googlecast._tcp.local.` |
| Stop | `cast-tv stop` or `catt -d <IP> stop` | — |

The two tools are complementary. `cast-tv` uses the DefaultMediaReceiver app, which cannot launch YouTube. `cast-ytn` invokes `catt`, which launches the YouTube receiver app directly.

---

## Requirements

- A Chromecast or Google Cast compatible device (Android TV included).
- A machine **on the same LAN** as the Cast device. Mesh VPNs such as Tailscale alone do not work — Cast control requires mDNS and direct UDP.
- A Rust toolchain (`rustup`) for building.
- Python 3 plus `catt` for YouTube casting.

---

## Install with an AI assistant

### Claude Code

Paste this single instruction inside a Claude Code session:

```
Clone Hostingglobal-Tech/cast-tv, build the Rust binary in release mode,
install it as ~/bin/cast-tv, install scripts/cast-ytn as ~/bin/cast-ytn,
and pip-install catt.
```

Claude Code will perform:

1. `git clone https://github.com/Hostingglobal-Tech/cast-tv`
2. `cd cast-tv && cargo build --release`
3. `install -Dm755 target/release/cast-tv ~/bin/cast-tv`
4. `install -Dm755 scripts/cast-ytn ~/bin/cast-ytn`
5. `pip install --user catt`
6. `cast-tv --help` to verify.

### Codex CLI

```
Install cast-tv from Hostingglobal-Tech/cast-tv. Build with cargo release,
copy to ~/bin, install the cast-ytn wrapper, and pip install catt.
```

---

## Manual install (four steps)

```bash
git clone https://github.com/Hostingglobal-Tech/cast-tv
cd cast-tv

cargo build --release
install -Dm755 target/release/cast-tv ~/bin/cast-tv

install -Dm755 scripts/cast-ytn ~/bin/cast-ytn

pip install --user catt
```

Make sure `~/bin` (and `~/.local/bin` for `catt`) is on your `PATH`.

---

## Usage

### Discover Cast devices on the LAN

```bash
cast-tv discover --timeout 8
```

If you run this inside WSL or a container, mDNS will not reach the host LAN. Run it on a machine that is directly on the LAN, or look up the IP in your router admin page.

### Cast generic content

```bash
# Web page or dashboard
cast-tv url   --host 192.0.2.10 --url https://example.com/dashboard.html

# Image
cast-tv image --host 192.0.2.10 --url https://example.com/photo.jpg

# Video (works with HLS m3u8 too)
cast-tv video --host 192.0.2.10 \
              --url https://example.com/video.mp4 \
              --mime video/mp4
```

### Cast YouTube live

```bash
# Channel aliases (five Korean news channels are built in)
cast-ytn 192.0.2.10              # YTN 24h
cast-ytn 192.0.2.10 yonhap       # Yonhap News TV
cast-ytn 192.0.2.10 sbs          # SBS News
cast-ytn 192.0.2.10 kbs          # KBS News
cast-ytn 192.0.2.10 mbc          # MBC News

# Arbitrary YouTube URL
cast-ytn 192.0.2.10 'https://www.youtube.com/watch?v=...'
```

### Stop a session

```bash
cast-tv stop --host 192.0.2.10
# or
catt -d 192.0.2.10 stop
```

---

## Environment variables

| Variable | Purpose | Default |
|---|---|---|
| `CAST_VIA_SSH` | Hop host for `cast-ytn` to run `catt` remotely when the local machine cannot reach the LAN directly (e.g. WSL). | unset — runs `catt` locally |

Example: from WSL, hop through a LAN-attached PC named `mypc`:

```bash
CAST_VIA_SSH=mypc cast-ytn 192.0.2.10 ytn
```

---

## Troubleshooting

### `cast-tv discover` returns nothing

mDNS does not cross the WSL or container network boundary. Run discovery on a LAN-attached host, or look up the IP in your router.

### YouTube URL on `cast-tv video` shows a black screen

DefaultMediaReceiver cannot launch first-party apps like YouTube, Netflix, or Disney+. Use `cast-ytn` for YouTube.

### `cast-ytn`: `catt: command not found`

Run `pip install --user catt` and confirm that `~/.local/bin` is on your `PATH`.

### Want to cast over Tailscale only

The Cast protocol requires LAN UDP and mDNS, so it cannot work over Tailscale by itself. Use `CAST_VIA_SSH` to hop through a node that is on the target LAN.

---

## When to use which

```
plain URL / image / mp4 / HLS  ─►  cast-tv         (Rust single binary)
YouTube live / VOD             ─►  cast-ytn        (catt wrapper)
LAN scan                       ─►  cast-tv discover
stop session                   ─►  cast-tv stop  /  catt -d <IP> stop
```

---

## Contributing

Issues and pull requests welcome. To add a new channel alias, edit the `case` block in `scripts/cast-ytn`.

---

## License

MIT — see [LICENSE](LICENSE).
