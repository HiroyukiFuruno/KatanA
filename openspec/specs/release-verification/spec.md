# release-verification Specification

## Purpose

公開元と配布物の対応、任意の配布先への登録を検証する。

## Requirements

### Requirement: 公開元と証跡の一致

The release SHALL admit only verifiable results for the intended source and execution conditions.

#### Scenario: 手動の版更新

- **WHEN** 手動の公開処理が版更新のコミットを生成する
- **THEN** 起点、版変更、実行、タグ、配布物を照合し、一致しない証跡を拒否する

#### Scenario: 検証結果を再利用する場合

- **WHEN** 成功結果の入力、環境、出所、有効期限のいずれかを確認できない
- **THEN** 成功として扱わず検査を再実行するか公開を止める

### Requirement: 任意の WinGet 登録

The publisher SHALL avoid duplicate submissions and report sanitized target status.

#### Scenario: 既存の版または提出が見つかった場合

- **WHEN** 同一パッケージの対象版が既に登録済みまたは提出中である
- **THEN** 重複送信を避け、理由を記録する

#### Scenario: 参照や提出を拒否された場合

- **WHEN** 同期状況を取得できないか参照作成が拒否される
- **THEN** 機密情報を含めずに判明した理由を記録し、製品公開と個別に結果を示す
