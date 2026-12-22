## MODIFIED Requirements

### Requirement: 公開依存と品質基準

The desktop release SHALL resolve published sibling dependencies, enforce existing AST limits and check implementation files, tests and scripts against the 200-line limit.

#### Scenario: 公開版の取り込み

- **WHEN** アプリと補助ツールの依存を解決する
- **THEN** シリーズの外部 crate は公開レジストリから取得でき、関数 30 行と本番ファイル 200 行の検査が成功する

#### Scenario: 行数超過の検出

- **WHEN** コミット、PR、統合、配布の各段階で実装を検査する
- **THEN** 200行を受理し、201行を拒否する。拡張子が Dockerfile のビルド定義も対象とする
