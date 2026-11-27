# Lot SCALING — avancement

Branche `feat/scaling` (worktree `G:/3DSen/wt-scaling`), partie de `feat/bezels` 50f73eb2.
Cible de compilation : `G:/3DSen/tgt-scaling` (TMP/TEMP dedans, `-j 4`). Plan d'origine :
[SCALING-PLAN.md](SCALING-PLAN.md) ; ce qui suit est la version retenue avec le propriétaire le
2026-11-27 (« vas-y, implémente ça »).

## Décisions

- **Proportions** (`video.pixel_aspect`, 2D et 3D) : Auto (console) par défaut — 8:7 en NTSC,
  ≈1,3862 en PAL/Dendy (ratios de BeesNES 128/105 et 9440000/6384411 sur 256×240) —, 8:7 (NTSC),
  Pixels carrés, 4:3 (l'image visible, sans les marges widescreen), Étirer à la fenêtre.
  Appliqué par la projection : `SceneState::projection_aspect` = rapport de la cible / PAR, donc
  la vue de face 2D, la 3D, le cadrage slang, le Zapper et les bezels (`picture_aspect`) suivent.
- **Widescreen** : la marge se calcule sur le rapport affiché divisé par le PAR (moins de
  colonnes avec des pixels plus larges), recalculée à chaque image, donc elle suit les
  changements d'option et de fenêtre. En Étirer, marge en pixels carrés.
- **Mise à l'échelle** (`video.scaling`, 2D seulement) : Lisse net (défaut) / Entier vertical /
  Entier strict / Plus proche / Bilinéaire, + case « ajuster l'overscan pour remplir la
  hauteur » (n'écrit pas dans les valeurs d'overscan).
- **Overscan** : on garde les réglages existants (par région, par jeu, Fit/Resize) ; un
  préréglage au-dessus remplit les quatre côtés (Aucun / TV NTSC 8-8-0-0 / prudent 8-8-8-8 /
  Personnalisé). En 3D, Resize ne change pas la vue (seules les tuiles sont retirées) : écrit
  dans l'aide.
- **Bezels** : on garde le resserrement de la zone 4:3 de 50f73eb2 (la mise en page reçoit déjà
  le format et la hauteur de l'image).

## Étapes

1. [codé] Proportions : réglage `video.pixel_aspect`, `SceneState::pixel_aspect` /
   `projection_aspect`, rendus GL/wgpu, Zapper, marge widescreen (`widescreen_margin` divise par
   le PAR), textes FR/EN, menu Vidéo, options bureau (onglet Image NES, avant l'overscan), console
   simple/avancée, options du jeu. Module `zax-app/src/pixel_aspect.rs`.
2. [codé] Préréglage d'overscan : `zax-app/src/overscan_preset.rs` (lu depuis les 4 valeurs, rien
   de stocké), liste dans les lignes compactes du bureau, sous-menu du menu de jeu, lignes
   « Préréglage NTSC/PAL » de l'écran overscan de la console (`handheld/overscan.rs` `Entry`).
3. [codé] Mise à l'échelle : `video.scaling` + `video.scaling_fill_height`,
   `zax-app/src/picture_scaling.rs` ; filtre de l'image (`SceneState::picture_filter`,
   `DrawItem::picture_filter`, `uPictureFilter` dans scene.frag, `modes2.w` dans scene.wgsl :
   sharp-bilinear et bilinéaire par 4 lectures) ; entier = `PictureFrame` aligné sur les pixels,
   avec bezel `Wanted::integer_rows` (multiple sous `largest_picture_height`) ; entier strict =
   PAR arrondi (`strict_aspect`) ; remplir la hauteur = lignes coupées en plus dans
   `picture_crop`.
4. [codé] Libretro : option `zaxnes_pixel_aspect` (Auto / 8:7 / carrés), `aspect_ratio` × PAR,
   marge widescreen ÷ PAR. La 3D du cœur reste en pixels carrés.
5. À faire : tests verts, clippy, essai visuel (2D NTSC/PAL, 3D, widescreen, bezel, SBS).

## Limites connues

- SBS : le multiple entier se calcule sur `view_size` (la vue entière), pas sur l'œil.
- 3D libretro : pas de PAR.

## Vérification automatique

ROM de test maison (idée du propriétaire, 2026-11-27) : `tools/scaling_test/make_roms.py <dossier>`
écrit « Scaling Test (USA|Europe|Russia).nes » (NROM, en-tête NES 2.0 NTSC/PAL/Dendy, tuiles
unies toutes différentes de leurs voisines, aucun pixel de fond). `tools/scaling_test/check.py
<zaxnes.exe> <dossier des ROM> <dossier de travail> [cas...]` lance un smoke test par cas (données
neuves, `--smoke-shot`) et mesure la capture : taille de l'image, taille d'une tuile, lignes
affichées, PAR, échelle entière, part de pixels mélangés. 19 cas, OpenGL + Vulkan + DX12 (binaire
compilé avec `--features bundled,shaders`) : tous verts le 2026-11-27. Python avec PIL (sans `-I`).

## Constats en passant

- Lancement en ligne de commande cassé dans `dev` (b37ccfce, « 2D Mode » retiré) : corrigé ici
  (2b87520e), à reporter.
- Couture des deux triangles du quad de l'image 2D : une dizaine de pixels isolés sur la
  diagonale, dans tous les modes (déjà avant ce lot).
- Cible de compilation : 44 Go à force de builds (tests, clippy, features) → G: plein ; compiler
  avec `CARGO_INCREMENTAL=0`.

## État courant

- Étapes 1 à 4 codées, testées (cargo + vérification visuelle automatique), committées.
