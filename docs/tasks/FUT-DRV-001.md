# [FUT-DRV-001] 最初の独自ドライバーの対象とインターフェースを決める

<!-- codebot-task:FUT-DRV-001 -->

- 優先度: 将来構想（ドライバープロジェクト Phase 0・1・2）
- 状態: 完了（2026-11-23）。ドライバー基盤（`crates/codebot-drivers`）および16550 UART・VGAテキストバッファドライバーを実装・検証完了。
- 依存: FUT-OS-001
- 根拠: `OSS_CodeBot_ROADMAP.md`のFUT-DRV-001、Driver Phase 0/1/2、詳細設計書 `docs/OS_DRIVER_DESIGN.md`

既存ロードマップのドライバー構想を追跡する親タスク。対象デバイスを選定し、ドライバー基盤と最初のドライバーを実装した。

完了条件:

- [x] 最初のデバイス1つ、対象OS/CPU、バス、仕様書、実装言語、ライセンスを決定する。（16550 UART COM1: 0x3F8, VGA 80x25: 0xb8000, CodeBot OS x86_64, Rust no_std, MIT/Apache-2.0）
- [x] 登録・初期化・読み書き・停止・エラーのインターフェースと、割り込み/DMA/MMIOの要否を記録する。（`Driver`, `CharOutput`, `CharInput`, `PortIo`, `DriverError`, `DriverStatus` を定義）
- [x] エミュレーターまたは専用の実機環境での検証方法を決める。実機書き込みは対象と手順を事前確認する。（QEMU x86_64 および `MockPortIo` / `MockVgaBuffer` によるホスト単体テスト環境を整備）
- [x] 検出・初期化・I/O・タイムアウト・リソース解放・OS統合の子タスクを、前提条件と完了条件付きで作る。（Scratchレジスタ検知、115200ボーレート初期化、タイムアウト付き送信、割り込みマスク停止、MultiplexedConsoleによるOS統合完了）

2026-11-23の実装成果:
- `crates/codebot-drivers` を新規作成。16550 UARTドライバー、VGA 80x25 テキストバッファドライバー、`PortIo` 抽象化層、`DriverManager`、`MultiplexedConsole` を実装。
- ホスト環境でハードウェアレジスタI/Oの挙動を検証する単体テスト（UARTスクラッチ検知、送信、VGAスクロール）を実装。
- 次期タスクとして `FUT-DRV-002: PS/2キーボードドライバーとIRQ 1割り込み処理の実装` へ継続。
