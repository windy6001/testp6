# testp6 - PC-6001 emulator

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 windy6001

## Acknowledgments

本プロジェクトの構築にあたり、以下の素晴らしいオープンソースライブラリを使用しています。

* [iz80](https://github.com) - Z80 CPU emulator
* [egui](https://github.com) - Immediate mode GUI library in Rust

また、実装およびリファクタリングには下記のAIを活用しています。

* Grok (x.com)
* Google AI Search (google.com)

## Implementation level

* PC-6001 のエミュレータが起動して、画面が出るだけです。
* 実行中のレジスター等の内容が表示されます。

## Usage

下記の ROMファイルをCargo.tomlと同じところにおいてください

* BASICROM.60
* CGROM60.60

cargo run で実行します

