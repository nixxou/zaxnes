# Zaxnes — assets et licences

Ce fichier répond à **AMD-024 REQ-PUB-008**. Il liste **tout** ce que Zaxnes affiche ou fait
entendre qui n'est pas du texte : d'où cela vient, qui en est l'auteur et sous quelle licence.

Zaxnes est une **réimplémentation indépendante**, sans lien avec Geod Studio ni avec 3dSen.
**Aucun fichier provenant de ce programme n'est livré** : ni profil de jeu, ni texture, ni
cubemap, ni modèle, ni son, ni police (REQ-PUB-002).

## 1. Ce que le dépôt et la version publiée contiennent

| Asset | Origine | Licence |
|---|---|---|
| Skybox « Gradient » (dégradé, étoiles, scintillement) | **Générée par le code du projet** — `rust/crates/zax-render/src/shaders/sky_gradient.frag`, `sky_fantasy.frag` | GPL-3.0 (ce projet) |
| Skybox « Fantasy » (nébuleuse, champ d'étoiles) | **Générée par le code du projet** — mêmes fichiers | GPL-3.0 (ce projet) |
| Soleil, lune et nuages procéduraux | **Générés par le code du projet** — `rust/crates/zax-render/src/shaders/sky_bodies.glsl`, paramètres dans `rust/crates/zax-render/src/sky.rs` | GPL-3.0 (ce projet) |
| Sons d'interface (onglet, page, déplacement, validation) | **Synthétisés par le code du projet** — `rust/crates/zax-app/src/audio/ui_sound_synth.rs` | GPL-3.0 (ce projet) |
| Musique de menu | **Aucune.** REQ-PUB-005 révisée le 2026-10-21 : la version publiable n'a pas de musique de menu. Les trois pistes WAV d'origine sont retirées sans remplacement, et le réglage « Musique de menu » reste dans le modèle sans effet | — |
| Logo et icône de l'application (`branding/`) | **Créés pour ce projet** (lot ICON-1) — `branding/zaxnes.ico`, `branding/zaxnes-icon-{16,24,32,48,64,128,256,512}.png`, `branding/zaxnes-icon.svg`, `branding/zaxnes-icon-small.svg`, `branding/zaxnes-logo.svg`, et les scripts qui les produisent, `branding/make-icon.py` et `branding/make-logo.py` | GPL-3.0 (ce projet) |
| Nuanciers, shaders GLSL, géométrie des tuiles | **Écrits pour ce projet** | GPL-3.0 (ce projet) |
| Palette NES | Donnée technique publique (documentation NES), reprise dans la spécification | donnée de fait, non protégeable |
| Clé d'encodage des plans de tuiles (`.3dn`) | Donnée d'interopérabilité, constante numérique — `rust/crates/zax-profiles/src/wire/cipher.rs` (REQ-PUB-007) | donnée d'interopérabilité |
| Base de triches intégrée (`rust/crates/zax-app/cheats/Cheats.zip`, 1958 fiches JSON au format de Mesen, dans l'exécutable) | **BeesNES** (L. Spiro), `Cheats/Cheats.zip` repris tel quel ; provenance des codes non documentée par BeesNES. Texte de la licence : `rust/crates/zax-app/cheats/BEESNES-LICENSE.txt` | MIT |
| Corps du R.O.B. virtuel (socle, tête, colonne, épaules, bras, dans `rust/crates/zax-rob-view/assets/robot.json`) | **Généré par le code du projet** — `rust/tools/rob/build_robot.py`, d'après des photos du vrai robot ; aucune géométrie d'un tiers | GPL-3.0 (ce projet) |
| Accessoires du R.O.B. virtuel (toupies, lanceur, plateaux, supports, blocs) et leurs textures (`robot.json`, `head.png`, `block.png`, `gyro.png`, dans l'exécutable) | **Robert** (Aluminite, <https://github.com/Aluminite/Robert>), `Robert-Godot/RobotScene.tscn` et ses trois textures, convertis par `rust/tools/rob/convert_robert.py` (textures réduites à 512 × 512) | GPL-3.0 |
| Viseurs par défaut des pistolets, rouge pour le joueur 1 et bleu pour le joueur 2 (`rust/crates/zax-ports/assets/sights/player1.png`, `player2.png`, dans l'exécutable et le cœur libretro, recopiés dans le dossier `crosshairs`) | **Générés par le code du projet** — `rust/tools/sights/make_sights.py` | GPL-3.0 (ce projet) |
| Police Roboto de la version web (`rust/web/fonts/Roboto-Regular.ttf`, `Roboto-Bold.ttf`) | **Google**, Roboto 2.138 (googlefonts/roboto-2), livrée **seulement avec la version web** : une page n'a pas accès aux polices du système, la page la place là où Android garde la sienne. Texte de la licence : `rust/web/fonts/LICENSE-Roboto.txt` | Apache-2.0 |
| Rendu téléviseur CRT (`video.potato`) : les quatre tables de couleurs (`rust/crates/zax-platform/potato/trinitron-lut.png`, `inv-trinitron-lut.png`, `nec-lut.png`, `ntsc-lut.png`) et les 14 passes converties en GLSL (`pass*.vert`, `pass*.frag`, `chain.json`), dans l'exécutable | **Mega Bezel** de HyperspaceMadness (préréglage `MBZ__5__POTATO__GDV`, libretro slang-shaders), avec le shader CRT et les tables de **guest(r)** ; convertis par `rust/tools/potato-bake` (librashader et naga), tables reprises telles quelles | GPL-3.0 (Mega Bezel) et GPL-2.0 ou ultérieure (guest(r)) |

Aucun fichier `.bytes`, `.3dn`, `.png`, `.jpg`, `.obj`, `.wav`, `.ogg`, `.mp3`, `.ttf`, `.otf`
ou `.ico` n'est présent, ni dans le dépôt, ni dans la version publiée, **à une exception
près** : le logo et l'icône du `branding/` — **présents dans le dépôt** mais **aucun n'est
livré** comme fichier : les icônes voyagent *à l'intérieur* de l'exécutable (§1 bis).

La version publiée ne contient donc **aucun** fichier d'asset. Le seul qu'elle portait, le
modèle CC BY du boîtier TV décoratif, a disparu avec la fonction elle-même (AMD-031) : plus de
dossier `assets/tv`, plus de lecteur glTF, plus d'attribution à porter ici.

REQ-PUB-002 prévoit exactement cela : les fichiers « générés par le projet et listés dans
`ASSETS-LICENSES.md` ». Les scripts de `rust/build/` refusent un paquet qui contient un
autre fichier que ceux attendus, et le test `REQ_PUB_002_the_repository_carries_no_asset_file` fait de
même pour le dépôt, en n'acceptant `branding/` que tant que cette page porte l'entrée.

## 1 bis. Le logo et l'icône — créés pour le projet (lot ICON-1)

Le logo et l'icône n'ont pas été repris : ils ont été **dessinés pour Zaxnes**, et les scripts
Python qui les produisent sont dans `branding/` à côté d'eux. Ils sont donc sous la licence du
projet, GPL-3.0, comme le reste de son code.

Ils entrent dans l'exécutable sans **ajouter de fichier à la version publiée** :

| | |
|---|---|
| **Icône de la fenêtre** | Les sept PNG `branding/zaxnes-icon-{16,24,32,48,64,128,256}.png` sont **inclus dans l'exécutable** à la compilation (`rust/crates/zax-platform/src/icon.rs`), décodés au lancement et passés à SDL comme icône de la fenêtre. `branding/zaxnes.ico` réunit les mêmes tailles. |

L'icône est **décorative** : une ressource absente ou illisible ne peut pas empêcher le
démarrage. Le lancement écrit alors une ligne de journal (`Zaxnes: window icon not set: …`) et
la fenêtre garde l'icône par défaut de la plate-forme.

Les SVG (`zaxnes-icon.svg`, `zaxnes-icon-small.svg`, `zaxnes-logo.svg`) ne sont ni embarqués ni
livrés : le `README.md` affiche le logo, et les deux autres sont les sources de l'icône.

## 1 ter. FlappyZaxNes — le jeu livré avec Zaxnes

Zaxnes embarque un jeu NES fait pour lui, **FlappyZaxNes** (© 2026 Nixxou), d'après
*Flappy NES* de filipemd (© 2025, GPL-3.0, <https://github.com/filipemd/flappy-nes>), et son
profil 3D, écrit pour ce projet (aucun fichier de 3dSen) :

| | |
|---|---|
| **ROM** | `rust/crates/zax-app/demo/FlappyZaxNes.nes`, assemblée avec cc65 depuis les sources du jeu, GPL-3.0 comme l'original, livrées dans `rust/crates/zax-app/demo/source/` (voir `demo/README.md`) |
| **Profil 3D** | `rust/crates/zax-app/demo/flappyzaxnes.3dn`, produit par `zax-harness profile-build` depuis la description qu'écrit `flappy-src/tools/profile3d.py` |

Les deux fichiers sont **inclus dans l'exécutable** (`rust/crates/zax-app/src/demo_game.rs`) et
n'ajoutent aucun fichier à la version publiée : au premier lancement d'une version, la ROM est
écrite dans le dossier des ROM et le profil dans les profils de l'utilisateur, et la
bibliothèque les relie. Supprimés, ils ne reviennent qu'avec une version qui les change.

## 1 quater. Les profils 3D faits pour Zaxnes

`rust/profiles/` contient des profils 3D écrits pour ce projet (aucun fichier de 3dSen),
*Faxanadu* et *Metal Force* pour l'instant, sous la licence du projet (GPL-3.0). Comme celui de
FlappyZaxNes, ils sont **inclus dans l'exécutable** (`rust/crates/zax-app/src/bundled_profiles.rs`,
et le core libretro) et écrits dans les profils de l'utilisateur au premier lancement d'une
version.

## 2. Ce que Zaxnes lit sur votre machine, sans le redistribuer

| Ressource | Comment | Licence |
|---|---|---|
| Police de l'interface | Zaxnes ouvre au lancement une police **déjà installée** sur votre système : Segoe UI, sinon Arial, sinon Tahoma ou Verdana (`rust/crates/zax-app/src/ui/fonts.rs`). Le fichier n'est ni copié ni livré. `--font <fichier>` en impose une autre. | celle de votre système |
| Police de repli | Faute de candidate, Dear ImGui utilise sa police intégrée (Proggy Clean, domaine public, incluse dans la bibliothèque). Les accents et le glyphe « ▸ » sont alors remplacés par des équivalents ASCII. `--builtin-font` force ce mode. | domaine public / MIT |
| ROMs | Jamais fournies. Utilisez une ROM dont vous disposez légalement. | la vôtre |
| Profils de jeu `.3dn` | Jamais fournis. Si vous disposez légalement d'un profil, importez-le par **Fichier ▸ Importer un profil…** ; il est copié dans votre dossier de données, hors du dépôt et hors de la version publiée. | celle de son auteur |
| Dossier d'assets facultatif | `--assets <dossier>` lit un dossier de fichiers **que vous fournissez** (`profiles.json`, `cubemaps/`, `meshes/`, `textures/`, `audio/`). Il n'est jamais recherché automatiquement et rien dans le dépôt ni dans la version publiée n'en dépend. | celle de leurs auteurs |

## 3. Composants tiers

Le détail des paquets et des binaires natifs livrés est dans
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). En résumé :

| Composant | Licence |
|---|---|
| SDL2 (fenêtre, contexte GL, entrées, audio) | zlib |
| Dear ImGui (`imgui`, `imgui-sys`) | MIT |
| Lua 5.4 et `mlua` | MIT |
| `glow` (accès à OpenGL) | MIT OR Apache-2.0 OR Zlib |
| `wgpu` et `naga` (rendu Vulkan / DirectX 12 des versions de bureau) | MIT OR Apache-2.0 |
| 3DNes_Engine, dont une partie du moteur de conversion 2D→3D est adaptée | GNU GPL v3 |

## 4. Licence de Zaxnes

Zaxnes est distribué sous **GNU General Public License v3** (fichier `LICENSE`) — c'est la licence
de 3DNes_Engine, dont `rust/crates/zax-engine3d` adapte une partie, qui l'impose. Les assets générés par
le code sont donc eux aussi sous GPL-3.0 : ce sont du code.
