<div align="center">
  <img src="assets/banner.png" alt="cast-tv 배너" width="900">
</div>

# cast-tv

> **크롬캐스트(Chromecast) 한 줄 송출 도구**
> 일반 영상·이미지·HLS는 Rust 단일 바이너리로, YouTube 라이브는 `catt` 래퍼로.

[English README](README.en.md)

---

## 한눈 요약

| 용도 | 명령 | 구현 |
|---|---|---|
| 영상 / 이미지 / HLS / 일반 URL | `cast-tv` | Rust, `rust_cast` 라이브러리, 단일 바이너리 |
| YouTube 라이브 / VOD | `cast-ytn` | bash 래퍼, `catt` (pychromecast) 호출 |
| LAN 기기 발견 | `cast-tv discover` | mDNS `_googlecast._tcp.local.` |
| 정지 | `cast-tv stop` 또는 `catt -d <IP> stop` | — |

두 도구는 보완 관계입니다. `cast-tv` 의 DefaultMediaReceiver 는 YouTube를 띄울 수 없고, `cast-ytn` 은 YouTube 전용 리시버 앱을 직접 띄웁니다.

---

## 준비물

- 크롬캐스트 또는 Google Cast 호환 기기 (Android TV 포함)
- 그 기기와 **같은 LAN** 에 있는 컴퓨터 — Tailscale 등 메시 VPN 만으로는 mDNS / UDP 가 통하지 않아 동작하지 않습니다.
- 빌드용 Rust 툴체인 (`rustup` 권장)
- YouTube 송출용 Python 3 + `catt`

---

## AI 한 줄 설치

### Claude Code 로 설치

Claude Code 세션에서 아래 한 줄을 그대로 붙여 넣습니다.

```
Hostingglobal-Tech/cast-tv 저장소를 clone 하고, Rust 바이너리를 release 빌드해서
~/bin/cast-tv 로 설치하고, scripts/cast-ytn 도 ~/bin/cast-ytn 으로 설치한 뒤,
pip 으로 catt 도 함께 설치해줘.
```

Claude Code 가 자동으로 수행하는 작업은 다음과 같습니다.

1. `git clone https://github.com/Hostingglobal-Tech/cast-tv`
2. `cd cast-tv && cargo build --release`
3. `install -Dm755 target/release/cast-tv ~/bin/cast-tv`
4. `install -Dm755 scripts/cast-ytn ~/bin/cast-ytn`
5. `pip install --user catt`
6. `cast-tv --help` 로 동작 확인

### Codex CLI 로 설치

```
Install cast-tv from Hostingglobal-Tech/cast-tv on GitHub.
Build the Rust binary in release mode, copy it to ~/bin, install the
cast-ytn shell wrapper, and `pip install --user catt`.
```

---

## 수동 설치 (4 단계)

```bash
# 1. 저장소 받기
git clone https://github.com/Hostingglobal-Tech/cast-tv
cd cast-tv

# 2. Rust 바이너리 빌드
cargo build --release
install -Dm755 target/release/cast-tv ~/bin/cast-tv

# 3. YouTube 래퍼 설치
install -Dm755 scripts/cast-ytn ~/bin/cast-ytn

# 4. catt 설치 (YouTube 송출에 필요)
pip install --user catt
```

`~/bin` 이 `PATH` 에 포함되어 있는지 확인하세요.

---

## 사용 방법

### 1. LAN 안에서 크롬캐스트 찾기

```bash
cast-tv discover --timeout 8
```

같은 네트워크에 있는 모든 Cast 기기와 IP 가 출력됩니다.

WSL 처럼 mDNS 가 막힌 환경에서는 LAN 에 직접 붙은 컴퓨터에서 실행하거나, 공유기 관리 페이지에서 IP 를 직접 확인하세요.

### 2. 일반 콘텐츠 송출

```bash
# 웹페이지 / 대시보드
cast-tv url   --host 192.0.2.10 --url https://example.com/dashboard.html

# 사진
cast-tv image --host 192.0.2.10 --url https://example.com/photo.jpg

# 동영상 (HLS m3u8 도 가능)
cast-tv video --host 192.0.2.10 \
              --url https://example.com/video.mp4 \
              --mime video/mp4
```

### 3. YouTube 라이브 송출

```bash
# 채널 별칭으로 송출 (한국 뉴스 채널 5종 기본 제공)
cast-ytn 192.0.2.10              # YTN 24h
cast-ytn 192.0.2.10 yonhap       # 연합뉴스TV
cast-ytn 192.0.2.10 sbs          # SBS 뉴스
cast-ytn 192.0.2.10 kbs          # KBS 뉴스
cast-ytn 192.0.2.10 mbc          # MBC 뉴스

# 임의 YouTube URL
cast-ytn 192.0.2.10 'https://www.youtube.com/watch?v=...'
```

### 4. 송출 정지

```bash
cast-tv stop --host 192.0.2.10
# 또는
catt -d 192.0.2.10 stop
```

---

## 환경 변수

| 변수 | 용도 | 기본값 |
|---|---|---|
| `CAST_VIA_SSH` | `cast-ytn` 이 `catt` 를 직접 실행할 수 없는 환경(WSL 등)에서 SSH 로 우회할 호스트 | 없음 (로컬 `catt` 실행) |

예시: WSL 에서 같은 LAN 의 PC 를 거쳐 송출

```bash
CAST_VIA_SSH=mypc cast-ytn 192.0.2.10 ytn
```

---

## 자주 부딪히는 문제

### Q. `cast-tv discover` 결과가 비어 있다

- WSL / 컨테이너 안에서는 mDNS 가 호스트 LAN 까지 닿지 않습니다. LAN 에 직접 붙은 컴퓨터에서 실행하거나, 공유기에서 IP 를 확인해 `--host` 로 넘기세요.

### Q. YouTube URL 을 `cast-tv video` 로 보내면 검은 화면이 나온다

- `cast-tv` 가 사용하는 DefaultMediaReceiver 는 YouTube / Netflix / Disney+ 같은 1자 등록 앱을 띄우지 못합니다. YouTube 는 반드시 `cast-ytn` 을 쓰세요.

### Q. `cast-ytn` 실행 시 `catt: command not found`

- `pip install --user catt` 를 실행한 뒤 `~/.local/bin` 이 `PATH` 에 들어있는지 확인하세요.

### Q. Tailscale 만으로 다른 집에 있는 크롬캐스트에 송출하고 싶다

- Cast 프로토콜은 LAN UDP/mDNS 가 필요하므로 그 자체로는 동작하지 않습니다. 같은 LAN 에 붙은 노드를 거쳐 SSH 로 호출하는 패턴(`CAST_VIA_SSH`)을 사용하세요.

---

## 어떤 도구를 언제 쓰나

```
일반 URL / 사진 / mp4 / HLS  ─►  cast-tv         (Rust 단일 바이너리)
YouTube 라이브 / VOD         ─►  cast-ytn        (catt 래퍼, YouTube 앱 실행)
LAN 스캔                     ─►  cast-tv discover
세션 정지                    ─►  cast-tv stop  /  catt -d <IP> stop
```

---

## 기여

이슈와 PR 환영합니다. 새 채널 별칭을 추가하려면 `scripts/cast-ytn` 의 `case` 블록을 수정해 주세요.

---

## 라이선스

MIT — [LICENSE](LICENSE) 참고.
