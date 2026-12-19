## DoR

公開済み KAL 0.6.0、KMM 0.2.5、KML 0.20.4 を取り込む。#419、#440、#447 の受入条件を維持し、未公開の変更を必要とする別 Issue は依存先の公開状況を確認する。

## Branch Rule

- 対象版の `release/v0.22.51` を共有し、各タスクの目的・担当・変更範囲・検証結果を記録する。
- コミットは関心事単位にする。Draft PR はリリース時に `master` 宛てに1件作る。

## 1. 依存更新と配布準備

- [ ] 1.1 主担当が本体と補助ツールで公開依存と lockfile を照合する。
- [ ] 1.2 主担当が中断時の回収と Formula の生成をテストする。

## 2. 検査と設計

- [x] 2.1 主担当が KAL 0.6.0 で初期値を計測。関数長の超過は Core 8、Linter 8、Platform 21、UI 492。
- [ ] 2.2 Core、Linter、Platform の各担当が長い処理を責務ごとに分離し、個別に確認する。
- [ ] 2.3 UI の描画、入力、状態管理とテストを領域別に整理し、主担当が統合検査を実施する。

## 3. User Review Phase

- [ ] 3.1 変更と試験結果を報告し、判断が必要な項目を確認する。

---

## KatanA CLI Entry Point

このリポジトリでは OpenSpec の実行入口として `./scripts/openspec` を使用すること。グローバルの `openspec` コマンドが見つからない場合でも未導入と判断してはならない。このラッパーは `bunx @fission-ai/openspec`、次に `npx @fission-ai/openspec` へフォールバックする。

このスキル内で `openspec ...` と書かれているコマンドは、リポジトリルートから `./scripts/openspec ...` として実行する。

## 4. Final Verification & Release Work

- [ ] 4.1 対象 Issue、版、依存関係とリリース許可を確認する
- [ ] 4.2 `.agents/workflows/impl-release.md` Phase 4 に従ってバージョンと日英の CHANGELOG を同期する。版更新コマンドは変更時に署名付きコミットを作る
- [ ] 4.3 `docs/coding-rules.ja.md` と `$self-review` で差分を確認し、Markdown を整形・検査する
- [ ] 4.4 通常の push で pre-push、readiness、preflight の成功を確認する
- [ ] 4.5 `$katana-create-pull-request` で `release/v0.22.51` から `master` への Draft PR を作成または更新する
- [ ] 4.6 `@codex review` と自己レビューを行い、全指摘に対応し各スレッドに返信して解決する
- [ ] 4.7 最新 HEAD の未対応指摘と P0/P1 がゼロであれば Ready にする
- [ ] 4.8 必須 CI と Release Readiness の成功を確認し、公開の承認範囲でマージする
- [ ] 4.9 Actions、GitHub Release、配布物、checksum、受入検査を確認する
- [ ] 4.10 実際に完了した Issue と OpenSpec を更新し、`$openspec-archive-change` で整理する
- [ ] 4.11 `$branch-hygiene` でローカルの状態を再確認する。リモートの削除には明示依頼が必要
