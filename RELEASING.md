# リリース手順

## GitHub Releases

Cargo.toml の version を新しい X.Y.Z に上げ、 Cargo.lock も更新して main に push します。全 OS のビルドとテストが成功すると、未作成のタグ vX.Y.Z とリリースを作成します。同じバージョンの通常の push では再公開しません。バージョンに一致する新しいタグを直接 push しても公開できます。公開後は Windows でインストールを検証します。

## crates.io

同じ [Build noy](https://github.com/shgnaka/noy/actions/workflows/build.yml) の中で、 GitHub Release の作成直後に同じコミットから自動公開します。 Windows のインストール検証も並行して実行します。公開前に `cargo publish --locked --dry-run` でパッケージを検証します。ワークフローだけを変更し、既存のバージョンのまま main に push した場合は、予行と認証確認まで実行します。手動実行では公開しません。

[Trusted Publishing 設定](https://crates.io/crates/noy/settings) はリポジトリ `shgnaka/noy` 、ファイル名 `build.yml` 、環境 `crates-io` に限定しています。認証には GitHub Actions の OIDC で取得した短期トークンを使います。固定の API トークンは不要です。

両サービスへの公開は別々に確定します。 GitHub Release 作成後に crates.io への公開が失敗したら、まず [バージョン一覧](https://crates.io/crates/noy/versions) を確認します。未公開なら元の実行の「Re-run failed jobs」で失敗したジョブだけを再実行します。全体を再実行すると既存タグのため公開がスキップされます。公開済みのバージョンは上書きできません。

公開後は `cargo install noy --locked` と `noy --version` で確認します。
