# Mise à l'échelle et format des pixels — proposition de plan

Lot à venir (après BEZELS). Rien n'est commencé : ce document rassemble les options possibles,
les remarques du propriétaire (2026-11-27) et un plan proposé, pour y revenir.

## Ce que fait l'appli aujourd'hui

- L'image 2D vue de face (`SceneState::picture_head_on`, `SceneCamera::picture_view`) remplit la
  hauteur de la vue, en **pixels carrés** : la scène mesure 256 × 240 unités, soit 16:15 pour
  l'image entière. Aucune option de format des pixels.
- L'overscan (`crate::overscan`) a deux modes :
  - **Ajusté** (`Fit`) : les bords sont retirés, le reste garde sa taille (le fond de la scène se
    voit à leur place) ;
  - **Redimensionné** (`Resize`, le défaut) : le reste est agrandi pour remplir la vue.
- Le décodeur composite (`zax_nes::composite`) rend une couleur par pixel NES (256 de large) : il
  n'intègre pas le format des pixels, qui ne serait donc pas appliqué deux fois.
- En SBS, chaque œil a sa vue ; en Half SBS elle a la taille de la fenêtre puis est tassée.

## Les deux fidélités

- **Pixels carrés : fidèle aux données.** La grille de 256 × 240 points que le PPU produit, telle
  que la pixel art a été dessinée. Aucun écran de l'époque ne l'a montrée ainsi.
- **Format des pixels d'origine : fidèle au rendu.** Le point NES dure 4 cycles d'horloge maître
  (environ 5,37 MHz) quand un échantillonnage en pixels carrés du NTSC se fait à environ
  6,14 MHz : un point couvrait 8/7 de la largeur d'un pixel carré. En PAL, environ 1,39.
- **Le « 4:3 » est une approximation** : 256 × 240 en 8:7 donne 1,22 ; avec l'overscan d'une
  télévision, 256 × 224 en 8:7 donne 1,31, presque 4:3. Étirer l'image entière en 4:3 imite une
  télévision et son overscan, au prix de pixels environ 2 % trop larges.

Pour l'objectif Fidélité+ (le plus fidèle possible), le format d'origine selon la région est le
choix fidèle au rendu ; les pixels carrés restent le choix fidèle aux données et celui de
l'integer scaling strict.

## Les modes de mise à l'échelle (doc lu par le propriétaire)

