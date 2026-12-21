## DoR

公開済み KAL 0.6.0、KMM 0.2.5、KML 0.20.4 を取り込む。#419、#440、#447 の受入条件を維持し、未公開の変更を必要とする別 Issue は依存先の公開状況を確認する。

## Branch Rule

- 対象版の `release/v0.22.51` を共有し、各タスクの目的・担当・変更範囲・検証結果を記録する。
- コミットは関心事単位にする。Draft PR はリリース時に `master` 宛てに1件作る。

## 1. 依存更新と配布準備

- [x] 1.1 主担当が本体と補助ツールで公開依存と lockfile を照合する。
- [x] 1.2 主担当が中断時の回収と Formula の生成をテストする。

KAL 0.6.0、KMM 0.2.5、KML 0.20.4、KRR 0.4.26 を公開レジストリから取得した。KDV #72 の公開版 0.5.15 が指定する UI Core は 0.8.4。#440 は macOS で7件成功・対象外1件、#447 は通常版と版指定版の Formula 生成を確認した。

- [x] 1.3 主担当が #386 の初回 Office 読み込み中の取消を KDV 0.5.15 に伝え、閉じた文書の処理終了と再オープンを検証する。

HTML・DOCX・XLSX・PPTX を閉じるとワーカー数とキャッシュがゼロに戻り、次回描画まで1〜2ミリ秒だった。実際の PPTX 読み込み中の取消、プロセス終了、再オープンとタイムアウトの識別を含めて7件成功した。

## 2. 検査と設計

- [x] 2.1 主担当が KAL 0.6.0 で初期値を計測。関数長の超過は Core 8、Linter 8、Platform 21、UI 492。
- [x] 2.2 Core、Linter、Platform の各担当が長い処理を責務ごとに分離し、個別に確認する。
- [x] 2.3 UI の描画、入力、状態管理とテストを領域別に整理し、主担当が統合検査を実施する。
- [x] 2.4 主担当が notify 9.0.1 で画像の差し替えとフォルダ移動を検証する。公開前の全体検査は 4.4 で行う。
- [x] 2.5 主担当が #448 の macOS 通知遅延時の再検知、他画像のキャッシュ保持、監視解除を検証する。

画像更新の関連101件が成功。#450 の公開段階別チェックでは26件が成功した。

2026年12月20日、3b97c568 で本体・画面キャプチャ・描画計測の公開依存を再検査した。各 lockfile の SHA-256 と取得した配布ファイルの照合はそれぞれ964件、975件、83件が一致した。現在の制約内で更新候補は各0件。eframe と egui_kittest を 0.38.1 にすると、本体と画面キャプチャの両方でカーソルと Windows の描画サイズを修正した同梱ライブラリが外れるため、両方を 0.38.0 に維持した。

Issue #451 では親プロセスで Cargo 出力先と計測先を指定した回帰検査を含め、公開手順・一時領域などの検査は29件成功、macOS 対象外1件。テスト一覧と計測の検査は29件成功。#447 の通常版と版指定版の Formula は brew style で指摘なし。

KAL での関数長違反は0件。外部テスト宣言の後に本番コードが続く場合を対象に、200行・30行の受入と201行・31行の拒否を確認した。3b97c568 で AST 検査31件が成功し、変更した実装コードは200行以内。全域の物理行数検査では未変更の107件に超過が残る。

- [x] 2.6 主担当が #452 の Docker 依存キャッシュを検証し、手順と測定条件を [検証記録](https://github.com/HiroyukiFuruno/KatanA/blob/v0.22.51/docs/docker-dependency-cache.md) にまとめた。

Linux の再利用は8 MiB で0/15件、64 MiB と512 MiB で15/15件。Windows の初回と最適化変更時は全件再コンパイルした。実コンテナで競合、中断と再起動を確認。#451 の一時プロジェクトは親の Cargo ワークスペースから分離し、関連検査107件のうち105件が成功、2件は OS 対象外。

- [x] 2.7 ローカル DOCX と PPTX の変換結果を起動中だけ再利用し、内容の変更、保存データの破損、取消、通常終了時の消去を検証した。

公開済み KDV 0.5.15 での比較基準を記録した。macOS arm64 の release 設定で同じ実ワーカーと同梱の代表文書を使い、別プロセス3回でタブ選択からフレーム取得までを計測。初回と再表示の中央値は DOCX が1,410ミリ秒と220ミリ秒、PPTX が1,271ミリ秒と227ミリ秒だった。事前の単発計測では DOCX 初回は3,619ミリ秒。開発ビルドでは再表示が通常の変換より遅い場合もあった。

実ワーカーで10件成功、外部データが必要な5件は既定で除外。PPTX の起動監視は子プロセスの実行ファイルを再取得するように修正し、取消から終了まで30ミリ秒。AST 検査31件と Clippy が成功した。

