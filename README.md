# ImoutoLifeFantasyTrainer

An unofficial trainer for [妹!せいかつ～ファンタジー～](https://www.dlsite.com/maniax/work/=/product_id/RJ338582.html) that supports game speed control, battle skip, and editing of items, money, time, and character stats, along with global hotkeys.

Read this in other languages: English | [中文](./README.zh.md) | [日本語](./README.ja.md)

## Features

- Multilingual support: Chinese, English, and Japanese.
- Multi-platform compatibility: works with both the DLsite and Steam versions.
- Game speed: runs the game at 3× speed.
- Battle skip: win immediately after entering battle.
- Value editing: modify items, money, time, household policy, and character stats.
- Included address table: the `launch.CT` file can be opened in Cheat Engine.

## Download

Download from [GitHub Releases](https://github.com/xueelf/ImoutoLifeFantasyTrainer/releases/latest):

- `ImoutoLifeFantasyTrainer.exe`

Runs only on Windows 10/11. The UI supports Chinese, English, and Japanese, and follows the system language by default.

If you are using an older version of Windows, download the [v1 release](https://github.com/xueelf/ImoutoLifeFantasyTrainer/releases/tag/v1.0.0).

## Usage

Double-click `ImoutoLifeFantasyTrainer.exe` to run the trainer. You can start the game and the trainer in either order. The trainer connects automatically when it detects the game. You can use the mouse to click the menu, or use the global hotkeys.

| Feature                  | Effect                        | Global hotkey |
| ------------------------ | ----------------------------- | ------------- |
| Battle Ends in 5 Seconds | Win the battle instantly      | `F1`          |
| AT Field                 | Take no damage in battle      | `F2`          |
| Three Times Faster       | Triple game speed             | `F3`          |
| The World                | Stop game time                | `F9`          |
| Unlimited Baths          | Bathe as often as you like    | `F10`         |
| Unlimited Tea            | Make tea as often as you like | `F11`         |

Choose **Help → About → Check for updates** to check for a new version. If one is available, you can open its release page to download it.

## Notice

This project uses the following tech stack:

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

The trainer uses extracted game assets (side images, program icon, fonts, sounds, etc.), and the rights belong to their respective owners. This project is for learning purposes only. Please do not use it for commercial promotion or abuse.
