## ADDED Requirements

### Requirement: 公開依存と品質基準

The desktop release SHALL resolve published sibling dependencies and enforce the existing AST limits.

#### Scenario: 公開版の取り込み

- **WHEN** アプリと補助ツールの依存を解決する
- **THEN** シリーズの外部 crate は公開レジストリから取得でき、関数 30 行と本番ファイル 200 行の検査が成功する

### Requirement: 中断した検証の後処理

The scratch runner SHALL retain active directories and only reclaim abandoned directories with verified identity.

#### Scenario: 前回の実行が中断した場合

- **WHEN** 次の検証を起動する
- **THEN** 所有情報が一致し使用が終了した領域だけを回収し、使用中または入れ替わった領域を保持する

### Requirement: Linuxbrew 配布確認

The release tooling SHALL preserve the CLI smoke test in both Linuxbrew formulae.

#### Scenario: 最新版と版指定 Formula の更新

- **WHEN** リリース処理が配布先を更新する
- **THEN** 両方の Formula でインストール済みの CLI を使うテストと標準書式が維持される

### Requirement: macOS でのローカル画像の更新

The application SHALL detect replacement of a watched image when macOS delays file events.

#### Scenario: 監視対象の画像が上書きされた場合

- **WHEN** 同じサイズと更新時刻の画像に上書きされ、ネイティブ通知が遅れる
- **THEN** 登録済みの画像の変更を検出し、無関係な画像のキャッシュを保持する
