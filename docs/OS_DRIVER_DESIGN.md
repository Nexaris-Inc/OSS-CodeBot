# CodeBot OS & 独自ドライバー 設計仕様書

> **文書状態:** 実装・初版策定  
> **バージョン:** 0.1.0-alpha  
> **最終更新:** 2026-11-23  
> **対象リポジトリ:** https://github.com/Nexaris-Inc/OSS-CodeBot  
> **関連タスク:** [FUT-OS-001](tasks/FUT-OS-001.md), [FUT-DRV-001](tasks/FUT-DRV-001.md)  
> **ロードマップ:** [OSS_CodeBot_ROADMAP.md](../OSS_CodeBot_ROADMAP.md)

---

## 1. 概要と目的

本書は、`OSS_CodeBot_ROADMAP.md` で計画された「独自OSの開発 (FUT-OS-001)」および「独自ドライバーの開発 (FUT-DRV-001)」の基本設計、アーキテクチャ、実装仕様をまとめた技術仕様書である。

CodeBot OS は、AIコードエージェントや自律型タスク実行環境を安全かつ予測可能にホストすることを目的とした、Rust製のマイクロカーネル指向オペレーティングシステムである。

---

## 2. 確定仕様 (Phase 0 決定事項)

ROADMAP.md「3.2 仕様策定で決めること」「4.2 仕様策定で決めること」に基づき、以下の仕様を決定・固定した。

| 項目 | 決定内容 | 決定理由 |
|---|---|---|
| **OS名称** | CodeBot OS | リポジトリのビジョンと一貫性を持たせる |
| **開発言語** | Rust (`#![no_std]`, Edition 2021) | メモリ安全性、型システム、no_std bare-metal適性 |
| **対象アーキテクチャ** | `x86_64` (Flat 64-bit Long Mode) | QEMUおよび主要PCハードウェアでの検証容易性 |
| **対象機器** | QEMU / KVM 仮想マシン、標準PC互換機 | 再現可能なエミュレーター検証環境の確保 |
| **ブート方式** | Multiboot2 Specification 準拠 | QEMU `-kernel` 直接起動およびGRUB2/UEFIとの親和性 |
| **カーネル設計** | モジュラー・マイクロカーネル | カーネルコア (`codebot-kernel`) とドライバー (`codebot-drivers`) の明確な分離 |
| **最初のドライバー** | 16550 UART (COM1: 0x3F8)<br>VGA Text Buffer (0xb8000) | ブート直後からのシリアルログ出力および画面表示による高信頼診断 |
| **ドライバーモデル** | トレイトベース (`Driver`, `CharOutput`, `CharInput`) | 動的ポリモーフィズムおよび静的ディスパッチの両立 |
| **ライセンス** | MIT / Apache-2.0 (デュアルライセンス) | オープンソース標準ライセンスに準拠 |

---

## 3. クレート構造とアーキテクチャ

CodeBot OS は、ワークスペース配下の2つの独立したRustクレートで構成される。

```text
crates/
├── codebot-drivers/             # ハードウェアドライバー抽象化およびコア実装
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # no_std エントリ、エクスポート
│       ├── traits.rs           # Driver, CharOutput, CharInput, DriverStatus, DriverError
│       ├── io.rs               # PortIo トレイト (NativePortIo, MockPortIo)
│       ├── serial.rs           # 16550 UART シリアルポートドライバー (COM1/COM2)
│       ├── vga.rs              # VGA 80x25 テキストバッファドライバー (0xb8000)
│       └── manager.rs          # DriverManager, MultiplexedConsole (同時出力)
│
└── codebot-kernel/              # カーネル本体
    ├── Cargo.toml
    ├── linker.ld               # 1MB境界配置のx86_64 ELFリンカスクリプト
    ├── x86_64-codebot_os.json   # ベアメタルクロスコンパイルターゲット仕様
    └── src/
        ├── lib.rs              # カーネル初期化関数 kernel_init(), 公開API
        ├── main.rs             # _start エントリポイント
        ├── version.rs          # OS名称、バージョン、バナー生成
        ├── console.rs          # グローバルコンソール (kprint!, kprintln!)
        ├── panic.rs            # #[panic_handler] (シリアル・VGA両方への診断出力)
        ├── arch/               # CPUアーキテクチャ依存部
        │   └── x86_64/
        │       ├── cpu.rs      # hlt, cli, sti 等の低レベル命令
        │       ├── gdt.rs      # Global Descriptor Table (64-bit Flat Model)
        │       └── idt.rs      # Interrupt Descriptor Table (256エントリ)
        ├── mm/                 # メモリ管理基盤 (PageSize: 4096B)
        └── boot/               # ブート規格対応
            └── multiboot.rs    # Multiboot2 ヘッダー定義
```

