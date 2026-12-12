# ImoutoLifeFantasyTrainer

ゲーム [『妹!せいかつ～ファンタジー～』](https://www.dlsite.com/maniax/work/=/product_id/RJ338582.html) の非公式トレーナーです。ゲーム速度の変更、戦闘スキップ、アイテム、所持金、時間、キャラクターステータスの編集、グローバルホットキーに対応しています。

他の言語で読む：[English](./README.md) | [中文](./README.zh.md) | 日本語

## 機能

- 多言語対応：中国語、英語、日本語に対応しています。
- マルチプラットフォーム対応：DLsite 版と Steam 版の両方で使用できます。
- ゲーム速度：ゲームを3倍速で動かします。
- 戦闘スキップ：戦闘に入るとすぐに勝利します。
- 数値編集：アイテム、所持金、時間、方針、キャラクターステータスを変更できます。
- アドレステーブル同梱：`launch.CT` ファイルは Cheat Engine で開けます。

## ダウンロード

[GitHub Releases](https://github.com/xueelf/ImoutoLifeFantasyTrainer/releases/latest) からダウンロードしてください：

- `ImoutoLifeFantasyTrainer.exe`

Windows 10/11 でのみ動作します。UI は中国語、英語、日本語に対応し、既定ではシステム言語に従います。

古いバージョンの Windows を使用している場合は、[v1 リリース](https://github.com/xueelf/ImoutoLifeFantasyTrainer/releases/tag/v1.0.0)をダウンロードしてください。

## 使い方

`ImoutoLifeFantasyTrainer.exe` をダブルクリックしてトレーナーを起動します。ゲームとトレーナーはどちらを先に起動してもかまいません。トレーナーはゲームを検出すると自動で接続します。マウスでメニューをクリックするか、グローバルホットキーを使用できます。

| 機能              | 効果             | グローバルホットキー |
| ----------------- | ---------------- | -------------------- |
| 出会って5秒で決着 | 戦闘に即勝利     | `F1`                 |
| ATフィールド      | 戦闘ダメージ無効 | `F2`                 |
| 3倍速             | ゲーム速度3倍    | `F3`                 |
| ザ・ワールド      | ゲーム時間を停止 | `F9`                 |
| 入浴し放題        | 入浴回数無制限   | `F10`                |
| お茶し放題        | お茶回数無制限   | `F11`                |

「ヘルプ → このアプリ」で「更新を確認」をクリックすると、新しいバージョンがあるか確認できます。更新がある場合は、リリースページを開いてダウンロードできます。

## 声明

本プロジェクトは以下の技術スタックを使用しています：

- [egui / eframe](https://github.com/emilk/egui)
- [detour](https://github.com/darfink/detour-rs)
- [iced-x86](https://github.com/icedland/iced)
- [image](https://github.com/image-rs/image)
- [windows-rs](https://github.com/microsoft/windows-rs)
- [global-hotkey](https://github.com/tauri-apps/global-hotkey)
- [anyhow](https://github.com/dtolnay/anyhow)
- [include_dir](https://github.com/Michael-F-Bryan/include_dir)
- [semver](https://github.com/dtolnay/semver)
- [fastrand](https://github.com/smol-rs/fastrand)
- [absoIute/Speedhack](https://github.com/absoIute/Speedhack)
- [Cheat Engine](https://github.com/cheat-engine/cheat-engine)

トレーナーはゲーム内の抽出済みリソース（サイド画像、プログラムアイコン、フォント、効果音など）を使用しており、著作権はそれぞれの権利者に帰属します。本プロジェクトは学習目的のみです。商業的な宣伝や悪用はしないでください。
