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

## Séance du 2026-11-28 (retours du propriétaire)

- Défauts : pixels carrés et Nette (premiers de leur liste ; les valeurs stockées ne bougent pas).
  « Défaut (lignes nettes, colonnes douces) » devient « Lignes nettes, colonnes douces ».
- Mélanges des filtres de l'image 2D en lumière linéaire (gamma-aware), sans option.
- Nouveau mode « Robidoux Soft » (`video.scaling` 6, après les colonnes douces) : cubique
  Mitchell-Netravali B 0,6796 C 0,1602 sur 4×4 texels, en linéaire.
- Bezels : l'image n'est plus jamais déplacée ni redimensionnée ; le bezel prend la hauteur de
  la vue (rebord toujours visible, sur les lignes du haut et du bas) et son écran est calé en
  largeur sur le bord opaque du rebord (`Geometry::opening`) ; une image plus petite est
  entourée. Options séparées `video.bezel` (2D) et `video.bezel_3d` (3D, nouveau). En 2D le
  bezel suit la caméra (projection en grille 48×27), en 3D il reste fixe, calé sur le plan de
  jeu vu par la caméra au repos. Bezel personnel : `bezels/Custom/<nom du fichier ROM>.png`.
  Avec un preset slang, le bezel reste sauf pour les presets qui ont le leur (« bezel » dans le
  chemin) ; un preset désactive la mise à l'échelle entière.
- Mega Bezel : avec le bezel actif pour le mode, un preset qui référence celui choisi remplace
  son `BackgroundImage` par les côtés du bezel (zone 4:3 en noir), mode SPLIT, côtés étirés
  jusqu'au cadre (0,645 × hauteur depuis le centre) pour l'aspect de la fenêtre arrondi au 0,01.
- Shaders : Light CRT proposé avant le Mega Bezel, modèle NES Mini par défaut ; correctif de
  `crt-nes-mini.slang` (seuil des scanlines pris au centre du pixel, la diagonale claire/sombre
  disparaît) via le nouveau dossier `crates/zax-app/shaders/patches/` qui remplace les fichiers
  de la collection dans le pack. Hors vue de face en 2D, le preset dessine sur toute la fenêtre
  (bug du 2026-11-10 : scène écrasée dans le rectangle de l'image).
- Tests : 134 binaires cargo verts, check.py 20/20 (GL, Vulkan, DX12) avec le build release.
- Scanlines sans preset slang (`video.scanlines`, une case, formule du shader NES Mini en sRGB,
  intensité 0,15 ; mesuré égal au preset : 125/115 contre 127/114), bit 3 de `uPictureFilter` / `modes2.w`
  (`scene::picture_code`), couverture exacte du pixel d'écran par la moitié basse de chaque ligne.
  Le mode télé et l'intensité ont été retirés à la demande du propriétaire (une seule option) ;
  CRT Guest mesuré pour plus tard : faisceau large et clair, creux étroit (6 px/ligne en 1440p). OpenGL : l'image 2D est opaque (fond universel compris) dès qu'un filtre ou des
  scanlines sont actifs (`PictureColours::opaque`), sinon le fond restait sans scanlines et les
  filtres ne mélangeaient pas les bords des sprites contre le fond (wgpu : toujours opaque).
- Image 2D non éclairée (bit 4 du code de l'image, `scene::PICTURE_UNLIT`) : elle recevait la
  lumière de la scène (ambiante + directionnelle), environ 11 % plus sombre que la palette ; en
  OpenGL sans filtre, ses pixels de fond transparents laissaient voir le fond non éclairé, ce qui
  le cachait, mais une image opaque (wgpu toujours, OpenGL filtré) montrait un rectangle plus
  sombre que le fond autour (remarque du propriétaire, 2026-11-28). Vérifié : fond de l'image =
  fond autour, au pixel près, GL et Vulkan, nearest et Nette. La 3D garde son éclairage.

### Bords qui vibrent avec le défilement lissé (2026-11-28)

Le défilement lissé décale toute la bande de jeu d'une fraction de pixel ; les colonnes de bord
(les 8 colonnes de gauche que le jeu masque, comme SMB3, et la dernière colonne) glissaient avec
elle et vibraient. Désormais `frame_plan::collect_picture_quad` redessine par-dessus, sans décalage,
la bande des 8 colonnes de gauche quand chacun de leurs pixels est le fond ou caché, et la dernière
colonne à droite. L'image est opaque quand elle est décalée (GL), pour que ces bandes couvrent la
bande qui glisse. Le glissement lui-même n'est pas changé.