- [x] 2.8 主担当が [KDV 0.5.16](https://github.com/HiroyukiFuruno/katana-document-viewer/releases/tag/v0.5.16) の公開を確認し、本体と画面検査を更新して同条件で再計測した。

公開タグと配布 crate のコミット da18d81d が一致し、レジストリの SHA-256 と配布ファイルを照合した。両方の lockfile で KUC 0.8.5、KRR 0.4.26、libc 0.2.192 を単一版で解決した。本体964件、画面検査975件、描画計測83件の配布ファイルが lockfile と一致し、各制約内の追加更新は0件だった。

macOS arm64 の release 設定で、同じ代表文書を別プロセス3回で計測した。初回と再表示の中央値は DOCX が1,221ミリ秒と51ミリ秒、PPTX が1,075ミリ秒と49ミリ秒。別の事前計測で DOCX の初回は3,935ミリ秒だった。初回の遅延が解消したとは判断しない。別途取得した実行記録では変換プログラムの確認8回のうち全体を読み込んだのは1回だった。

実ワーカーの検査は10件成功し、外部入力を指定する5件は既定で対象外。原本変更時の再変換、表示内容の一致、破損時の復旧、終了時の削除を確認した。同梱の代表 PPTX の読み込みを取り消してから29ミリ秒でワーカーが終了し、再表示にも成功した。

- [x] 2.9 主担当が更新スクリプトの分離後に残った旧関数を削除し、生成結果でパスの扱いを検証した。

[Windows の Lint](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50608918137/job/156160640707) で未使用関数を検出し、Windows 向けの本体で同じエラーを再現した。アプリと変換プログラムのパス、作業フォルダ名に含まれる引用符を実際の PowerShell 出力で検証した。パス内の文字列を置換記号として再解釈する問題も修正し、3 OS の出力で再現した3件の解消と通常の9件の出力一致を確認した。対象モジュールの本体とテストは各 OS 向けの Clippy で指摘なし。PR を Draft に戻した際に中断された検査は、新しいコミットで再度実行する。

- [x] 2.10 [更新による再起動時の指摘](https://github.com/HiroyukiFuruno/KatanA/pull/453#discussion_r4992348120) を受け、アプリ終了前に変換済み文書を削除する処理を共通化した。

実際に PPTX を表示した子プロセスで、更新用プログラムを起動して親が終了した後も変換先が残ることを再現した。修正後は同じ検査で削除を確認した。起動に失敗したときは同じタブと保存先が残り、変換データの容量も変わらない。

- [x] 2.11 [Windows の Docker 設定検査](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50616014947/job/156182966802) で失敗したファイル読み込みとパスの比較を修正した。

ソースと設定を UTF-8 で読み、Docker Compose に渡す全引数を配列で照合する。既定でキャッシュが無効な場合と明示的に有効にした場合を確認した。macOS では通常の実行と、バックスラッシュ・日本語・空白を含む作業パスで標準入出力を CP1252 にした実行の両方で26件ずつ成功した。

- [x] 2.12 [Linux の DOCX 初回表示](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50616014947/job/156182966789) で発生した15秒超過を再現し、開発・テスト用の照合処理を最適化した。

Linux arm64 の実ワーカーで、同梱 DOCX の初回表示5,072ミリ秒のうち4,851ミリ秒が実行ファイルの照合だった。コンテナの CPU 上限を0.5コアにすると、アプリ本体の照合だけで11,189ミリ秒かかり、初回表示が15秒を超えた。開発用プロファイルとそれを継承するテストで sha2 0.11 を最適化し、同じ上限で本体の照合は983ミリ秒、初回表示は2,702ミリ秒になった。いずれも単発の計測で、GitHub の実行環境とは異なる。変換プログラムと Cargo.lock の SHA-256 は前後で一致した。配布用設定、照合の対象、表示期限は変更していない。

- [x] 2.13 [CodeQL の指摘](https://github.com/HiroyukiFuruno/KatanA/pull/453#discussion_r4992679118) を受け、Unix のファイル所有者の取得を nix 0.32.0 の User::from_uid に移した。

UI から生ポインターの参照と固定長バッファを取り除いた。macOS で OS の id コマンドと表示名を照合し、空の名前や置換文字を含む名前では UID を表示することを確認した。本体と画面検査の依存関係を両方の lockfile を固定して確認し、macOS と Linux でユーザー検索、macOS でイベント通知が有効だった。Windows に nix の直接依存はない。

- [x] 2.14 [macOS のカバレッジ計測](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50626643183/job/156216046413) で未実行だった起動処理を検証した。

通常テストと計測中の4区分はすべて成功したが、集計で未実行の49行を検出した。すべて起動処理で、テスト時に対象モジュールを読み込んでいなかった。OS 固有のメニューとウィンドウの操作をネイティブ側にまとめ、実際の設定ファイルとワークスペースを専用の子プロセスで復元し、初回描画前の言語、アイコンと画像読み込みの設定を検証した。

Rust 1.99.1 と cargo-llvm-cov 0.9.1 を使ったローカルの限定計測で、修正後の起動処理は49行中49行、追加したテストは55行中55行を実行した。アプリの起動関連29件と UI ライブラリ1,640件が成功し、7件は既定で対象外。文書描画の指定8ファイルは各100%だった。検査対象と合格基準は維持した。

## 3. User Review Phase

- [x] 3.1 変更と試験結果を報告し、判断が必要な項目を確認する。

- [/] 公開済みの下層依存を順に取り込む。未公開のローカル依存はリリースに用いない。
- [/] 同梱の外部ライブラリは変更せず、承認された21ファイルをパスと SHA-256 の一致により識別する。
- [/] #419 の残作業は後回しとし、自動 Close の対象から外した。
- [/] KDV の性能改善版が公開されてから本体に取り込む。公開版で同じ条件の再計測、通常 push、最新 HEAD の再レビューを終えるまで Draft を維持する。

---

## KatanA CLI Entry Point

このリポジトリでは OpenSpec の実行入口として `./scripts/openspec` を使用すること。グローバルの `openspec` コマンドが見つからない場合でも未導入と判断してはならない。このラッパーは `bunx @fission-ai/openspec`、次に `npx @fission-ai/openspec` へフォールバックする。

このスキル内で `openspec ...` と書かれているコマンドは、リポジトリルートから `./scripts/openspec ...` として実行する。

## 4. Final Verification & Release Work

- [x] 4.1 対象 Issue、版、依存関係とリリース許可を確認する
- [x] 4.2 `.agents/workflows/impl-release.md` Phase 4 に従ってバージョンと日英の CHANGELOG を同期する。版更新コマンドは変更時に署名付きコミットを作る
- [x] 4.3 `docs/coding-rules.ja.md` と `$self-review` で差分を確認し、Markdown を整形・検査する
- [x] 4.4 2ac37aae の通常の push で pre-push、readiness、preflight の成功を確認した
- [x] 4.5 `release/v0.22.51` から `master` への [Draft PR #453](https://github.com/HiroyukiFuruno/KatanA/pull/453) を確認した
- [x] 4.6 `@codex review` と自己レビューを行い、強調リンクの後続要素を描画する修正を 7f1c652a に記録し、[指摘への返信と解決](https://github.com/HiroyukiFuruno/KatanA/pull/453#discussion_r4991363355) を確認した
- [x] 4.7 PR #453 の指摘3件を解決し、8d1ae00f で再レビューと自己レビューを完了した。未対応と P0/P1 がゼロであることを確認して Ready にした。
- [x] 4.8 [CI](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50644751926) と [Release Readiness](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50644751960) の必須7件が成功し、PR #453 を e4f75ffd にマージした。
- [x] 4.9 [v0.22.51](https://github.com/HiroyukiFuruno/KatanA/releases/tag/v0.22.51) を公開し、配布物の再取得、照合、起動と受入検査を完了した。
- [x] 4.10 #386、#440、#447、#448、#450、#451、#452、#454 の完了を確認し、公開記録と正式仕様に反映した。#419 は責務と境界に基づく再設計案を記載し、実装は別途継続する。
- [x] 4.11 公開コミットへの統合を確認し、ローカルの製品ブランチと Windows 検査修正ブランチを削除した。master に変更なし、stash 0件、作業ツリー1件。リモートの削除は行っていない。

## 公開と受入検査の記録

[初回の Windows ジョブ](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50660877842/job/156378649590) は unzip がないため公開前に停止した。#454 で同じ失敗を再現し、既存の Python 検査器で ZIP 直下の本体と変換ワーカーの名前・CPU 種別を確認するようにした。[PR #455](https://github.com/HiroyukiFuruno/KatanA/pull/455) は 1a84bd73 のレビュー指摘ゼロ、[CI](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50686277262) と [Release Readiness](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50686277157) の必須7件成功後にマージした。

[公開元の CI](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50702314077) は 3 OS のテスト、画面検査、複数形式の受入検査、Lint、macOS のカバレッジ、依存関係と CodeQL の検査に成功した。[公開処理](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50720118683) は同じ 54eed55a96b4dea76bbfad45c4c99a3d954744c2 の8ジョブを確認した。Windows と macOS の arm64・x86_64 で配布物の起動に成功した。

[公開後の照合](https://github.com/HiroyukiFuruno/KatanA/actions/runs/50728085084) と手元で、タグ、ソース、実行番号、試行番号、3 OS のビルド記録を照合した。配布物5件の SHA-256 は [checksums.txt](https://github.com/HiroyukiFuruno/KatanA/releases/download/v0.22.51/checksums.txt) と一致し、一覧を含む6ファイルについて GitHub の来歴証明を検証した。

[Homebrew の配布定義](https://github.com/HiroyukiFuruno/homebrew-katana/tree/a510b0b16f3213621fb94b8b01365b443a2a842a) は通常版と版指定版の Cask、Formula 全4件で版、URL、SHA-256 が一致した。Formula 2件は brew style で指摘なし。Ubuntu 26.04.1 x86_64 で実配布の変換ワーカーを引数なしで起動し、診断と終了コード64を確認した。WinGet の任意同期では参照の作成を拒否されたため、[#456](https://github.com/HiroyukiFuruno/KatanA/issues/456) で追跡する。
