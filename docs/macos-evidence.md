# Apple Silicon の検査と GitHub Actions の判定

## Draft での標準手順

1. 所有者の同じリポジトリで、最新の master を取り込んだ署名済みの release ブランチを使う。未追跡を含めて変更がないことを確認する。
2. 指摘を反映した最終 Draft で `rtk proxy just mac-evidence <PR番号>` を実行する。提出前の試行には `rtk proxy python3 -B scripts/ci/mac_evidence/collect.py <PR番号>` を使う。
3. 通常の検査、Office ワーカーを含むワークスペース試験、静的検査、HTML 採取、画面試験、カバレッジと検査対象の比較が成功すると、所有者のコメントを投稿して同じ内容を取得し直す。失敗時は投稿しない。ログと画像は `tmp/mac-evidence/` に残る。原因を解消してから再検査する。
4. 指摘が残っていないことを確認して Ready にする。同じ入力に有効な投稿がある間は再提出しない。base や head が変わったら改めて検査する。

文書など従来の範囲判定で製品検査を要しない変更には不要。ローカルの対象環境が使えないときは、通常通り GitHub の Mac で検査する。

## Linux で何を判定するか

所有者の GitHub アカウントが実行内容を正しく報告することを前提にする。独立した機器認証は行わない。生ログ、画像、ファイル名、ローカルのパスや環境変数は提出しない。
Linux は投稿者と投稿先、未編集であること、開始から24時間以内であること、実行順、各終了コード、所要時間、ログと画像のハッシュ形式、検査数と達成率を確認する。
対象リポジトリ、PR、base と head、ツリー、ロックファイル、ワークフロー、検査計画を照合する。Ready の仮マージと master への実マージはいずれも両親とツリーの一致が必要。

| 条件 | 動作 |
| --- | --- |
| 本人の有効な証跡が1件 | Linux でテストと静的検査の証跡を再取得し、それぞれの必須チェックに投稿番号とダイジェストを記録する。公開前検査も Linux で実行する |
| なし、複数、期限切れ、変更、対象外の環境、API 取得失敗 | GitHub の Mac を割り当て、従来の検査を実行する |
| 判定後の再取得時に消失・変更 | 当該チェックを失敗させ、原因確認後にワークフロー全体を再実行する |
| master の手動 CI | 既存の3 OS の検査を実行する |

Windows と Linux のテスト、依存監査、CodeQL、配布物の作成・署名・起動・公開確認は対象外。公開判定は同じ検査結果を参照する2件の成功を要求する。

## 検査を更新するとき

検証した環境は macOS 27 arm64、Rust stable 1.100.1、カバレッジ用 1.99.1 と llvm-tools-preview、cargo-llvm-cov 0.9.1、cargo-sweep 0.8.0、Python 3.14、just 1.59.0。git、gh、rtk、Bun と通常の開発環境も必要。
変更時は `plan.py` と実際のワークフローのコマンド、環境、検査項目を比較し、`test_plan.py` のダイジェストと `receipt.py` の基準を同時に点検する。
`rtk proxy python3 -B -m unittest discover -s scripts/ci/mac_evidence -v` と `rtk proxy python3 -B scripts/release/test_ci_run_receipt.py` で拒否条件を確認する。
