# CLAUDE.md — Cod'Blast RS

Relis ce fichier en début de session au lieu de ré-explorer `Projets/codblast`. Mets-le à jour (cases du plan, décisions) à chaque PR.

## Projet
Réécriture en Rust de **Cod'Blast** (clone de Block Blast, projet de cours JS, auteurs: Emery P. `devilishlyney`, Maxime M. `maximemlly`, Esteban Q. `thegesse` — à créditer dans le README).
- Source JS (lecture seule): `~/Projets/codblast` (repo `maximemlly/game-jam-js`, Vite + Canvas, déployé sur `codblast.maxime-maillary.fr`).
- Cible: `~/Projets/codblast_rs` → repo GitHub `maximemlly/codblast-rs`.
- Utilisateur: francophone. Répondre en français. Code/commits en anglais (conv. commits).

## Spec du jeu d'origine (ne pas relire le JS)
- Grille **8×8**. 3 pièces proposées en bas (tray); pas de rotation; **le tray n'est rempli à nouveau que quand les 3 sont posées**.
- Version Rust : 15 formes dans toutes leurs rotations (`docs/superpowers/specs/2026-12-17-more-shapes-design.md`), meilleur score sous `codblast_highscore_v2`. Ce qui suit sur les pièces et la persistance décrit le JS.
- 6 pièces (matrices 1/0): Horizontal `[[1,1,1]]`, Vertical `[[1],[1],[1]]`, Single `[[1]]`, Square `[[1,1],[1,1]]`, T `[[1,1,1],[0,1,0]]`, L `[[1,0],[1,0],[1,1]]`. Tirage uniforme; couleur au hasard parmi `#006769 #40A578 #9DDE8B #E6FF94`.
- Interaction: drag & drop (souris/tactile) depuis le tray; la pièce est centrée sous le curseur; aperçu fantôme (alpha 0.3) si placement valide; pièce tenue alpha 0.7. Lâcher invalide = pièce retourne au tray.
- Fin de tour: lignes ET colonnes pleines effacées simultanément (croisement compris). Particules (10 par case, vitesse ±6, gravité 0.1, vie décroît 0.02–0.05).
- **Score**: `n` lignes = `80*n + 50*(n-1)` si n>1; **streak** (tours consécutifs avec ≥1 ligne) : si streak>1, points × streak; 0 ligne = streak remis à 0.
- **Game over**: aucune pièce restante ne rentre nulle part → compteur de parties +1, highscore mis à jour, retour menu.
- Persistance (localStorage): `codblast_highscore`, `codblast_games_played`.
- Écrans: Home (titre, highscore, Start), Game (score, New Game, canvas), Stats (highscore, parties), About; navbar + footer crédits.
- Style: fond `#0b0b0b`, vert néon `#40A578` (glow), polices Bungee (titres) + Geo. Logo/favicon: `web/logo.png` et `web/favicon.ico` (fournis par l'utilisateur, logo de blocs orange; pas d'icône de fenêtre native).

## Décisions techniques
- **Rust + macroquad** (natif + WASM avec le même code, drag/tactile/particules simples). Écrans = machine à états dans le jeu (pas de HTML multi-pages).
- Logique pure dans `src/core/` (grille, pièces, score, RNG injectable) → 100 % testable sans fenêtre. Rendu/UI dans `src/ui/`.
- Persistance: `quad-storage` (localStorage sur web, fichier en natif).
- Polices: Bungee + Geo (OFL) embarquées dans `assets/`.
- Déploiement web: GitHub Pages (build WASM via CI).
- **Décisions validées**: repo public open-source (MIT), cible web+natif, domaine Pages `codblast-rs.maxime-maillary.fr` (fichier CNAME dans le déploiement), écrans in-engine, game-over intégré.
- **DA Rust**: orange et variantes. Palette pièces: `#CE422B #F74C00 #DEA584 #FFB347`; fond `#0d0907`; accent/glow `#F74C00`; texte `#FFF1E6`. (Remplace le vert du JS.)
- Amélioration autorisée vs JS: pas de `alert()`, écran game-over intégré; reste = parité de gameplay.

## Workflow Git (obligatoire)
- Jamais de push direct sur `main` (protégé après le setup initial).
- 1 branche par étape (`feat/…`, `ci/…`, `docs/…`) → commits atomiques → PR via `gh pr create` → **je relis le diff (`gh pr diff`) et je commente la review** → CI verte → `gh pr merge --squash`.
- Commits finissent par la ligne Co-Authored-By donnée par le harness.
- Avant toute PR: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## CI (GitHub Actions)
- `ci.yml`: fmt, clippy, test, build natif + `cargo build --target wasm32-unknown-unknown`.
- `pages.yml`: sur push `main`, build WASM + `index.html` + `mq_js_bundle.js` + assets → GitHub Pages.

