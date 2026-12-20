# Docker の依存キャッシュ

通常の `just check-platforms` ではコンパイル結果を共有しない。自分で確認した
`release/*` ブランチで、未コミットの変更がない場合に限り次のように実行する。
未信頼の PR では有効化しない。CI、分離した HEAD、別の Rust wrapper を検出すると停止する。

```sh
KATANA_DOCKER_CACHE_MODE=trusted KATANA_DOCKER_CACHE_TRUSTED=1 just check-platforms
```

既存の registry、OS 別 target、xwin、sweep と検査項目を維持する。検証イメージを再ビルドし、
コンテナの CPU と UID から外部 volume の名前を決める。イメージの更新後も同じ領域を使う。
ホストのキャッシュや認証情報をマウントしない。UI の実行用コンテナは対象外。

crates.io の依存のうち非増分の lib と rlib だけを sccache に渡す。プロジェクト本体、
ビルドスクリプト、カバレッジ計測、最終成果物は共有しない。Linux と Windows は同じ
volume を使い、コンパイラとターゲット、オプションなどを含むキーで区別する。
上限は既定で64 MiB。変更する場合は `KATANA_DOCKER_CACHE_SIZE=512M` のように指定する。

実行中は volume 上のファイルを flock でロックする。競合した側は共有せず検査を続ける。
サーバーはコンテナ固有のソケットで管理する。異常終了してもカーネルがロックを解放する。

## 再現手順

```sh
docker build -t katana-cache-linux platforms/linux/ci
docker build -t katana-cache-windows platforms/windows/ci
python3 -B scripts/ci/docker_cache_lifecycle.py --linux katana-cache-linux --windows katana-cache-windows
TMPDIR="$PWD/tmp" just with-scratch python3 -B scripts/ci/docker_cache_measure_fixture.py \
  --linux katana-cache-linux --windows katana-cache-windows --output tmp/cache-measure-$(date +%s)
```

最初の検査は Compose の設定を照合し、一時コンテナの同時起動、強制終了、再取得を試す。
計測は一時 volume を作り、毎回空の target から同じ小規模ライブラリを2並列でビルドする。
出力先に Cargo.lock、各実行のログ、summary.json を保存する。

## 2026年12月20日の実測

Linux aarch64、Rust 1.100.1、sccache 0.22.0。Cargo.lock の SHA-256 は
`0bf2f695ab5e48575280ae069e2692bd7b9d7232d97d5ebfa6e32004b01c6549`。
Linux の共有無効時は5.394秒。時間にはコンテナの起動と終了を含む。

| 上限 | 初回の秒数 | 再実行の秒数 | 初回の hit / miss | 再実行の hit / miss | 使用量 KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 8 MiB | 5.293 | 4.639 | 0 / 15 | 0 / 15 | 6,276 |
| 64 MiB | 5.004 | 1.370 | 0 / 15 | 15 / 0 | 20,184 |
| 512 MiB | 4.981 | 2.139 | 0 / 15 | 15 / 0 | 20,184 |

8 MiB では初回終了時のファイル数が16から4に減り、再実行時に全件を再コンパイルした。
全件を再利用できた最小の候補を既定値とした。全ワークスペースでの最適値は未計測。

512 MiB のまま最適化を変更すると0件ヒット、15件ミスで13.037秒、39,420 KiB。
同じ領域で cargo xwin check を使い Windows x86_64 MSVC に切り替えると初回は0件ヒット、
15件ミス、再実行は15件ヒット、0件ミスで46,212 KiB。初回316.918秒は MSVC の取得を
含むため、再実行の1.255秒との差をコンパイル時間の短縮として扱わない。
