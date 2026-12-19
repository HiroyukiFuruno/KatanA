## Why

アプリと画面キャプチャの依存を公開済みの安定版に揃える。長い関数の検出を含む新版 KAL の規則を維持し、検証プロセスが中断された場合も次の実行で作業領域を安全に回収する。

## What Changes

- 公開レジストリからシリーズ依存と推移依存を更新し、画像・Markdown・ファイル監視の API 変更を利用箇所で吸収する。
- 本体とテストの長い関数を責務に沿って整理し、同一基準で検査する。
- 作業領域の生存確認と Linuxbrew の配布契約を検証する。

## Capabilities

### New Capabilities

- `desktop-release-integrity` 依存取得から中断時の後処理、配布までを検証する。

### Modified Capabilities

既存の機能要件に変更はない。

## Impact

Cargo ワークスペース、画面キャプチャ、AST 検査、検証用スクリプト、リリース用 Formula 生成処理に影響する。