1. **Integer strict (1:1)** : un même multiple entier en largeur et en hauteur (4 × 4 : un carré
   de 16 pixels). Le plus net, aucune déformation, aucun scintillement au défilement ; les plus
   grandes bandes noires (1024 × 960, ou 1024 × 896 avec l'overscan, sur un écran 1080p) et des
   personnages plus étroits qu'à la télévision.
2. **Integer vertical + format réel (8:7 ou 4:3)** : hauteur entière (960 px), largeur au format
   (environ 1170 px au lieu de 1024). Les lignes et les scanlines des shaders CRT restent
   alignées ; le léger étirement horizontal passe inaperçu ou est lissé.
3. **Remplir avec un filtre « sharp »** (sharp-bilinear, pixellate) : la hauteur entière de
   l'écran (×4,5 sur 1080p), seules les frontières entre deux pixels sont mélangées. Pas de bande
   noire, presque aussi net qu'un entier. Le mode le plus courant.
4. **Entier supérieur (overscale)** : le multiple suivant (×5), l'image déborde en haut et en bas.
   Plein écran et entier pur ; à utiliser avec un overscan de 8 lignes en haut et en bas, sinon le
   débordement coupe les barres de vie ou de score.

## Remarques du propriétaire

- L'integer scaling doit respecter le format de sortie du jeu, et l'overscan ne doit pas altérer
  le rendu en dehors de cacher des bords. Réponse : vrai en **Ajusté** (le multiple se calcule
  sur l'image entière de 240 lignes, l'overscan n'y change rien) ; en **Redimensionné**, l'image
  est agrandie par définition (le multiple se calcule alors sur les lignes visibles).
- 1024 × 960 et 1024 × 896 ne sont pas du 4:3 : c'est parce que les pixels sont carrés (16:15 et
  8:7).
- Peut-on faire du 8:7 sans qu'aucun pixel ne soit à cheval sur deux pixels physiques ? Oui, de
  deux façons (voir plus bas) : des colonnes de 4 et 5 pixels, ou une paire de multiples entiers
  qui approche le format.
- Il y aura peut-être plusieurs modes de mise à l'échelle à prévoir.
- Le système de bezels doit tenir compte de l'arrivée de ces modes, parce qu'ils jouent sur
  l'affichage dans les bordures. La partie « rebord qui cache l'écran » reste simple pour
  l'instant (lot BEZELS : autour de l'image, sur l'image, masqué).

## Le 8:7 sans pixel à cheval

Sur 1080p à ×4 en hauteur, un pixel 8:7 fait 4,57 pixels physiques de large.

- **Colonnes inégales** : 4 ou 5 pixels physiques par colonne, trois de 4 et quatre de 5 tous les
  7 (32 pixels pour 7 colonnes, 8:7 exact en moyenne). Rien n'est à cheval ni flou ; mais un trait
  d'un pixel est plus ou moins épais selon sa colonne, et au défilement horizontal chaque colonne
  change de largeur en passant : un léger scintillement.
- **Paire de multiples entiers** : tous les pixels identiques et nets, format approché.

| Écran | Hauteur | Largeur | Rapport | Écart avec 8:7 (1,143) |
|---|---|---|---|---|
| 1080p | ×4 (960) | ×4 | 1,00 | −12,5 % (carrés) |
| 1080p | ×4 | ×5 | 1,25 | +9 % (le 4:3 de l'image entière, 1280 × 960) |
| 1440p | ×6 (1440, plein écran exact) | ×7 | 1,167 | +2 % |
| 4K | ×8 (1920) | ×9 | 1,125 | −1,6 % |
| 4K | ×9 (2160, plein écran exact) | ×10 | 1,111 | −2,8 % |
| 4K | ×7 (1680) | ×8 | 1,143 | exact |

Le 8:7 exact en entier demande un multiple de 7 en hauteur, donc un écran 4K.

## Proposition

Deux options indépendantes, réglables pour un jeu comme les autres options vidéo :

1. **Format des pixels** : Carrés (le rendu actuel, par défaut) / Console (8:7 en NTSC, 1,39 en
   PAL, selon la région du jeu) / 4:3 (l'image entière étirée).
2. **Mise à l'échelle** :
   - Remplir la hauteur (le rendu actuel, par défaut) ;
   - Remplir, net : la même chose avec un sharp-bilinear intégré (sans passer par les shaders) ;
   - Entier : le plus grand multiple qui tient ; la largeur prend le multiple entier le plus
     proche du format demandé, l'écart affiché dans l'aide de l'option ;
   - Entier, colonnes inégales : hauteur entière, largeur au format exact par colonnes de largeurs
     entières différentes ;
   - Entier supérieur : le multiple suivant, l'image débordant en haut et en bas.

Les défauts gardent le rendu d'aujourd'hui ; « Console » serait le choix fidèle au rendu si le
propriétaire préfère l'avoir par défaut (à trancher).

### Avec les bezels

La mise en page des bezels (`bezels::layout`) est préparée dans le lot BEZELS pour recevoir le
format de l'image à afficher et sa hauteur imposée, et donner la plus grande hauteur que l'image
peut prendre avec un bezel, pour que le multiple entier soit choisi en en tenant compte.

| Mise à l'échelle | Bezel | Image |
|---|---|---|
| Remplir | à la hauteur de l'écran | à la hauteur du trou (ou de la zone 4:3) |
| Entier | réduit pour que son trou ait la hauteur de l'image ; fines bandes noires en haut et en bas (environ 40 px sur 1080 à ×4) | à la hauteur du trou |
| Entier supérieur | agrandi ; le haut et le bas de son cadre sortent de l'écran, les côtés restent | à la hauteur du trou, rognée par l'écran |

La largeur de l'image dans le trou 4:3 dépend du format des pixels : environ 9 % de vide de
chaque côté en carrés, 4 % en 8:7, rempli en 4:3.

### Ce que ça touche

- `zax-settings` : deux options (`video.pixel_aspect`, `video.scaling`), leurs textes, les
  goldens d'options ; réglables pour un jeu.
- `zax-render` : `SceneCamera::picture_view` reçoit la hauteur voulue de l'image en pixels et un
  étirement horizontal (le format) ; les deux rendus (GL et wgpu) passent le même paramètre. La
  vue de face doit tomber sur des pixels entiers (centre aligné, échantillonnage au plus proche
  sans filtrage en Entier).
- Le sharp-bilinear intégré : un échantillonnage du quad de l'image, dans les deux rendus.
- Les colonnes inégales : un échantillonnage au plus proche sur une largeur non entière, qui donne
  de lui-même des colonnes de 4 et 5 pixels si la position de l'image est alignée.
- `bezels::layout` : les deux paramètres sont déjà là ; brancher les options.
- SBS : chaque œil calcule son multiple sur sa propre vue.
- 3D : sans objet (l'option ne joue que sur l'image 2D de face).

### Étapes

1. Le format des pixels (le plus simple, visible tout de suite) : l'étirement dans
   `picture_view`, l'option, les tests de la vue de face.
2. L'entier : la hauteur imposée, l'alignement sur les pixels, l'échantillonnage au plus proche ;
   le choix du multiple avec le bezel.
3. L'entier supérieur.
4. Le sharp-bilinear intégré.
5. Les colonnes inégales (si on les garde après avoir vu les autres).

Chaque étape : tests de la vue de face (taille exacte de l'image en pixels pour une liste de
tailles de fenêtre, SBS compris), golden de rendu, mesure de performance (budget +1 % par
release).

### À trancher

- Le défaut du format des pixels : Carrés (rendu actuel) ou Console (fidèle au rendu).
- Garder les colonnes inégales comme mode à part entière.
- En Entier supérieur avec un bezel : le garder (cadre rogné en haut et en bas) ou enlever le
  bezel.
