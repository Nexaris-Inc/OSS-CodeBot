# OSS CodeBot — アップデート予定・開発ロードマップ

> **文書の状態:** In Progress / 開発中（Phase 0・1 完了、Phase 2 進行中）  
> **バージョン:** 0.2.0  
> **最終更新:** 2026-11-23  
> **対象リポジトリ:** https://github.com/Nexaris-Inc/OSS-CodeBot  
> **詳細設計書:** [docs/OS_DRIVER_DESIGN.md](docs/OS_DRIVER_DESIGN.md)  
> **注意:** 本書は開発ロードマップであり、各フェーズの進捗に合わせて随時更新される。

---

## 1. 概要

OSS CodeBotの今後の開発予定として、次の2つの大きな目標を推進する。

1. **独自OSの開発 (CodeBot OS)**
2. **独自ドライバーの開発**

これらは大規模な開発目標となるため、仕様策定・基礎実装・動作確認を段階的に進める。

OSとドライバーは密接に関係する。まずOSの設計と基本的なカーネル環境を整え、そのOSのドライバーモデルに合わせてドライバーを開発する方針を基本とする。

---

## 2. 主要プロジェクトと現在の進捗

| ID | プロジェクト | 目的 | 状態 | 実装クレート |
|---|---|---|---|---|
| FUT-OS-001 | 独自OS開発 | 独自のOSを設計・実装する | Phase 0・1 完了 / Phase 2 進行中 | `crates/codebot-kernel` |
| FUT-DRV-001 | 独自ドライバー開発 | 対象OS・ハードウェア向けのドライバーを自作する | Phase 0・1・2 完了 / Phase 3 進行中 | `crates/codebot-drivers` |

---

## 3. 独自OSの開発 (CodeBot OS)

### 3.1 目標

既存OSを単にカスタマイズするのではなく、OSの仕組みを理解しながら、独自の設計・実装によるOSを開発する。

最初から実用OS全体を完成させるのではなく、起動して基本的な処理を行える小さなOSから始め、段階的に機能を追加する。

### 3.2 仕様策定の決定事項 (Phase 0 確定)

詳細な設計書は [docs/OS_DRIVER_DESIGN.md](docs/OS_DRIVER_DESIGN.md) を参照。

- **OSの名称:** CodeBot OS
- **対象CPUアーキテクチャ:** x86_64（64-bit Long Mode、将来的なARM64拡張を視野）
- **対象機器:** QEMU/KVM 仮想マシン、標準PC互換機
- **ブート方式・ブートローダー:** Multiboot2 Specification 準拠（QEMU `-kernel` 直接起動対応）
- **カーネル設計:** モジュラー・マイクロカーネル構造（コアとドライバーをクレート分離）
- **開発言語:** Rust (`#![no_std]`, `#![no_main]`, Edition 2021)
- **ビルド環境・クロスコンパイラ:** `cargo build --target x86_64-unknown-none`、カスタムリンカスクリプト `linker.ld`
- **起動・テスト環境:** QEMU (`qemu-system-x86_64`)、ホスト単体テスト (`cargo test`)
- **ライセンス:** MIT / Apache-2.0 デュアルライセンス
- **外部コード利用方針:** 外部クレート依存を最小化し、ハードウェアアクセスと同期機構を自前実装

### 3.3 開発フェーズと進捗

#### OS Phase 0 — 仕様・開発環境の決定 【完了】

- [x] OSの目的と対象機器を決める（CodeBot OS、QEMUおよびPC互換機）
- [x] CPUアーキテクチャを決める（x86_64）
- [x] 開発言語を決める（Rust `no_std`）
- [x] ブート方式を検討する（Multiboot2）
- [x] ビルド環境・クロスコンパイラを整える（Cargo + x86_64-unknown-none）
- [x] エミュレーターまたは実機テスト環境を用意する（QEMU起動スクリプト `scripts/os/run_qemu.py`）
- [x] ライセンスと外部コード利用方針を決める（MIT/Apache-2.0、no_std自前実装）

