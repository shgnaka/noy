# noy

ホワイト・ピンク・ブラウンノイズをリアルタイムに生成する Rust 製 CLI です。既定の出力機器で再生し、音声ファイルの保存や再生中の通信は行いません。

## まず試す

インストール後、出力機器の音量を下げてから次のコマンドで 5 秒間試せます。

```sh
noy pink -v 0.1 -t 5s
```

## GitHub Releases からインストール

Rust は不要です。 [最新リリース](https://github.com/shgnaka/noy/releases/latest) の Assets から機種に合うファイルを選びます。 Source code はソース一式です。

| 環境 | ファイル |
|---|---|
| Windows x64 | `noy-Windows-X64.exe` |
| Linux x86_64 | `noy-Linux-X64.tar.gz` |
| macOS Apple Silicon | `noy-macOS-ARM64.tar.gz` |

### Windows x64

Windows PowerShell 5.1 または PowerShell 7 で次の 1 行を実行します。 [install.ps1](https://github.com/shgnaka/noy/blob/main/install.ps1) を取得して実行し、最新版の SHA256 を確認してユーザーの PATH に追加します。管理者権限や GitHub へのログインは不要です。

```powershell
irm https://raw.githubusercontent.com/shgnaka/noy/main/install.ps1 | iex
```

手動で試す場合は、同じリリースの exe と SHA256SUMS を空のフォルダに保存し、そこで次を実行します。手動版は PATH を変更しません。

```powershell
$hash = (Get-FileHash .\noy-Windows-X64.exe -Algorithm SHA256).Hash
if ((Get-Content .\SHA256SUMS) -notcontains "$hash  noy-Windows-X64.exe") { throw 'SHA256 mismatch' }
.\noy-Windows-X64.exe --version
```

### Linux x86_64 ・ macOS Apple Silicon

Linux では ALSA のランタイムと利用可能な音声出力が必要です。以下をまとめて実行すると機種を判定し、チェックサムが一致した場合だけインストールします。

```sh
(
  set -eu
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) file=noy-Linux-X64.tar.gz ;;
    Darwin-arm64) file=noy-macOS-ARM64.tar.gz ;;
    *) echo 'Unsupported platform. Build from source.' >&2; exit 1 ;;
  esac
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  cd "$tmp"
  base=https://github.com/shgnaka/noy/releases/latest/download
  curl -fsSLO "$base/$file"
  curl -fsSLO "$base/SHA256SUMS"
  expected=$(awk -v f="$file" '$2 == f {print $1}' SHA256SUMS)
  case "$file" in
    *Linux*) sum=$(sha256sum "$file") ;;
    *) sum=$(shasum -a 256 "$file") ;;
  esac
  [ -n "$expected" ] && [ "${sum%% *}" = "$expected" ] || { echo 'SHA256 mismatch' >&2; exit 1; }
  tar -xzf "$file" noy
  mkdir -p "$HOME/.local/bin"
  install -m 755 noy "$HOME/.local/bin/noy"
  "$HOME/.local/bin/noy" --version
)
export PATH="$HOME/.local/bin:$PATH"
```

新しいターミナルでも使うには、最後の export 行を Bash なら `~/.bashrc` 、 Zsh なら `~/.zshrc` に追加します。 Intel Mac など対応ファイルがない機種ではソースからのビルドを試してください。

## Cargo からインストール

Rust stable とリンカーが必要です。 Windows は Visual Studio Build Tools の C++ デスクトップ開発、 macOS は Xcode Command Line Tools 、 Debian ・ Ubuntu は `sudo apt install build-essential pkg-config libasound2-dev` を用意します。

GitHub のソースから直接インストールできます。

```sh
cargo install --git https://github.com/shgnaka/noy --locked
```

[crates.io の noy](https://crates.io/crates/noy) から最新版をインストールするには、次のコマンドを実行します。

```sh
cargo install noy --locked
```

## 使い方

```sh
noy white
noy pink -v 0.15 -t 30m
noy brown --duration 1h
noy devices
noy --help
noy --version
```

停止は Ctrl+C です。 -t または --duration は正の整数で、単位は s ・ m ・ h 、単位省略時は秒です。タイマーを指定しないと停止まで再生します。 -v または --volume は 0 ～ 1 の線形ゲインで初期値は 0.25 です。 devices は一覧表示専用です。出力先を変えるには OS の既定の出力機器を変更し、 noy を起動し直します。

## 更新と削除

再生を停止してから、導入時と同じコマンドで更新します。複数の方法を併用した場合、 Windows は `Get-Command noy -All` 、 Linux ・ macOS は `type -a noy` で実行先を確認できます。

- Windows のスクリプト版は `%LOCALAPPDATA%\Programs\noy\noy.exe` を削除し、ユーザー環境変数 Path から対応するディレクトリだけを削除します。手動版は保存した exe を削除します。
- Linux ・ macOS のバイナリ版は `rm "$HOME/.local/bin/noy"` で削除します。
- Cargo 版は `cargo uninstall noy` で削除します。

## 開発とライセンス

プロジェクト直下で `cargo test --locked` と `cargo run --release --locked -- pink -t 5s` を実行します。 [リリース手順](https://github.com/shgnaka/noy/blob/main/RELEASING.md) はメンテナー向けです。

[android-audio-player の Rust 実装](https://github.com/shgnaka/android-audio-player/blob/0a0f329d10cfea44029f0c0a544e4649f96620d0/noise/src/lib.rs) を移植しました。 48 kHz ・ 16 bit ステレオの PCM を CPAL に渡し、異なるレートでは線形補間します。モノラルでは左右を平均し、 3 チャンネル以上では先頭 2 チャンネルを使用します。

[MIT](https://github.com/shgnaka/noy/blob/main/LICENSE-MIT) または [Apache-2.0](https://github.com/shgnaka/noy/blob/main/LICENSE-APACHE) のいずれかを選択できます。
