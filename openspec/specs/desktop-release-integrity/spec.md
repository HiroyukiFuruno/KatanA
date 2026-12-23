# desktop-release-integrity Specification

## Purpose

KatanA のデスクトップ版について、公開済みの依存関係、品質検査と配布物の要件を定める。文書の読み込み中にタブを閉じる場合や同じ文書を開き直す場合の動作、ローカル画像の更新検知、一時ファイルの保持と回収も対象とする。

## Requirements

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

#### Scenario: 画像の親フォルダが改名された場合

- **WHEN** FSEvents の配信が遅れている間に監視中のフォルダの名前が変わる
- **THEN** macOS のディレクトリ通知から元のフォルダとその配下の監視を解除し、他のフォルダの監視は維持する

### Requirement: Office 読み込み中の終了

The application SHALL cancel an in-progress Office open when its surface closes.

#### Scenario: PPTX の初回変換中に閉じた場合

- **WHEN** 初回変換プロセスの起動後、表示前に文書を閉じる
- **THEN** 5秒以内に変換プロセスが終了し、同じ文書を再度開いて表示できる

### Requirement: ローカル文書の再表示

The application SHALL reuse validated DOCX and PPTX conversions only within the current application session.

#### Scenario: 同じ文書を開き直す場合

- **WHEN** ローカルの DOCX または PPTX を同じ起動中に再び開く
- **THEN** 原本と変換条件が一致すれば、非公開の一時領域に保存した変換結果を再利用できる
- **AND** 原本の更新時は再変換し、アプリの通常終了時には一時領域を削除する

#### Scenario: アプリ内更新で再起動する場合

- **WHEN** 変換結果を使用中に更新用プログラムの起動に成功する
- **THEN** アプリの終了前にプレビューの処理を取り消し、通常終了時と同じ手順で変換結果を削除する
- **AND** 更新用プログラムの起動に失敗したときは、開いているタブと変換結果を引き続き利用できる

#### Scenario: 一時保存が利用できない場合

- **WHEN** 保存先の初期化や容量確保に失敗した場合、または保存内容が破損している場合
- **THEN** 変換元の一致を維持したまま通常の変換を行い、取消やワーカーの異常を成功扱いしない
- **AND** リモートの文書、PDF、XLSX にはこの一時保存を使用しない
