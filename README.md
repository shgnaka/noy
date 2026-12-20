# noy

Windows ・ Linux ・ macOS の既定の出力機器でノイズをリアルタイム再生します。音声ファイルの保存や通信は行いません。最初は出力機器の音量を下げてください。

## Windows x64 へのインストールと更新

非公開リポジトリを読めるアカウントで GitHub CLI にログインしてください。初回のみ、未導入なら `winget install --id GitHub.cli -e` を実行し、ターミナルを開き直して `gh auth login` を実行します。以下のコマンドは main の [install.ps1](install.ps1) を取得して実行します。

```powershell
$s = gh api -H 'Accept: application/vnd.github.raw+json' 'repos/shgnaka/noy/contents/install.ps1?ref=main'; if ($LASTEXITCODE -eq 0) { & ([scriptblock]::Create(($s -join "`n"))) }
```

[最新リリース](https://github.com/shgnaka/noy/releases/latest) の実行ファイルを SHA256SUMS と照合し、 `%LOCALAPPDATA%\Programs\noy` に配置します。ユーザーと現在のセッションの PATH に追加します。更新時は再生を停止し、同じコマンドを再実行してください。

## リリース手順

Cargo.toml の version を新しい X.Y.Z に上げ、 Cargo.lock も更新して main に push します。全 OS のビルドとテストに成功すると、未作成のタグ vX.Y.Z とリリースを作成します。同じバージョンの通常の push では再公開しません。バージョンに一致する新しいタグを直接 push しても公開できます。公開後は Windows でインストールを検証します。

## 使い方

Windows の PowerShell では展開先で ` .\noy.exe pink ` を実行します。インストール後は次のように使えます。

```sh
noy white
noy pink -v 0.15 -t 30m
noy brown --duration 1h
noy devices
noy --help
```

引数は white ・ pink ・ brown のいずれかです。停止は Ctrl+C です。 -t または --duration には正の整数を指定し、単位は s ・ m ・ h 、省略時は秒です。タイマーを指定しないと停止まで再生します。 -v または --volume は線形ゲインで 0 ～ 1 、初期値は 0.25 です。 devices は一覧表示専用です。出力先を変更するときは OS の既定の機器を変更して再起動します。

## ソースからの導入

Rust stable と各 OS のリンカーが必要です。 Windows は Visual Studio Build Tools の C++ デスクトップ開発、 macOS は Xcode Command Line Tools 、 Ubuntu ・ Debian は `sudo apt install build-essential pkg-config libasound2-dev` を用意します。プロジェクト直下で実行します。

```sh
cargo test --locked
cargo run --release --locked -- pink -t 5s
cargo install --path . --locked
```

GitHub Actions の Build noy は各 OS でテストとビルドを行い、実行ファイルを Artifacts に保存します。音声機器での再生は別途確認してください。

## 生成処理

[android-audio-player の Rust 実装](https://github.com/shgnaka/android-audio-player/blob/0a0f329d10cfea44029f0c0a544e4649f96620d0/noise/src/lib.rs) を src/engine.rs に移植し、 Android モジュール宣言を除き、必要な型とメソッドを公開しました。元のテストも含みます。変更は自動同期されません。

48 kHz ・ 16 bit ステレオの PCM を CPAL に渡します。異なるレートでは線形補間し、モノラルでは左右を平均、 3 チャンネル以上では先頭 2 チャンネルだけ使用します。低レート出力では折り返しが生じ得るため 48 kHz を推奨します。
