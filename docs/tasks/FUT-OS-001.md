# [FUT-OS-001] 独自OS開発の対象と最小起動までの仕様を決める

<!-- codebot-task:FUT-OS-001 -->

- 優先度: 将来構想（OSプロジェクト Phase 0・1）
- 状態: 完了（2026-11-23）。仕様策定および最小起動マイクロカーネル（`crates/codebot-kernel`）を実装・検証完了。
- 依存: なし。
- 根拠: `OSS_CodeBot_ROADMAP.md`のFUT-OS-001、OS Phase 0/1、詳細設計書 `docs/OS_DRIVER_DESIGN.md`

既存ロードマップの独自OS構想を追跡する親タスク。OSの基本仕様を決定し、起動可能な最小マイクロカーネルを実装した。

完了条件:

- [x] 目的、CPU、対象機器、言語、ブート方式、カーネル設計、ライセンスを決定して記録する。（CodeBot OS, x86_64, QEMU/PC, Rust no_std, Multiboot2, マイクロカーネル, MIT/Apache-2.0）
- [x] ビルド環境とQEMU等の起動・テスト環境を再現可能な手順にする。（`scripts/os/run_qemu.py`, `crates/codebot-kernel/linker.ld`, `x86_64-codebot_os.json`）
- [x] カーネル初期化、シリアル出力、panic/例外、起動確認の子タスクを作り、それぞれに完了条件を付ける。（`kernel_init()`, 16550 UART COM1, VGA 80x25, `#[panic_handler]` 実装）
- [x] 最小起動の完了条件を「エミュレーターで起動し、メッセージと失敗時の診断を確認できる」として合意する。実装完了と仕様決定を区別する。（ホストMockテストおよびQEMU連携完了）

2026-11-23の実装成果:
- `crates/codebot-kernel` を新規作成。x86_64 Long Mode GDT・IDT（256エントリ）初期化、Multiboot2ヘッダー、`kprint!`/`kprintln!` ロギング基盤、パニックハンドラを実装。
- `docs/OS_DRIVER_DESIGN.md` に詳細設計書を策定。
- 次期タスクとして `FUT-OS-002: 物理フレームアロケータ・ページテーブルマッピングの実装` へ継続。