## Plan (cocher au fur et à mesure)
- [x] 0. Setup: `git init`, `cargo init`, `.gitignore`, repo GitHub, protection de `main`, ce CLAUDE.md. PR #1 `chore/setup`.
- [x] 1. CI: `ci.yml` (PR `ci/workflows`).
- [x] 2. Core: `Grid`, `Piece`/shapes, placement, détection/effacement lignes+colonnes, game over + tests unitaires (PR `feat/core`).
- [x] 3. (fait avec 2) Score & streak, `GameState` (tray, refill, highscore) + tests (PR `feat/scoring`).
- [x] 4. Rendu plateau + tray + drag & drop + fantôme (PR `feat/board-ui`).
- [x] 5. Particules + animations d'effacement (PR `feat/particles`).
- [x] 6. Écrans Home / Game / GameOver / Stats / About + persistance + polices/thème (PR `feat/screens`).
- [x] 7. Build WASM + déploiement Pages (`pages.yml`), test tactile/responsive (PR `ci/pages`).
- [x] 8. README (prérequis Rust, `cargo run`, build WASM, tests, crédits, licence) + finitions (PR `docs/readme`).
- [x] 9. Tag `v0.1.0`.

## Journal / pièges
(à compléter)
- API core: `GameState::new(seed)`, `.place(slot,row,col)->Option<Outcome>` (row/col = coin haut-gauche de la pièce), `.can_place`, `.tray`, `.grid.get(r,c)->Option<u8 color idx>`, `.score/.streak/.game_over`. `lib.rs` expose `core`; `main.rs` = UI. Highscore/stats NON gérés dans core (étape 6, quad-storage).
- clippy edition 2024: let-chains OK; boucles indexées interdites (`needless_range_loop`).
- UI: `ui::layout::Layout::new(sw,sh)` (géométrie recalculée par frame), `ui::game::Game{update()->Option<Outcome>, draw()}`, `ui::theme` (palette Rust). Pointeur unifié touch/souris; sur touch la pièce est surélevée de 1.5 cell. Drop = arrondi au plus proche (pas floor comme le JS). Pas de capture d'écran possible dans l'env (screencapture refusé): rendu non vérifié visuellement par moi.
- Écrans: `ui::app::App{frame()}` = state machine (Home/Playing/GameOver{record}/Stats/About), `ui::input::Pointer` (mis à jour 1×/frame, passé à Game), `ui::widgets` (Fonts Bungee/Geo embarquées via include_bytes, button, glow_title, wrap), `ui::storage::Stats` (clés localStorage identiques au JS). Sur web, quad-storage exige son plugin JS dans l'index.html (étape 7: copier `quad-storage/js/quad-storage.js` depuis ~/.cargo/registry et `mq_js_bundle.js`).
- WASM: rustc récent exige `.cargo/config.toml` avec `link-arg=--allow-undefined` (symboles JS de macroquad/quad-storage). 
- RÈGLE MERGE: `gh pr checks --watch` PUIS merger **seulement si `pass`** (`gh pr checks --watch && gh pr merge …`; le `;`/pipe avec tail avait masqué un échec sur la PR #5, mergée par erreur et corrigée par fix/wasm-link).
- Web: `web/` (index.html + mq_js_bundle.js de macroquad 0.4.16 + sapp_jsutils.js + quad-storage.js vendorés; ordre des <script> important) assemblé par `pages.yml` avec le .wasm et CNAME `codblast-rs.maxime-maillary.fr`. Pages activé (build_type=workflow). DNS à faire par l'utilisateur: CNAME `codblast-rs` → `maximemlly.github.io`. Le site n'a pas pu être testé dans un navigateur par moi.
- Release: `git tag vX.Y.Z && git push origin vX.Y.Z` → `release.yml` builds linux/windows/macOS(arm64+x86_64) et attache les archives (validé avec v0.1.1). Bumper `version` dans Cargo.toml via PR avant de tagger. Toujours compléter `CHANGELOG.md` dans cette même PR (changelog complet demandé par l'utilisateur) et reprendre la section dans les notes de la release (`gh release edit vX.Y.Z --notes-file …`).
- DNS: zone Cloudflare `maxime-maillary.fr`, CNAME `codblast-rs` → `maximemlly.github.io` (DNS only, pas de proxy, créé via MCP Cloudflare). Reste: activer HTTPS une fois le certificat GitHub émis: `gh api -X PUT repos/maximemlly/codblast-rs/pages -F https_enforced=true`.
- NE JAMAIS `DELETE` l'API Pages (a supprimé la config une fois; recréée avec POST build_type=workflow + cname).
- `local.data` = sauvegarde native de quad-storage (cwd), ignorée par git.
