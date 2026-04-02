# FF14 World Status Watch

A **Tauri v2** desktop application that monitors [FINAL FANTASY XIV](https://www.finalfantasyxiv.com/) Lodestone world status. The GUI is the primary experience: pick worlds, configure alerts, and a **Rust crawler** runs in-process to fetch status and trigger native desktop notifications.

## Features

- **World creation status** alerts when selected worlds change state
- **Data center** congestion and travel restriction alerts
- **Weekly reset reminder** (Tuesday 08:00 UTC) — "today", N days before, and N hours before
- **Maintenance pre-notification** — advance alerts for All Worlds maintenance (week/3-day/1-day)
- **Built-in notification sounds** — choose from se10, se13, se15, duty_ready, OS default, silent, or custom file per notification type
- **Notification persistence control** — keep or auto-dismiss notifications from the notification center (Windows / Linux)
- **Internationalization** (Japanese and English)
- **Standalone Rust CLI** (`ff14-world-crawler`) — same crawler library, no GUI dependencies

## Architecture

Single Tauri binary. The crawler runs as a Rust thread inside the app — no Python, no subprocesses.

```
Cargo workspace
├── crates/ff14crawler/   — shared crawler library (HTTP, parse, config, i18n)
├── crates/ff14-world-watch-cli/ — standalone CLI binary
└── desktop/src-tauri/    — Tauri desktop app (GUI + notification dispatch)
```

## Configuration

The app stores its configuration as `FF14WorldWatch.json` under the OS application config directory:

| OS | Path |
|----|------|
| **Windows** | `%APPDATA%\FF14 World Watch\FF14WorldWatch.json` |
| **macOS** | `~/Library/Application Support/FF14 World Watch/FF14WorldWatch.json` |
| **Linux** | `~/.config/FF14 World Watch/FF14WorldWatch.json` |

<details>
<summary><strong>FF14WorldWatch.json — full key reference</strong></summary>

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `lodestone_locale` | `string` | `"jp"` | Lodestone region: `jp`, `na`, `eu`, `de`, `fr` |
| `lodestone_url` | `string` | *(derived)* | Full Lodestone world status URL. Overrides `lodestone_locale` |
| `worlds` | `string[]` | `[]` | World names to watch (empty = all) |
| `interval_sec` | `int` | `5` | Poll interval in seconds (1–86 400) |
| `notify_open_interval_sec` | `int` | `30` | Min gap between creation-open repeat notifications (seconds) |
| `notify_dc_congestion` | `bool` | `false` | Enable DC congestion alerts |
| `notify_dc_congestion_dcs` | `string[]` | `[]` | DCs to watch (empty + enabled = all) |
| `notify_dc_congestion_min_worlds` | `int` | `3` | Congested-world threshold per DC |
| `notify_dc_congestion_repeat_interval_sec` | `int` | `300` | Repeat interval while congested (0 = no repeats) |
| `notify_reset_day` | `bool` | `true` | "Reset day today" on first Tuesday poll |
| `notify_reset_days_before` | `int` | `3` | Notify N days before reset (0–6, 0 = off) |
| `notify_reset_hours_before` | `int` | `12` | Notify N hours before 08:00 UTC reset (0–24, 0 = off) |
| `notify_maintenance` | `bool` | `true` | Maintenance pre-notifications from lodestonenews.com |
| `notification_persistent` | `bool` | `true` | Keep notifications in notification center (`false` = auto-dismiss) |
| `notification_sounds` | `object` | — | Per-type notification sound. Keys: `status_change`, `dc_congestion`, `reset`, `maintenance`. Values: `"default"` (OS default), `"se10"`, `"se13"`, `"se15"`, `"duty_ready"` (built-in), `"none"` (silent), or a file path |
| `notification_volume` | `int` | `100` | Notification sound volume (0–100) |
| `notification_locale` | `string` | *(auto)* | `ja` or `en`. Auto-detected from `lodestone_locale` |
| `close_to_tray` | `bool` | `true` | Hide to tray on window close instead of exiting |

</details>

## CLI

The standalone CLI binary (`ff14-world-crawler`) uses the same `ff14crawler` library as the desktop app.

```bash
# Fetch and print world statuses as JSON
ff14-world-crawler --list-worlds-json

# Run as a daemon (reads FF14WorldWatch.json)
ff14-world-crawler --watch-config /path/to/FF14WorldWatch.json

# Override Lodestone URL and poll interval
ff14-world-crawler --lodestone-url https://na.finalfantasyxiv.com/lodestone/worldstatus/ --interval-sec 300
```

## Notifications

| Platform | Mechanism |
|----------|-----------|
| Windows | WinRT Toast (correct app branding, Action Center control) |
| macOS | `osascript` (`display notification`) |
| Linux | `notify-send` |

## License

See [LICENSE](LICENSE).

---

<details>
<summary>日本語ドキュメント</summary>

## FF14 World Watch（日本語）

Final Fantasy XIV の **Lodestone ワールド稼働状況** を監視し、**キャラクター作成の可否**や **データセンター混雑（DC トラベル制限）** などをデスクトップ通知で知らせるアプリです。Tauri v2 デスクトップ GUI で動作し、クローラーは Rust スレッドとしてアプリ内で実行されます。Python 依存はありません。

### 主な特徴

- **キャラクター作成可否**の変化をデスクトップ通知でお知らせ
- **データセンター混雑**（DC トラベル制限）アラート
- **週間リセットリマインダー**（毎週火曜 17:00 JST / 08:00 UTC）— 当日・N 日前・N 時間前
- **メンテナンス事前通知** — 全ワールドメンテの週初め・3日前・1日前にリマインダー
- **通知サウンド選択** — 通知タイプごとにサウンドを選択（se10 / se13 / se15 / duty_ready / OS デフォルト / 無音 / カスタムファイル）
- **通知の永続/一時切り替え** — 通知センターに残すか自動で消すかを選択（Windows / Linux）
- **日本語 / 英語** 対応（i18n）
- **スタンドアロン Rust CLI**（`ff14-world-crawler`）— GUI なしの軽量バイナリ

### 設定

設定は OS のアプリ設定ディレクトリに `FF14WorldWatch.json` として保存されます。

| OS | パス |
|----|------|
| **Windows** | `%APPDATA%\FF14 World Watch\FF14WorldWatch.json` |
| **macOS** | `~/Library/Application Support/FF14 World Watch/FF14WorldWatch.json` |
| **Linux** | `~/.config/FF14 World Watch/FF14WorldWatch.json` |

<details>
<summary><strong>FF14WorldWatch.json — 設定キー一覧</strong></summary>

| キー | 型 | 既定値 | 説明 |
|------|-----|--------|------|
| `lodestone_locale` | `string` | `"jp"` | Lodestone のリージョン: `jp`, `na`, `eu`, `de`, `fr` |
| `lodestone_url` | `string` | *(自動)* | Lodestone ワールド状況 URL。`lodestone_locale` より優先 |
| `worlds` | `string[]` | `[]` | 監視するワールド名（空 = 全ワールド） |
| `interval_sec` | `int` | `5` | ポーリング間隔（秒）。1〜86,400 |
| `notify_open_interval_sec` | `int` | `30` | 作成可能繰り返し通知の最短間隔（秒） |
| `notify_dc_congestion` | `bool` | `false` | DC 混雑通知を有効にする |
| `notify_dc_congestion_dcs` | `string[]` | `[]` | 監視する DC（空 + 有効 = 全 DC） |
| `notify_dc_congestion_min_worlds` | `int` | `3` | DC あたりの混雑ワールド閾値 |
| `notify_dc_congestion_repeat_interval_sec` | `int` | `300` | 混雑継続中の繰り返し通知間隔（0 = 再通知なし） |
| `notify_reset_day` | `bool` | `true` | 火曜日の最初のポールで「本日リセット日」と通知 |
| `notify_reset_days_before` | `int` | `3` | リセット日の N 日前に通知（0〜6、0 = 無効） |
| `notify_reset_hours_before` | `int` | `12` | リセット（08:00 UTC）の N 時間前に通知（0〜24、0 = 無効） |
| `notify_maintenance` | `bool` | `true` | lodestonenews.com からメンテナンス事前通知 |
| `notification_persistent` | `bool` | `true` | 通知を通知センターに残す（`false` = 自動で消える） |
| `notification_sounds` | `object` | — | 通知タイプ別のサウンド設定。キー: `status_change`, `dc_congestion`, `reset`, `maintenance`。値: `"default"`（OS デフォルト）、`"se10"` / `"se13"` / `"se15"` / `"duty_ready"`（内蔵音）、`"none"`（無音）、またはファイルパス |
| `notification_volume` | `int` | `100` | 通知サウンドの音量（0〜100） |
| `notification_locale` | `string` | *(自動)* | 通知言語: `ja` or `en`。`lodestone_locale` から自動推定 |
| `close_to_tray` | `bool` | `true` | ウィンドウを閉じたときにトレイへ格納する（`false` = そのまま終了） |

</details>

### 通知

| OS | 方式 |
|----|------|
| **Windows** | WinRT Toast（正しいアプリ名表示、通知センター制御） |
| **macOS** | `osascript` |
| **Linux** | `notify-send` |

### ライセンス

[LICENSE](LICENSE) を参照。

</details>
