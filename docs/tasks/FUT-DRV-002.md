# [FUT-DRV-002] PS/2 キーボードドライバーとIRQ 1割り込み処理の実装

<!-- codebot-task:FUT-DRV-002 -->

- 優先度: 将来構想（Driver Phase 3）
- 状態: 開発中（`CharInput` インターフェース定義完了、スキャンコードデコーダ設計中）
- 依存: FUT-DRV-001、FUT-OS-001
- 根拠: `OSS_CodeBot_ROADMAP.md` Driver Phase 3、`docs/OS_DRIVER_DESIGN.md`

CodeBot OS の対話型操作に向け、PS/2 コントローラ（I/Oポート 0x60, 0x64）を制御するキーボードドライバーを実装する。

完了条件:

- [ ] PS/2 データポート (0x60) およびステータスポート (0x64) からのスキャンコード読み取りを実装する。
- [ ] Scan Code Set 1/2 のデコード（ASCII文字への変換）を実装する。
- [ ] IDT IRQ 1 割り込みハンドラと連携し、キー入力をリングバッファへ蓄積する。
- [ ] エミュレーター（QEMU）でのキー入力確認とホスト単体テストをパスする。