#### OS Phase 1 — 起動可能な最小OS 【完了】

- [x] ブートローダーからカーネルを起動する（`crates/codebot-kernel/src/main.rs: _start`）
- [x] カーネルの初期化処理を実装する（`kernel_init()`）
- [x] 画面またはシリアル出力を実装する（16550 UART COM1 + VGA 80x25 テキストバッファ）
- [x] panic・例外時の基本処理を実装する（`#[panic_handler]` でシリアル・画面へダンプ後安全停止）
- [x] エミュレーター上で起動を確認する（QEMU対応スクリプトとホストテストのパス）

**完了条件達成:** OSが起動し、最低限のメッセージ・バナーを出力できる（`crates/codebot-kernel` 実装完了）。

#### OS Phase 2 — カーネル基礎機能 【進行中】

- [ ] メモリマップの取得・管理（`mm::MemoryRegion` 基盤着手）
- [ ] 物理メモリ管理（ページフレームアロケータ）
- [ ] 仮想メモリ管理（ページテーブルマッピング）
- [x] 割り込み・例外処理基盤（GDT・IDT 256エントリの初期化完了）
- [ ] タイマー処理（PIT / APIC タイマー）
- [x] 基本的なデバッグ機能（シリアルUART `kprint!`/`kprintln!` ロギング基盤完了）

#### OS Phase 3 — 実行環境の整備

- [ ] タスクまたはプロセス管理
- [ ] スケジューラー
- [ ] システムコールの設計・実装
- [ ] カーネルとユーザー空間の分離
- [ ] 基本的な同期機構（`SpinMutex` 導入済み、セマフォ等へ拡張）

#### OS Phase 4 — OS機能の拡張

- [ ] ファイルシステム
- [ ] ストレージアクセス
- [ ] シェルまたは基本操作インターフェース
- [ ] ユーザー向けプログラムの実行環境
- [ ] ネットワーク機能
- [ ] インストール・起動手順の整備

---

## 4. 独自ドライバーの開発

### 4.1 目標

CodeBot OS 上で動作するドライバーを自作する。

ドライバーはOSやハードウェアの仕様に強く依存するため、対象機器・接続方式・OS側のドライバーインターフェースを決めてから開発する。

### 4.2 仕様策定の決定事項 (Phase 0 確定)

- **対象OS:** CodeBot OS
- **最初の対象デバイス:** 
  1. `16550 UART Serial Port` (I/O Port: 0x3F8 COM1) — ログ・デバッグ用
  2. `VGA Text Buffer` (Physical Address: 0xb8000, 80x25) — 画面表示用
- **接続方式・バス:** I/O Port (`inb`/`outb`)、Memory-Mapped I/O (MMIO)
- **ドライバーの実装言語:** Rust (`#![no_std]`)
- **カーネル側のドライバーAPI:** `Driver`, `CharOutput`, `CharInput`, `PortIo` トレイト
- **テスト環境:** QEMU x86_64、ホスト上の `MockPortIo` / `MockVgaBuffer` による単体テスト

### 4.3 開発フェーズと進捗

#### Driver Phase 0 — 対象デバイスの選定 【完了】

- [x] 最初に対応するデバイスを1つ選ぶ（16550 UART & VGAテキストバッファ）
- [x] デバイスの仕様書・資料を入手する（UART 16550レジスタ仕様、VGA 0xb8000仕様）
- [x] デバイスの初期化手順を調査する（DLAB、Baud Divisor 115200、8-N-1、FIFOクリア）
- [x] OS側のドライバーインターフェースを定義する（`Driver`, `CharOutput`, `CharInput`）
- [x] エミュレーターまたは実機でテスト可能か確認する（QEMU COM1/VGA、ホストMockテスト）

#### Driver Phase 1 — ドライバー基盤 【完了】

- [x] ドライバーの登録・初期化方法を設計する（`Driver` トレイトおよび `DriverManager`）
- [x] デバイス検出方法を実装する（UART Scratch Register 0xAE ループバック検知）
- [x] エラー処理・ログ出力を整備する（`DriverError`, `DriverStatus`）
- [x] OSカーネルとの接続を実装する（`MultiplexedConsole` による同時出力）

