# リリース手順

## GitHub Releases

Cargo.toml の version を新しい X.Y.Z に上げ、 Cargo.lock も更新して main に push します。全 OS のビルドとテストが成功すると、未作成のタグ vX.Y.Z とリリースを作成します。同じバージョンの通常の push では再公開しません。バージョンに一致する新しいタグを直接 push しても公開できます。公開後は Windows でインストールを検証します。

## crates.io

GitHub Releases と独立した手動公開です。同じバージョンは上書きできません。初回は crates.io でメールを確認し、新規クレートを公開できる短期トークンを [Actions Secrets](https://github.com/shgnaka/noy/settings/secrets/actions) に CARGO_REGISTRY_TOKEN として保存します。トークンはソース、ログ、ワークフローの入力欄には記入しません。

1. main の内容を確認し、必要なら手元で `cargo package --list --locked` と `cargo publish --dry-run --locked` を実行します。
2. [Publish to crates.io](https://github.com/shgnaka/noy/actions/workflows/crates.yml) の Run workflow から main を選択し、バージョンを v なしで指定します。テストと公開の予行が成功した場合のみアップロードします。
3. 公開後は初回用トークンを失効させ、 Secret を削除します。以降の更新には noy だけに限定したトークンを使用してください。
4. `cargo install noy --locked` と `noy --version` で確認し、初回は README の公開予定表記を更新します。