---

## 4. ブートシーケンス (OS Phase 1 実装)

QEMUまたはブートローダーから制御を受け取った後の初期化シーケンスは以下の通りである。

```text
[QEMU / Bootloader]
       │
       ▼
_start (crates/codebot-kernel/src/main.rs)
       │
       ▼
kernel_init() (crates/codebot-kernel/src/lib.rs)
       │
       ├─► 1. コンソールハードウェア初期化
       │      ├─ 16550 UART (COM1: 0x3F8, 115200 baud, 8-N-1)
       │      └─ VGA Text Display (0xb8000, 80x25, 前景LightCyan/背景Black)
       │
       ├─► 2. スタートアップバナーの表示 (kprint!)
       │      "CodeBot OS (Nexaris-Inc) - Version 0.1.0-alpha"
       │
       ├─► 3. x86_64 CPUアーキテクチャ初期化
       │      ├─ GDT (Global Descriptor Table: Null, Code, Data)
       │      └─ IDT (Interrupt Descriptor Table: 256 entries)
       │
       ├─► 4. メモリ管理基盤初期化 (mm::init)
       │
       ▼
halt_loop() (CPUを安全にhlt状態にして外部割り込みを待機)
```

---

## 5. ドライバーモデルとインターフェース (Driver Phase 1 & 2 実装)

### 5.1 ライフサイクルインターフェース (`Driver`)

```rust
pub trait Driver {
    fn name(&self) -> &'static str;
    fn driver_type(&self) -> DriverType;
    fn init(&mut self) -> Result<(), DriverError>;
    fn shutdown(&mut self) -> Result<(), DriverError>;
    fn status(&self) -> DriverStatus;
}
```

### 5.2 文字入出力インターフェース (`CharOutput`, `CharInput`)

```rust
pub trait CharOutput {
    fn write_byte(&mut self, byte: u8) -> Result<(), DriverError>;
    fn write_str(&mut self, s: &str) -> Result<(), DriverError>;
    fn flush(&mut self) -> Result<(), DriverError>;
}

pub trait CharInput {
    fn read_byte(&mut self) -> Result<Option<u8>, DriverError>;
}
```

### 5.3 ポートI/Oの抽象化 (`PortIo`)

実機でのインラインアセンブリ (`inb`/`outb`) と、ホスト環境での単体テスト用 `MockPortIo` を分離。これにより、QEMUや実機が手元にないCI環境やWindows/macOS環境でも `cargo test` によるハードウェア通信ロジックの完全検証が可能となっている。

---

## 6. ビルドおよびエミュレーター実行手順

### 6.1 ホストテスト (単体テスト実行)

```sh
cargo test -p codebot-drivers
cargo test -p codebot-kernel --lib
```

### 6.2 ベアメタルカーネルのビルド

```sh
# target/x86_64-unknown-none のインストール (初回のみ)
rustup target add x86_64-unknown-none

# カーネルELFバイナリのビルド
cargo build -p codebot-kernel --target x86_64-unknown-none
```

### 6.3 QEMUエミュレーターでの起動

同梱のスクリプトで即時起動可能：

```sh
python scripts/os/run_qemu.py --build
```

シリアル出力のみ（ヘッドレス）で実行する場合：
```sh
python scripts/os/run_qemu.py --serial-only
```

---

## 7. 安全性・品質管理

- **Panic時の安全停止**: `#[panic_handler]` が発動した場合、シリアル出力とVGA画面の両方にパニック発生箇所のファイル名・行番号・メッセージを即座にダンプし、`hlt_loop` に移行してハードウェアの暴走を防ぐ。
- **bounded timeout**: シリアル送信などのループには上限回数カウンタ (`timeout`) を設け、無限ハングを防止。
- **メモリ競合防止**: `SpinMutex` によるアトミック操作で、シングルコア・割り込み下でのコンソール競合を排他制御。
