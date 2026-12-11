# Releases

Darper's releases, if any, are on [the Releases page](https://github.com/adriiicn/Darper/releases).
The project is published as-is and will probably not get new releases: build from source (see the
[README](../README.md#building)) or use a fork.

A release asset is a zip with `darper.exe` (portable build), the `D3D12\` Agility SDK runtime
(Microsoft redistributable) and two launchers (`Darper-SeriesS.cmd`, `Darper-SeriesX.cmd`). Copy its
contents next to `game_scarlett_master.exe` in your own copy of the game.

Caches from Darner or LarpCity builds are not reused: Darper keeps its own under
`%LOCALAPPDATA%\darper`. Saves can be copied over (see [setup-and-quickstart.md](setup-and-quickstart.md)).
