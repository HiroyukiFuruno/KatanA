## MODIFIED Requirements

### Requirement: 公開依存と品質基準

The desktop release SHALL resolve published sibling dependencies, enforce existing AST limits and check implementation files, tests and scripts against the 200-line limit.

#### Scenario: 公開版の取り込み

- **WHEN** アプリと補助ツールの依存を解決する
- **THEN** シリーズの外部 crate は公開レジストリから取得でき、関数 30 行と本番ファイル 200 行の検査が成功する

#### Scenario: 行数超過の検出

- **WHEN** コミット、PR、統合、配布の各段階で実装を検査する
- **THEN** 200行を受理し、201行を拒否する。拡張子が Dockerfile のビルド定義も対象とする

#### Scenario: 未取得の iCloud ファイルを Mac で表示する

- **WHEN** プレビューするファイルが未取得であると macOS が報告する
- **THEN** 取得完了後に開き、PNG の画素、文書のページまたはセルが初回と再表示で一致する
- **AND** 取り消し・取得失敗・時間切れでは空の入力をデコードや文書の検証に渡さない

#### Scenario: 日本語のルール解説を開く

- **WHEN** 日本語の診断から Docs を開く
- **THEN** 公開済みの日本語 Markdown を取得し、ブラウザーからも同じルールの解説を開ける

#### Scenario: macOS でファイルの通知登録が遅れている間に画像を表示する

- **WHEN** 親フォルダの監視が始まり、画像ごとに変更を検査できる状態で FSEvents の登録が完了していない
- **THEN** 登録完了を待たず最初の PNG の画素を表示し、登録中の上書きやフォルダ移動も検出する

#### Scenario: Office 文書の一時保存先が失われた後に開き直す

- **WHEN** 変換結果の一時保存先が見つからず、ワーカーが利用でき、原本に変更がない
- **THEN** 一時保存先を使わずに原本を再変換し、初回と同じページを表示する
- **AND** 取り消された処理を再開せず、ワーカーの欠落や原本の変更はエラーとして扱う