#### Driver Phase 2 — 最初のドライバー 【完了】

- [x] 選定したデバイスの初期化（`SerialPort::init()`, `VgaTextDriver::init()`）
- [x] 基本的な読み取り・書き込み処理（`write_byte`, `write_str`, `read_byte`）
- [x] 必要な割り込み処理（割り込み有効化レジスタ制御）
- [x] デバイス状態の確認（LSR Transmitter Empty / Data Ready フラグ確認）
- [x] エミュレーターまたは実機で動作確認する（ホストMockテストおよびQEMU連携）

#### Driver Phase 3 — 安定性・拡張 【進行中】

- [x] エラー・タイムアウト処理（送信ビジー待ちの bounded loop timeout 実装）
- [x] リソース解放・停止処理（`shutdown()` による割り込みマスクとクリーンアップ）
- [ ] 複数デバイスへの対応（PS/2 キーボード・マウス、タイマー等の追加）
- [x] テスト・デバッグ手順の整備（ホスト `cargo test` によるレジスタI/O検証）
- [x] ドライバー開発者向け文書の作成（`docs/OS_DRIVER_DESIGN.md`）

---

## 5. OSとドライバーの依存関係

現在の開発段階：

```text
[完了] OSの仕様策定 (Phase 0)
    ↓
[完了] ブート・カーネルの基本実装 (OS Phase 1 / crates/codebot-kernel)
    ↓
[完了] 割り込み・メモリ・デバイス管理の基盤 (GDT/IDT/mm基盤)
    ↓
[完了] ドライバーAPI / ドライバーモデルの設計 (Driver Phase 0/1)
    ↓
[完了] 最初のドライバーを実装 (UART & VGA / crates/codebot-drivers)
    ↓
[進行中] OSとドライバーを統合してテスト (QEMUスクリプト & ホストテスト)
    ↓
[次期] 対応デバイス・OS機能を拡張 (メモリ管理・PS/2キーボード)
```

---

## 6. 安全性・品質方針

- 最初は仮想マシンやエミュレーター（QEMU）でテストする。
- ホスト環境（Windows/macOS/Linux）で `cargo test` によるハードウェアシミュレーションテストを常時実行可能にする。
- カーネルパニック時はシリアル出力とVGA画面の両方に詳細な診断ログを出力し、CPUを安全に `hlt` 停止させる。
- ハードウェアI/O待ちにはタイムアウト上限を設け、無限ループ・ハングを防止する。
- 外部コードを利用する場合はライセンスと出所を確認する。

---

## 7. 進捗管理

各項目は、実際の進捗に合わせて状態を更新する。

| 状態 | 意味 |
|---|---|
| Planned | 予定・構想段階 |
| In Progress | 開発中 |
| Blocked | 前提条件や問題により停止中 |
| Completed | 実装・テスト完了 |
| Deferred | 一時的に延期 |

---

## 8. 次にやること

OS Phase 2 および Driver Phase 3 をさらに推し進めるため、次の実装を進める。

1. **メモリ管理 (FUT-OS-002):** 物理フレームアロケータ（BitmapまたはBumpアロケータ）とページテーブルの実装
2. **キーボードドライバー (FUT-DRV-002):** PS/2 キーボードドライバーとIDT割り込みハンドラ（IRQ 1）の実装
3. **タイマー割り込み:** PIT（Programmable Interval Timer）による定期チックとスケジューラ準備

---

## 9. 変更履歴

| バージョン | 日付 | 内容 |
|---|---|---|
| 0.1.0 | 2026-11-04 | 独自OS・独自ドライバー開発予定を追加 |
| 0.2.0 | 2026-11-23 | CodeBot OS (x86_64) およびドライバー基盤 (16550 UART, VGA) の実装完了を反映。OS Phase 0/1、Driver Phase 0/1/2 を完了へ更新 |
