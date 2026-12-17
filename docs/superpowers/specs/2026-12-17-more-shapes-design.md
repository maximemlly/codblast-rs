# Rotations et nouvelles pièces

## But
Varier les parties : toutes les orientations des pièces, et de nouvelles formes.

## Pièces (15 formes, 37 orientations)
| Forme | Orientations |
|---|---|
| Case seule, carré 2×2, carré 3×3 | 1 chacune |
| Barre de 3, barre de 4, barre de 5 | 2 chacune |
| Escalier S, escalier Z (4 cases), rectangle 2×3, diagonale de 3 | 2 chacune |
| T, L, J, petit coin (3 cases), grand coin (5 cases) | 4 chacune |

`Horizontal` et `Vertical` deviennent les deux orientations de la barre de 3.

## Règles
- Tirage : d'abord la forme (uniforme), puis son orientation (uniforme).
- Le joueur ne fait pas tourner les pièces.
- Meilleur score remis à zéro pour tout le monde (nouvelle clé `codblast_highscore_v2`).
  Le compteur de parties est conservé (ce n'est pas un score).
- Score, streak, effacement et game over inchangés.

## Affichage
- Tray : échelle `min(0.7, 2.5 / plus grande dimension)`, pour que les barres de 5
  tiennent dans leur emplacement sans rapetisser les petites pièces.
- Tactile : la pièce tenue est surélevée selon sa hauteur, pour rester visible au-dessus du doigt.

## Hors périmètre
Rotation manuelle, pondération des grosses pièces, pièces domino, plus, U, grand escalier.

## Approches
- **Retenue : une matrice de base par forme, rotations calculées.** 15 définitions à relire.
- Écartée : les 37 matrices écrites à la main. Plus directe, mais longue et source d'erreurs.

## Vérification
Tests unitaires : nombre d'orientations distinctes par forme, aucune en double, nombre de cases
conservé par rotation, tirage couvrant les 37. Essai en jeu à la souris et au tactile.
