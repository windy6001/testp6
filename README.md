# testp6 - PC-6001 emulator

![PC-6001 起動画面](images/screenshot.png)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 windy6001

## Acknowledgments

本プロジェクトの構築にあたり、以下の素晴らしいオープンソースライブラリを使用しています。

* [iz80](https://github.com/ivanizag/iz80) - Z80 CPU emulator ([forked version](https://github.com/windy6001/iz80) with IM 2 support)
* [egui](https://github.com/emilk/egui) - Immediate mode GUI library in Rust

また、実装およびリファクタリングには下記のAIを活用しています。

* Grok (x.com)
* Google AI Search (google.com)

## Status

* PC-6001 のエミュレータが起動して、起動画面が表示されます。
* 実行中のレジスター等の内容が表示されます。
* 2ms Timer割り込み対応しました、カーソルが点滅を始めました

## Usage

下記の ROMファイルをCargo.tomlと同じところにおいてください

* BASICROM.60
* CGROM60.60

cargo run で実行します

