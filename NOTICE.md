# Notices and credits

Darper is free software under the **GNU General Public License, version 3 or later** ([LICENSE](LICENSE)).

## Darper

Darper is a merge of two GPL-3.0-or-later projects, renamed (`darper` crates, program and folders,
`DARPER_*` switches) and joined with a three-way merge on their common ancestor:

- **Darner** by TrustNo1 and contributors, `git.gtahub.st/TrustNo1/Darner`, branch `main` at commit
  `2d530f88` (its `base-next` line, which carries the earlier Darner `main`'s features listed in
  [docs/history/CARRY.md](docs/history/CARRY.md)).
- **LarpCity (`larp`)** by larpcity and contributors, `github.com/larpcity/larp`, branch `main` at commit
  `d0508671`.
- **Common ancestor:** LarpCity `0fb659f67`.

In the text below, which comes from Darner's notice, "Darper" stands for Darner (the rename was
mechanical) and "the new base" for LarpCity.

## From Darner's notice

This file is the one place where the projects Darper's code comes from are named. Elsewhere in the code and docs they are called "the original base", "an earlier fork" or "an earlier project".

## Where the code comes from

- **The original base:** the `larp` source by CNF, commit `1c2a608` (GPL-3.0-or-later).
- **The new base (branch `base-next`):** LarpCity, `github.com/larpcity/larp`, branch `main` at commit `0fb659f67` (GPL-3.0-or-later), which was built on the original base. Darper renamed it (crates, program, folders and `DARPER_*` switches) and carries its own changes on top.
- **Earlier Darper:** the Darper `main` line on git.gtahub.st/TrustNo1/Darner (GPL-3.0-or-later). Its features are ported onto the new base as listed in [docs/history/CARRY.md](docs/history/CARRY.md).
- **Earlier forks named by commit in code comments:**
  - VIctory by Marvisak and contributors, `github.com/Marvisak/VIctory` (GPL-3.0-or-later), and these forks of it:
    - VIctory-xmem (lobomfz)
    - victory-8gb (CuteBooty)
    - VIctory-Hydra (ToLIManl)
    - ReVIctory (staticman256)
    - DexNom's VIctory
    - VIctory-RTX
    - longroad
  - Commits by cool_fox and Bruno Magalhães in VIctory.
  - FoxHound.
- **Behavioural reference:** XCL by ivall and contributors, `github.com/ivall/xcl` (GPL-2.0-only). It was used as a reference for behaviour; no XCL code is included.
- **Other forks of the base credited upstream:** larp-amd (iceboerg00, Bov3rs), VIda-LARP (Zelbrad), larp-amd-linux (StormicK, MrStuffnStuff).

## Contributors credited by the new base

- **Core reviewers, GPU, shaders, memory and stability:**
  - vanya890, ZerefDragnee1l, Kal0s-design, weidana678-star, snakeed, erdtreefaithful, yyc160
  - kadiratesdev, ambrosia-works, Lakanya, smacket-dev, prikhi, SteamEngineAmur, ExzoTikStyle
  - unluckiestly, mikakod, az1111mb, HolyRoses, DriifterSelf, Logan1h, iws322112, rtho782, kirksw
- **AMD RDNA debugging:** Dyll-Dot, Skilletz-ttv, Spo7ty.
- **Linux, SteamOS and Proton:** cadae, r32601366.
- **Controls, input, ultrawide, UI and localisation:**
  - greedtv92, IndianStalker, Kassadd, 860776819, Logard0, Lynat1k
  - Wraithstalker90, H-Bole, Magn-coder, SheppardX, Omnicrash, compl3xity1337
- **AmericasLauncher runner entry:** u/xI_AM_AFRICAx.

Darper's own contributors are in the git history.

## Third-party files not in this repository

These are redistributable SDK files that a release package supplies; each stays under its own licence:
- the D3D12 Agility SDK
- NVIDIA DLSS and Streamline
- AMD FidelityFX (FSR)
- SDL3 (optional)

The repository holds no game files, code or assets.
